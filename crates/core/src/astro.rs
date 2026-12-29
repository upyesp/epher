//! The astronomy module (ADR-0037): the calculator's time, angle, and
//! optics functions, and - from the ephemeris slice - the accessor
//! functions over the `solar-ephemeris` facade.
//!
//! Conventions, per the ADR:
//! - Functions return **counts in natural units** (degrees, hours, days,
//!   astronomical units, magnitudes, janskys); unit suffixes convert
//!   counts to SI. `sin` speaks radians, so `sin(30 deg)` composes.
//! - Dates are plain numbers: `jd(2000, 1, 1, 12)` - the language has no
//!   strings to spare.
//! - Everything here is shadowable like `pi`: resolution order is user
//!   variable, user constant, builtin.

use crate::quat::Quaternion;
use crate::{domain_error, one_float, three_floats, two_floats, EpherError, KeyedMessage, Value};

/// Dispatch an astronomy builtin. Returns `None` when the name is not an
/// astronomy function, so the caller can fall through to its own unknown-name
/// error.
pub(crate) fn call(name: &str, args: Vec<Value>) -> Option<Result<Value, EpherError>> {
    let result = match name {
        "jd" => calendar_jd(name, &args, None),
        "mjd" => calendar_jd(name, &args, Some(-2_400_000.5)),
        "date" => one_float(name, &args).and_then(|jd| {
            jd_to_ymdhms(name, jd, Round::Floor).map(|(y, m, d, _, _, _)| {
                Value::List(vec![
                    Value::Float(y as f64),
                    Value::Float(m as f64),
                    Value::Float(d as f64),
                ])
            })
        }),
        "time" => one_float(name, &args).and_then(|jd| {
            jd_to_ymdhms(name, jd, Round::Wrap).map(|(_, _, _, h, mi, s)| {
                Value::List(vec![
                    Value::Float(h as f64),
                    Value::Float(mi as f64),
                    Value::Float(s as f64),
                ])
            })
        }),
        "iso" => one_float(name, &args).and_then(|jd| {
            jd_to_ymdhms(name, jd, Round::Carry)
                .map(|(y, m, d, h, mi, s)| Value::Str(iso_string(y, m, d, h, mi, s)))
        }),
        "now" => now(&args),
        "hms2deg" => three_floats(name, &args)
            .map(|(h, m, s)| (h + m / 60.0 + s / 3600.0) * 15.0)
            .map(Value::Float),
        "dms2deg" => three_floats(name, &args)
            .map(|(d, m, s)| d.signum() * (d.abs() + m / 60.0 + s / 3600.0))
            .map(Value::Float),
        "deg2hms" => one_float(name, &args).map(degrees_to_hms).map(Value::Str),
        "deg2dms" => one_float(name, &args).map(degrees_to_dms).map(Value::Str),
        "lst" => lst(name, &args),
        "delta_t" => delta_t(name, &args),
        "airmass" => airmass(name, &args),
        "dawes" => dawes(name, &args),
        "dist_mod" => one_float(name, &args)
            .map(|mu| 10f64.powf(1.0 + mu / 5.0))
            .map(Value::Float),
        "kepler" => two_floats(name, &args).and_then(|(m, e)| kepler(name, m, e)),
        "mag2jy" => one_float(name, &args)
            .map(|m| 3631.0 * 10f64.powf(-0.4 * m))
            .map(Value::Float),
        "jy2mag" => jy2mag(name, &args),
        "ra" => ra_fn(name, &args),
        "decl" => decl_fn(name, &args),
        "dist" => dist_fn(name, &args),
        "alt" => alt_fn(name, &args),
        "az" => az_fn(name, &args),
        "qeq2hor" => qeq2hor_fn(name, &args),
        "rise" => event_fn(name, &args, "rise_jd"),
        "set" => event_fn(name, &args, "set_jd"),
        "transit" => event_fn(name, &args, "transit_jd"),
        "mag" => mag_fn(name, &args),
        "phase" => phase_fn(name, &args),
        "illum" => illum_fn(name, &args),
        "diam" => diam_fn(name, &args),
        "satx" => sat_fn(name, &args, 0),
        "saty" => sat_fn(name, &args, 1),
        "satz" => sat_fn(name, &args, 2),
        "satsep" => sat_sep_fn(name, &args),
        "satphen" => sat_phen_fn(name, &args),
        "march_equinox" => march_equinox(name, &args),
        "june_solstice" => june_solstice(name, &args),
        "september_equinox" => september_equinox(name, &args),
        "december_solstice" => december_solstice(name, &args),
        _ => return None,
    };
    Some(result)
}

/// Julian Date from a calendar date `jd(y, m, d [, hr])`; `mjd` subtracts
/// the MJD offset (the MJD epoch, 1858-11-17 00:00, is 0). The calendar
/// arithmetic is Meeus's full recipe (Astronomical Algorithms ch. 7):
/// dates from 1582-10-15 onward are Gregorian and take the century
/// correction `b`; earlier dates are Julian calendar and take `b = 0` --
/// the inverse of [`jd_to_ymdhms`], so a date and its JD round-trip
/// across the 1582 switch.
fn calendar_jd(name: &str, args: &[Value], offset: Option<f64>) -> Result<Value, EpherError> {
    let (y, m, d, hr) = match args.len() {
        3 => {
            let (a, b, c) = three_floats(name, args)?;
            (a, b, c, 0.0)
        }
        4 => match args {
            [Value::Float(a), Value::Float(b), Value::Float(c), Value::Float(h)] => {
                (*a, *b, *c, *h)
            }
            _ => {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-expects-numbers-got",
                    "{name} expects numbers, got {got}",
                    vec![("name", name.to_string()), ("got", format!("{:?}", args))],
                )))
            }
        },
        n => {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-expects-3-or-4-numbers-year-month-day",
                "{name} expects 3 or 4 numbers (year, month, day [, hour]), got {n}",
                vec![("name", name.to_string()), ("n", n.to_string())],
            )))
        }
    };
    let (Some(y), Some(m), Some(d)) = (
        crate::float_to_int(y),
        crate::float_to_int(m),
        crate::float_to_int(d),
    ) else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-whole-number-year-month-and-day",
            "{name} expects a whole-number year, month, and day, got {y}, {m}, {d}",
            vec![
                ("name", name.to_string()),
                ("y", y.to_string()),
                ("m", m.to_string()),
                ("d", d.to_string()),
            ],
        )));
    };
    if !(1..=12).contains(&m) {
        return Err(domain_error(
            "err-domain-month-out-of-range",
            "month {m} is outside 1..12",
            vec![("m", m.to_string())],
        ));
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let month_len = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if leap => 29,
        _ => 28,
    };
    if !(1..=month_len).contains(&d) {
        return Err(domain_error(
            "err-domain-day-out-of-range",
            "day {d} is outside 1..{month_len} for month {m} of {y}",
            vec![
                ("d", d.to_string()),
                ("month_len", month_len.to_string()),
                ("m", m.to_string()),
                ("y", y.to_string()),
            ],
        ));
    }
    let mut yy = y;
    let mut mm = m;
    if mm <= 2 {
        yy -= 1;
        mm += 12;
    }
    // Meeus's Gregorian/Julian switch: on and after 1582-10-15 the
    // century correction applies; before it, the Julian calendar runs
    // with b = 0 (the last Julian day, 1582-10-04, is JD 2299159.5,
    // and the next day is 1582-10-15 = JD 2299160.5).
    let b = if y * 10_000 + m * 100 + d >= 15_821_015 {
        let a = (yy as f64 / 100.0).floor();
        2.0 - a + (a / 4.0).floor()
    } else {
        0.0
    };
    let jd = (365.25 * (yy as f64 + 4716.0)).floor()
        + (30.6001 * (mm as f64 + 1.0)).floor()
        + d as f64
        + b
        - 1524.5
        + hr / 24.0;
    Ok(Value::Float(jd + offset.unwrap_or(0.0)))
}

/// The three clock conventions the JD-to-calendar readers need, named
/// for what happens to the half-second and finer remainder:
/// `Floor` gives the calendar date that contains the moment (the date
/// never borrows from the next day); `Wrap` rounds the clock to the
/// nearest second and wraps 24:00:00 to 0:00:00 (a wall clock);
/// `Carry` rounds and lets the overflow move the date (24:00:00
/// becomes the next day's 0:00:00) - the ISO 8601 convention.
enum Round {
    Floor,
    Wrap,
    Carry,
}

/// Julian Date to Gregorian calendar date and UT clock time, the
/// standard astronomy conversion (Meeus, Astronomical Algorithms ch.
/// 7; the IAU SOFA routine jd2cal). Below JD 2299160.5 (1582-10-15)
/// the recipe yields the Julian calendar date, as those references
/// do. The instant is JD + 0.5 split into a whole day and a fraction;
/// the fraction becomes clock seconds, rounded per the convention.
fn jd_to_ymdhms(
    name: &str,
    jd: f64,
    round: Round,
) -> Result<(i64, i64, i64, i64, i64, i64), EpherError> {
    let t = jd + 0.5;
    let mut day_f = t.floor();
    let mut secs = ((t - day_f) * 86_400.0).round() as i64;
    match round {
        Round::Floor => {
            secs = 0;
        }
        Round::Wrap => {
            if secs >= 86_400 {
                secs -= 86_400;
            }
        }
        Round::Carry => {
            if secs >= 86_400 {
                secs -= 86_400;
                day_f += 1.0;
            }
        }
    }
    let z = day_f as i64;
    // A non-finite Julian Date is no date: the saturating cast would
    // otherwise turn NaN into the epoch and infinity into a panic.
    if !t.is_finite() || z < 0 {
        return Err(domain_error(
            "err-domain-expects-julian-date",
            "{name} expects a Julian Date of 0 or more (the epoch, -4712 Jan 1.5), got {jd}",
            vec![("name", name.to_string()), ("jd", jd.to_string())],
        ));
    }
    let a = if z >= 2299161 {
        let alpha = (((z as f64) - 1_867_216.25) / 36_524.25).floor() as i64;
        z + 1 + alpha - alpha / 4
    } else {
        z
    };
    let b = a + 1524;
    let c = (((b as f64) - 122.1) / 365.25).floor() as i64;
    let dd = (365.25 * (c as f64)).floor() as i64;
    let e = (((b - dd) as f64) / 30.6001).floor() as i64;
    let day = b - dd - (30.6001 * (e as f64)).floor() as i64;
    let month = if e < 14 { e - 1 } else { e - 13 };
    let year = if month > 2 { c - 4716 } else { c - 4715 };
    Ok((year, month, day, secs / 3600, (secs % 3600) / 60, secs % 60))
}

/// The ISO 8601 reading of a calendar date and UT clock time:
/// `YYYY-MM-DDTHH:MM:SS`, the notation JPL Horizons and astropy print
/// and the one the guide calls the human-readable form. Years before
/// 1 carry a `-` sign (astronomical year numbering).
fn iso_string(y: i64, m: i64, d: i64, h: i64, mi: i64, s: i64) -> String {
    format!(
        "{}{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        if y < 0 { "-" } else { "" },
        y.abs(),
        m,
        d,
        h,
        mi,
        s
    )
}

/// The current Julian Date from the host clock - epher's first
/// non-deterministic builtin (ADR-0037). Wasm reads the JavaScript Date
/// clock (the same `js_sys::Date::now()` the animation transport uses);
/// native reads the system clock.
fn now(args: &[Value]) -> Result<Value, EpherError> {
    match args {
        [] => Ok(Value::Float(2_440_587.5 + now_unix_seconds() / 86_400.0)),
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-now-expects-0-arguments-got",
            "now expects 0 arguments, got {got}",
            vec![("got", args.len().to_string())],
        ))),
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn now_unix_seconds() -> f64 {
    js_sys::Date::now() / 1000.0
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn now_unix_seconds() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Local sidereal time in hours: Greenwich apparent sidereal time plus the
/// observer's east longitude, wrapped to 0..24 (ADR-0037).
fn lst(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (jd, lon_deg) = two_floats(name, args)?;
    let astro = solar_ephemeris::timescales::AstroTime::from_jd_utc(jd);
    let t = solar_ephemeris::time::centuries(astro.jd_tt);
    let (dpsi, deps) = solar_ephemeris::time::nutation_deg(t);
    let eps_true = solar_ephemeris::time::mean_obliquity_deg(t) + deps;
    let gast = solar_ephemeris::time::gast_deg(astro.jd_ut1, dpsi, eps_true);
    let lst_deg = (gast + lon_deg).rem_euclid(360.0);
    Ok(Value::Float(lst_deg / 15.0))
}

/// TT - UT1 in seconds (the Espenak-Meeus polynomial band, -500 to +2150),
/// read through the ephemeris crate so the whole program agrees on one
/// Earth-clock correction (ADR-0037).
fn delta_t(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let jd = one_float(name, args)?;
    let year = solar_ephemeris::time::year_from_jd(jd);
    Ok(Value::Float(solar_ephemeris::time::delta_t_seconds(year)))
}

/// Degrees to `h m s` right-ascension text - hours are 15 degrees. The
/// display-only `Str`, the same mechanism as `hex` (ADR-0022).
fn degrees_to_hms(deg: f64) -> String {
    let total_hours = deg.rem_euclid(360.0) / 15.0;
    let h = total_hours.floor();
    let m_total = (total_hours - h) * 60.0;
    let mut h = h as i64;
    let mut m = m_total.floor() as i64;
    let mut s = ((m_total - m_total.floor()) * 60.0).round() as i64;
    // rounding can overflow: 59.97 s rounds to 60 s, which carries into
    // the minutes and then into the hours (24 h wraps to 0)
    if s >= 60 {
        s -= 60;
        m += 1;
    }
    if m >= 60 {
        m -= 60;
        h += 1;
    }
    if h >= 24 {
        h -= 24;
    }
    format!("{h}h {m}m {s}s")
}

/// Degrees to signed `D° M' S"` sexagesimal text; the sign rides the
/// degrees component, the way declinations are written.
fn degrees_to_dms(deg: f64) -> String {
    let sign = if deg < 0.0 { "-" } else { "" };
    let a = deg.abs();
    let d = a.floor();
    let m_total = (a - d) * 60.0;
    let mut d = d as i64;
    let mut m = m_total.floor() as i64;
    let mut s = ((m_total - m_total.floor()) * 60.0).round() as i64;
    // same carry as the hms pair: seconds overflow into minutes, then
    // into the degrees (60' is 1 degree)
    if s >= 60 {
        s -= 60;
        m += 1;
    }
    if m >= 60 {
        m -= 60;
        d += 1;
    }
    format!("{sign}{d}\u{b0} {m}' {s}\"")
}

/// Airmass sec(z) against a positive altitude in degrees.
fn airmass(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let alt = one_float(name, args)?;
    if alt <= 0.0 || alt > 90.0 {
        return Err(domain_error(
            "err-domain-airmass-altitude",
            "airmass needs an altitude in 0 < alt <= 90 degrees, got {alt}",
            vec![("alt", alt.to_string())],
        ));
    }
    Ok(Value::Float(1.0 / (90.0 - alt).to_radians().cos()))
}

/// Dawes' resolving power: 116 divided by the aperture in millimetres,
/// in arcseconds.
fn dawes(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let d = one_float(name, args)?;
    if d <= 0.0 {
        return Err(domain_error(
            "err-domain-dawes-aperture",
            "dawes needs a positive aperture in millimetres, got {d}",
            vec![("d", d.to_string())],
        ));
    }
    Ok(Value::Float(116.0 / d))
}

/// Kepler's equation `E - e sin E = M`, solved by Newton-Raphson from the
/// classic starter (Meeus ch. 30). Degrees in, degrees out.
fn kepler(name: &str, m_deg: f64, e: f64) -> Result<Value, EpherError> {
    if !(0.0..1.0).contains(&e) {
        return Err(domain_error(
            "err-domain-needs-eccentricity",
            "{name} needs an eccentricity in 0..1, got {e}",
            vec![("name", name.to_string()), ("e", e.to_string())],
        ));
    }
    let m = m_deg.to_radians();
    let mut ea = m + e * m.sin();
    for _ in 0..60 {
        let residual = ea - e * ea.sin() - m;
        if residual.abs() < 1e-14 {
            break;
        }
        let slope = 1.0 - e * ea.cos();
        if slope.abs() < 1e-12 {
            break;
        }
        ea -= residual / slope;
    }
    if (ea - e * ea.sin() - m).abs() > 1e-9 {
        return Err(domain_error(
            "err-domain-did-not-converge",
            "{name} did not converge for M = {m}, e = {e}",
            vec![
                ("name", name.to_string()),
                ("m", m_deg.to_string()),
                ("e", e.to_string()),
            ],
        ));
    }
    Ok(Value::Float(ea.to_degrees().rem_euclid(360.0)))
}

/// Magnitude to flux density on the AB system: magnitude 0 is 3631 Jy, so
/// `mag2jy(20) Jy` walks the ADR's count-then-convert path.
fn jy2mag(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let jy = one_float(name, args)?;
    if jy <= 0.0 {
        return Err(domain_error(
            "err-domain-jy2mag-flux",
            "jy2mag needs a positive flux density in Jy, got {jy}",
            vec![("jy", jy.to_string())],
        ));
    }
    Ok(Value::Float(-2.5 * (jy / 3631.0).log10()))
}

// ===== Ephemeris accessors (ADR-0037) =====
//
// The ephemeris backend is `solar-ephemeris` 0.2.0, exact-pinned, and
// reached only through this module (ADR-0037's facade rule). The crate's
// supported external contract is its two versioned JSON snapshots
// (`ephemeris-snapshot.v2` for the sky, `system-snapshot.v1` for the
// heliocentric system view); its deeper modules that the facade also
// reads (`time`, `coords`, `physics`, `top2013`, `timescales`) are
// public and stable. Pluto is the facade's own: the crate stops at
// Neptune, so Pluto rides JPL's approximate Keplerian elements
// (1800-2050, arcminute grade, honestly documented).

use solar_ephemeris::coords::AU_KM;
use solar_ephemeris::coords::{alt_az, ecl_to_equ, observer_rho, topocentric};
use solar_ephemeris::earth_orientation::corrected_observer_geodetic;
use solar_ephemeris::elpmpp02::moon_apparent_ecliptic;
use solar_ephemeris::planets::sun_apparent_ecliptic;
use solar_ephemeris::time::{centuries, gast_deg, mean_obliquity_deg, nutation_deg};
use solar_ephemeris::timescales::AstroTime;

/// One solar-system body: its DSL number, the crate's name for it (the
/// JSON contract's key and the magnitude table's key), and its radius
/// for angular sizes the facade computes itself.
struct BodyDef {
    number: i64,
    name: &'static str,
    radius_km: f64,
}

const BODIES: [BodyDef; 11] = [
    BodyDef {
        number: 1,
        name: "Mercury",
        radius_km: 2439.7,
    },
    BodyDef {
        number: 2,
        name: "Venus",
        radius_km: 6051.8,
    },
    BodyDef {
        number: 3,
        name: "Earth",
        radius_km: 6378.137,
    },
    BodyDef {
        number: 4,
        name: "Mars",
        radius_km: 3389.5,
    },
    BodyDef {
        number: 5,
        name: "Jupiter",
        radius_km: 69911.0,
    },
    BodyDef {
        number: 6,
        name: "Saturn",
        radius_km: 58232.0,
    },
    BodyDef {
        number: 7,
        name: "Uranus",
        radius_km: 25362.0,
    },
    BodyDef {
        number: 8,
        name: "Neptune",
        radius_km: 24622.0,
    },
    BodyDef {
        number: 9,
        name: "Pluto",
        radius_km: 1188.3,
    },
    BodyDef {
        number: 10,
        name: "Sun",
        radius_km: 695700.0,
    },
    BodyDef {
        number: 11,
        name: "Moon",
        radius_km: 1737.4,
    },
];

fn body_from_number(number: i64) -> Option<&'static BodyDef> {
    BODIES.iter().find(|b| b.number == number)
}

/// Resolve the first argument as a body number. Earth is the observer:
/// it has no geocentric place to report, so the observable bodies are
/// 1, 2, 4..11.
fn body_arg(name: &str, args: &[Value]) -> Result<(&'static BodyDef, f64), EpherError> {
    let (number, jd) = match args {
        [Value::Float(a), Value::Float(b), ..] => (crate::float_to_int(*a), *b),
        _ => {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-expects-body-jd",
                "{name} expects (body, jd, ...): a body number and a Julian Date",
                vec![("name", name.to_string())],
            )))
        }
    };
    let number = number.ok_or_else(|| {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-whole-number-body-got-non-integer",
            "{name} expects a whole-number body, got non-integer",
            vec![("name", name.to_string())],
        ))
    })?;
    let body = body_from_number(number).ok_or_else(|| {
        domain_error(
            "err-domain-unknown-body-number",
            "unknown body {number}: Mercury 1..Neptune 8, Pluto 9, Sun 10, Moon 11",
            vec![("number", number.to_string())],
        )
    })?;
    if body.number == 3 {
        return Err(domain_error(
            "err-domain-earth-is-observer",
            "Earth is the observer, not a target: pick a body 1, 2, 4..11",
            vec![],
        ));
    }
    Ok((body, jd))
}

/// The crate's system snapshot (`system-snapshot.v1`): heliocentric
/// ecliptic-J2000 positions (AU), magnitudes, phases, and osculating
/// elements for the eight planets plus the Moon. One-entry memo, same
/// rationale as the sky snapshot had before the direct path replaced
/// it: heliocentric scenes and magnitudes read several bodies at one
/// instant, so one build serves them all.
pub(crate) fn system_snapshot(jd: f64) -> Result<serde_json::Value, EpherError> {
    thread_local! {
        static SYSTEM: std::cell::RefCell<Option<(f64, serde_json::Value)>> =
            const { std::cell::RefCell::new(None) };
    }
    if let Some((cached_jd, cached)) = SYSTEM.with(|cell| cell.borrow().clone()) {
        if cached_jd == jd {
            return Ok(cached);
        }
    }
    let json = solar_ephemeris::system_snapshot_json(jd);
    let parsed: serde_json::Value = serde_json::from_str(&json).map_err(|e| {
        EpherError::Domain(KeyedMessage::new(
            "err-domain-snapshot-unreadable",
            "system snapshot unreadable: {e}",
            vec![("e", e.to_string())],
        ))
    })?;
    SYSTEM.with(|cell| *cell.borrow_mut() = Some((jd, parsed.clone())));
    Ok(parsed)
}

pub(crate) fn json_f64(obj: &serde_json::Value, key: &str) -> Result<f64, EpherError> {
    obj.get(key).and_then(|v| v.as_f64()).ok_or_else(|| {
        EpherError::Domain(KeyedMessage::new(
            "err-domain-snapshot-missing-key",
            "ephemeris snapshot missing {key}",
            vec![("key", key.to_string())],
        ))
    })
}

// --- the direct single-body path (every crate body) ---
//
// A full sky snapshot (every body's apparent place PLUS its
// rise/transit/set event scan) costs ~0.5 s. The scan/bisect accessors
// behind the astronomy scripts need one body's place at hundreds of
// instants, so a snapshot per step means minutes per script. The
// facade therefore computes each body's place directly, mirroring the
// crate's private `topocentric_sky_at_time` expression-for-expression
// (same functions, same order, same f64 ops): results are
// bit-identical to the snapshot's, and each value is put through the
// same string quantization the snapshot's JSON formatting applies
// ({:.9} for RA/Dec, {:.3} for km, {:.7} for alt/az, {:.4} for
// arcseconds), because the snapshot path parsed those printed
// strings. The `astro_direct` test suite pins the identity; if a
// crate upgrade changes the private path, it fails loudly there
// instead of letting transcripts drift silently.
//
// The Sun and Moon always had complete public paths. The planets need
// `planets::planet_apparent_ecliptic`, which is public, plus the
// VSOP2013 table handle its `&Planet` argument asks for; the vendored
// copy under `vendor/solar-ephemeris` (see its README) opens that one
// handle's visibility and nothing else, so the same mirror covers
// every crate body. Rise/transit/set come from the same mirror of the
// crate's own 144-sample scan and 24-step bisection, evaluated on the
// direct (unquantized) places, then quantized exactly as the crate's
// JSON prints them ({:.8} via `jnum`): the events stay bit-identical
// too, and a same-day cache makes a script that reads two or three
// events of one body's day pay the scan once.

/// The crate's `Body` for a facade body number (Pluto is not the
/// crate's: the crate stops at Neptune, and the facade reduces Pluto
/// itself from JPL elements).
fn crate_body(number: i64) -> Option<solar_ephemeris::Body> {
    use solar_ephemeris::Body;
    match number {
        1 => Some(Body::Mercury),
        2 => Some(Body::Venus),
        4 => Some(Body::Mars),
        5 => Some(Body::Jupiter),
        6 => Some(Body::Saturn),
        7 => Some(Body::Uranus),
        8 => Some(Body::Neptune),
        10 => Some(Body::Sun),
        11 => Some(Body::Moon),
        _ => None,
    }
}

/// Round-trip a value through the `{:.places}` formatting the snapshot's
/// JSON uses, since the snapshot path read those printed strings back.
fn quant(value: f64, places: usize) -> f64 {
    format!("{:.*}", places, value).parse().unwrap_or(value)
}

/// One body's apparent place, unquantized: everything the place
/// accessors and the event scan need, exactly as the crate's private
/// `topocentric_sky_at_time` computes it (same functions, same order,
/// same f64 ops - the `astro_direct` tests pin the identity).
struct DirectPlace {
    ra: f64,
    dec: f64,
    dist_km: f64,
    alt: f64,
    az: f64,
}

fn direct_place(crate_body: solar_ephemeris::Body, jd: f64, lat: f64, lon: f64) -> DirectPlace {
    use solar_ephemeris::Body;
    let astro = AstroTime::from_jd_utc(jd);
    let t = centuries(astro.jd_tt);
    let (dpsi, deps) = nutation_deg(t);
    let eps_true = mean_obliquity_deg(t) + deps;
    let (lambda, beta, dist_km) = match crate_body {
        Body::Sun => {
            let (l, b, dist_au) = sun_apparent_ecliptic(astro.jd_tt, dpsi);
            (l, b, dist_au * AU_KM)
        }
        Body::Moon => moon_apparent_ecliptic(astro.jd_tt, dpsi),
        _ => {
            let el = crate_body
                .elements()
                .expect("crate bodies past the Moon carry VSOP2013 tables");
            let (l, b, dist_au) =
                solar_ephemeris::planets::planet_apparent_ecliptic(el, astro.jd_tt, dpsi);
            (l, b, dist_au * AU_KM)
        }
    };
    let (ra, dec) = ecl_to_equ(lambda, beta, eps_true);
    let (observer_lat, observer_lon) =
        corrected_observer_geodetic(lat, lon, astro.eop.xp_arcsec, astro.eop.yp_arcsec);
    let lst = (gast_deg(astro.jd_ut1, dpsi, eps_true) + observer_lon).rem_euclid(360.0);
    let (rho_sin, rho_cos) = observer_rho(observer_lat, 0.0);
    let (ra_t, dec_t) = topocentric(ra, dec, dist_km, lst, rho_sin, rho_cos);
    let (alt, az) = alt_az(ra_t, dec_t, lst, observer_lat);
    DirectPlace {
        ra,
        dec,
        dist_km,
        alt,
        az,
    }
}

/// The crate's standard rise/set crossing altitude for one body (the
/// geometric topocentric altitude of the centre): atmospheric
/// refraction plus, for the Sun and Moon, the instantaneous apparent
/// semidiameter, all negative. Topocentric parallax is already in the
/// place. Mirrors the crate's `standard_altitude_deg` (the radius
/// constants are the facade's own, identical to the crate's).
fn standard_altitude_deg(crate_body: solar_ephemeris::Body, radius_km: f64, dist_km: f64) -> f64 {
    use solar_ephemeris::Body;
    match crate_body {
        Body::Sun | Body::Moon => {
            let semidiameter = (radius_km / dist_km).clamp(-1.0, 1.0).asin().to_degrees();
            -(34.0 / 60.0 + semidiameter)
        }
        _ => -(34.0 / 60.0),
    }
}

/// One bisection step pair of the crate's `bisect_cross`, op for op.
fn direct_bisect(f: &dyn Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let mut fa = f(a);
    for _ in 0..24 {
        let m = 0.5 * (a + b);
        let fm = f(m);
        if (fa < 0.0) == (fm < 0.0) {
            a = m;
            fa = fm;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

/// The crate's `events` for one body, evaluated on the direct places:
/// the same 144-sample day scan, the same bisection, and the same
/// parabolic culmination refinement, op for op, on unquantized
/// altitudes, so the results are bit-identical to the snapshot's event
/// block (which the `astro_direct` suite pins). Returns
/// (rise, transit, set); NaN when the event does not happen that local
/// day. The three events of one body's day share the scan: a script
/// that reads rise with set, or transit with rise, pays it once - the
/// small same-day cache keeps the second and third reads free.
fn direct_events(
    crate_body: solar_ephemeris::Body,
    radius_km: f64,
    jd: f64,
    lat: f64,
    lon: f64,
) -> (f64, f64, f64) {
    type DayEvents = ((u8, f64, f64, f64), (f64, f64, f64));
    thread_local! {
        static EVENTS: std::cell::RefCell<Vec<DayEvents>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    // The start of the observer's local mean-solar day (the crate's
    // `local_solar_day_start`), part of the cache key together with the
    // body and the observer: an event call at any instant of the day
    // reuses the day's scan.
    let offset = lon / 360.0;
    let day_start = ((jd - 0.5 + offset).floor() + 0.5) - offset;
    let key = (crate_body as u8, day_start, lat, lon);
    if let Some((_, hit)) =
        EVENTS.with(|cell| cell.borrow().iter().find(|(k, _)| *k == key).cloned())
    {
        return hit;
    }
    let sample_at = |t: f64| {
        let p = direct_place(crate_body, t, lat, lon);
        (
            p.alt - standard_altitude_deg(crate_body, radius_km, p.dist_km),
            p.alt,
        )
    };
    let steps = 144; // 10-minute sampling over one local mean-solar day
    let mut prev_t = day_start;
    let (mut prev_margin, initial_alt) = sample_at(prev_t);
    let mut rise = f64::NAN;
    let mut set = f64::NAN;
    let mut transit = prev_t;
    let mut transit_alt = initial_alt;
    for i in 1..=steps {
        let t = day_start + (i as f64) / (steps as f64);
        let (margin, alt) = sample_at(t);
        if alt > transit_alt {
            transit_alt = alt;
            transit = t;
        }
        if prev_margin < 0.0 && margin >= 0.0 && rise.is_nan() {
            rise = direct_bisect(&|t| sample_at(t).0, prev_t, t);
        }
        if prev_margin >= 0.0 && margin < 0.0 && set.is_nan() {
            set = direct_bisect(&|t| sample_at(t).0, prev_t, t);
        }
        prev_t = t;
        prev_margin = margin;
    }
    // three-point parabolic fit around the best sample (the crate's
    // culmination refinement)
    let h = 1.0 / (steps as f64);
    let a_m = sample_at(transit - h).1;
    let a_p = sample_at(transit + h).1;
    let denom = a_m - 2.0 * transit_alt + a_p;
    if denom < 0.0 {
        let dx = 0.5 * (a_m - a_p) / denom;
        transit += dx * h;
    }
    let out = (rise, transit, set);
    EVENTS.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.len() >= 256 {
            cache.clear();
        }
        cache.push((key, out));
    });
    out
}

/// One body's place as the accessors see it: geocentric RA/Dec and
/// distance, topocentric alt/az, angular diameter - each quantized
/// exactly as the snapshot path quantizes it. The Sun and Moon come
/// from the direct path (see the block comment above); the rest from a
/// full sky snapshot.
struct SkyPlace {
    ra: f64,
    dec: f64,
    dist_au: f64,
    alt: f64,
    az: f64,
    diam_deg: f64,
}

fn sky_place(body: &BodyDef, jd: f64, lat: f64, lon: f64) -> Result<SkyPlace, EpherError> {
    // Every body that reaches this function is a crate body: Pluto's
    // accessors answer from the facade's own elements before calling
    // here, and Earth is rejected in `body_arg`. The direct path
    // replaced the crate's sky snapshot (ADR-0037); quantization below
    // matches the snapshot's JSON field by field, which the
    // `astro_direct` suite keeps pinned.
    let crate_body = crate_body(body.number)
        .expect("sky_place serves crate bodies only; Pluto answers upstream");
    let s = direct_place(crate_body, jd, lat, lon);
    Ok(SkyPlace {
        ra: quant(s.ra, 9),
        dec: quant(s.dec, 9),
        dist_au: quant(s.dist_km, 3) / AU_KM,
        alt: quant(s.alt, 7),
        az: quant(s.az, 7),
        diam_deg: quant(
            2.0 * (body.radius_km / s.dist_km).asin() * (180.0 / std::f64::consts::PI) * 3600.0,
            4,
        ) / 3600.0,
    })
}

/// Find one body's entry in a snapshot's bodies array.
pub(crate) fn snapshot_body<'a>(
    snapshot: &'a serde_json::Value,
    body_name: &str,
) -> Result<&'a serde_json::Value, EpherError> {
    snapshot
        .get("bodies")
        .and_then(|bodies| bodies.as_array())
        .and_then(|bodies| {
            bodies
                .iter()
                .find(|b| b.get("name").and_then(|n| n.as_str()) == Some(body_name))
        })
        .ok_or_else(|| {
            EpherError::Domain(KeyedMessage::new(
                "err-domain-snapshot-no-entry",
                "ephemeris snapshot has no entry for {body}",
                vec![("body", body_name.to_string())],
            ))
        })
}

/// (ra, dec) in degrees, geocentric apparent of date, from the sky
/// snapshot's explicit geocentric fields.
fn geocentric_radec(body: &BodyDef, jd: f64) -> Result<(f64, f64), EpherError> {
    let place = sky_place(body, jd, 0.0, 0.0)?;
    Ok((place.ra, place.dec))
}

fn ra_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (body, jd) = body_arg(name, args)?;
    // Pluto is the facade's own reduction (the crate's sky snapshot stops
    // at Neptune); the same arcminute-grade elements every other Pluto
    // accessor rides (ADR-0037).
    if body.name == "Pluto" {
        return Ok(Value::Float(pluto_radec(jd)?.0));
    }
    Ok(Value::Float(geocentric_radec(body, jd)?.0))
}

fn decl_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (body, jd) = body_arg(name, args)?;
    if body.name == "Pluto" {
        return Ok(Value::Float(pluto_radec(jd)?.1));
    }
    Ok(Value::Float(geocentric_radec(body, jd)?.1))
}

fn dist_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (body, jd) = body_arg(name, args)?;
    if body.name == "Pluto" {
        let (_, delta_au) = pluto_geometry(jd)?;
        return Ok(Value::Float(delta_au));
    }
    let place = sky_place(body, jd, 0.0, 0.0)?;
    Ok(Value::Float(place.dist_au))
}

/// Topocentric altitude (true, unrefracted) at the observer.
fn alt_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let ((lat, lon), body, jd) = observer_args(name, args)?;
    if body.name == "Pluto" {
        let (alt, _) = pluto_altaz(jd, lat, lon)?;
        return Ok(Value::Float(alt));
    }
    let place = sky_place(body, jd, lat, lon)?;
    Ok(Value::Float(place.alt))
}

fn az_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let ((lat, lon), body, jd) = observer_args(name, args)?;
    if body.name == "Pluto" {
        let (_, az) = pluto_altaz(jd, lat, lon)?;
        return Ok(Value::Float(az));
    }
    let place = sky_place(body, jd, lat, lon)?;
    Ok(Value::Float(place.az))
}

/// The horizon rotation as a quaternion (ADR-0085): the rotation from
/// the equatorial frame of date to the observer's horizon frame, whose
/// axes are east, north, up (the frame `alt`/`az` report in: altitude
/// is the up component, azimuth runs from north through east, so
/// `az = atan2(east, north)`). The local apparent sidereal time and the
/// geographic latitude are the same ones the place accessors use, so a
/// star's `ra`/`decl` rotate to the altitude and azimuth those
/// functions would give it.
pub(crate) fn horizon_quaternion(jd: f64, lat_deg: f64, lon_deg: f64) -> Quaternion {
    let astro = solar_ephemeris::timescales::AstroTime::from_jd_utc(jd);
    let t = solar_ephemeris::time::centuries(astro.jd_tt);
    let (dpsi, deps) = solar_ephemeris::time::nutation_deg(t);
    let eps_true = solar_ephemeris::time::mean_obliquity_deg(t) + deps;
    let gast = solar_ephemeris::time::gast_deg(astro.jd_ut1, dpsi, eps_true);
    let lst = (gast + lon_deg).rem_euclid(360.0).to_radians();
    let phi = lat_deg.to_radians();
    let (sp, cp) = (phi.sin(), phi.cos());
    let (st, ct) = (lst.sin(), lst.cos());
    // The rows are the horizon frame's axes in equatorial coordinates.
    // East, north, up is right-handed (det = +1), so this is a rotation
    // and `m2q` recovers it exactly.
    let m = [
        [-st, ct, 0.0],
        [-sp * ct, -sp * st, cp],
        [cp * ct, cp * st, sp],
    ];
    Quaternion::from_matrix(m)
}

/// `qeq2hor(jd, lat, lon)`: the quaternion that rotates a
/// geocentric-equatorial unit vector (of date) into the observer's
/// horizon frame (ADR-0085). Geometric: no refraction, and no
/// parallax, so it agrees with `alt`/`az` for a distant object and
/// differs by up to about a degree for the Moon, whose parallax needs a
/// distance the rotation does not have (`alt`/`az` remain the spelling
/// for it).
fn qeq2hor_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let [Value::Float(jd), Value::Float(lat), Value::Float(lon)] = args else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-jd-lat-lon-got-arguments",
            "{name} expects (jd, lat, lon), got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        )));
    };
    if !(-90.0..=90.0).contains(lat) {
        return Err(domain_error(
            "err-domain-needs-latitude",
            "{name} needs a latitude in -90..90 degrees, got {lat}",
            vec![("name", name.to_string()), ("lat", lat.to_string())],
        ));
    }
    let q = horizon_quaternion(*jd, *lat, *lon);
    Ok(Value::Quaternion {
        w: q.w,
        x: q.x,
        y: q.y,
        z: q.z,
    })
}

/// `(lat, lon), body, jd` for the horizontal-accessor signatures
/// `f(body, jd, lat, lon)`.
fn observer_args(
    name: &str,
    args: &[Value],
) -> Result<((f64, f64), &'static BodyDef, f64), EpherError> {
    let (body, jd) = body_arg(name, args)?;
    match args {
        [_, _, Value::Float(lat), Value::Float(lon)] => {
            if !(-90.0..=90.0).contains(lat) {
                return Err(domain_error(
                    "err-domain-needs-latitude",
                    "{name} needs a latitude in -90..90 degrees, got {lat}",
                    vec![("name", name.to_string()), ("lat", lat.to_string())],
                ));
            }
            Ok(((*lat, *lon), body, jd))
        }
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-body-jd-lat-lon-got-arguments",
            "{name} expects (body, jd, lat, lon), got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))),
    }
}

/// Rise / transit / set from the direct event scan (JDs within the
/// observer's local mean-solar day of `jd`; a body that never rises
/// or sets that day is a domain error, not a NaN).
fn event_fn(name: &str, args: &[Value], key: &str) -> Result<Value, EpherError> {
    let ((lat, lon), body, jd) = observer_args(name, args)?;
    // Pluto is not a crate body; its events come from the same elements
    // and the same horizon convention as everything else.
    if body.number == 9 {
        let t = pluto_event(jd, lat, lon, key)?;
        return match t.is_finite() {
            true => Ok(Value::Float(t)),
            false => Err(domain_error(
                "err-domain-never-on-that-day",
                "{body} never {event}s on that local day at that latitude",
                vec![
                    ("body", body.name.to_string()),
                    ("event", key.strip_suffix("_jd").unwrap_or(key).to_string()),
                ],
            )),
        };
    }
    let crate_body = crate_body(body.number).expect("Pluto was handled above");
    let (rise, transit, set) = direct_events(crate_body, body.radius_km, jd, lat, lon);
    let t = match key {
        "rise_jd" => rise,
        "set_jd" => set,
        _ => transit,
    };
    match t.is_finite() {
        true => Ok(Value::Float(quant(t, 8))),
        false => Err(domain_error(
            "err-domain-never-on-that-day",
            "{body} never {event}s on that local day at that latitude",
            vec![
                ("body", body.name.to_string()),
                ("event", key.strip_suffix("_jd").unwrap_or(key).to_string()),
            ],
        )),
    }
}

/// Apparent magnitude. The planets come from the system snapshot (the
/// crate's Meeus ch. 41 tables, Saturn's rings included); the Moon from
/// Meeus ch. 48 through the facade; the Sun from its distance; Pluto
/// from its elements.
fn mag_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (body, jd) = body_arg(name, args)?;
    match body.name {
        "Sun" => {
            let snapshot = system_snapshot(jd)?;
            let earth = snapshot_body(&snapshot, "Earth")?;
            let r = json_f64(earth, "dist_au")?;
            // m = M_V + 5 log10(d/10 pc) with d = r AU; at r = 1 the
            // answer is -26.74, dimming by +5 log10(r) from there
            Ok(Value::Float(-26.74 + 5.0 * r.log10()))
        }
        "Moon" => {
            let snapshot = system_snapshot(jd)?;
            let moon = snapshot_body(&snapshot, "Moon")?;
            let alpha = json_f64(moon, "phase_angle_deg")?;
            // Meeus ch. 48.4
            Ok(Value::Float(
                -12.7 + 0.026 * alpha + 4e-9 * alpha * alpha * alpha * alpha,
            ))
        }
        "Pluto" => pluto_mag(jd).map(Value::Float),
        _ => {
            let snapshot = system_snapshot(jd)?;
            let entry = snapshot_body(&snapshot, body.name)?;
            match entry.get("magnitude").and_then(|m| m.as_f64()) {
                Some(m) => Ok(Value::Float(m)),
                None => Err(domain_error(
                    "err-domain-no-magnitude",
                    "no magnitude for {body}",
                    vec![("body", body.name.to_string())],
                )),
            }
        }
    }
}

fn phase_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (body, jd) = body_arg(name, args)?;
    if body.name == "Pluto" {
        return Ok(Value::Float(pluto_geometry(jd)?.0));
    }
    if body.name == "Sun" {
        // The Sun's phase angle as seen from Earth is zero by definition
        // (Horizons reports phi = 0.0000 and an illuminated fraction of
        // 100%); the system snapshot has no entry for the observer's own
        // star, so answer directly instead of erroring.
        return Ok(Value::Float(0.0));
    }
    let snapshot = system_snapshot(jd)?;
    let entry = snapshot_body(&snapshot, body.name)?;
    Ok(Value::Float(json_f64(entry, "phase_angle_deg")?))
}

fn illum_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (body, jd) = body_arg(name, args)?;
    if body.name == "Pluto" {
        let (phase, _) = pluto_geometry(jd)?;
        return Ok(Value::Float(
            solar_ephemeris::physics::illuminated_fraction(phase),
        ));
    }
    if body.name == "Sun" {
        return Ok(Value::Float(1.0));
    }
    let snapshot = system_snapshot(jd)?;
    let entry = snapshot_body(&snapshot, body.name)?;
    Ok(Value::Float(json_f64(entry, "illuminated_fraction")?))
}

/// Parse a satellite accessor's (planet, satellite, jd) arguments.
fn sat_args(name: &str, args: &[Value]) -> Result<(usize, usize, f64), EpherError> {
    let (planet, sat, jd) =
        match args {
            [Value::Float(a), Value::Float(b), Value::Float(c)] => {
                match (crate::float_to_int(*a), crate::float_to_int(*b)) {
                    (Some(p), Some(s)) => (p as usize, s as usize, *c),
                    _ => {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-expects-whole-number-planet-and-satellite-got",
                            "{name} expects whole-number planet and satellite, got {got}",
                            vec![("name", name.to_string()), ("got", format!("{:?}", args))],
                        )))
                    }
                }
            }
            _ => return Err(EpherError::Type(KeyedMessage::new(
                "err-type-expects-planet-satellite-jd",
                "{name} expects (planet, satellite, jd): 5 Io..Callisto 1-4, 6 Mimas..Iapetus 1-8",
                vec![("name", name.to_string())],
            ))),
        };
    if planet != 5 && planet != 6 {
        return Err(domain_error(
            "err-domain-satellites-jupiter-saturn",
            "{name} tabulates satellites of Jupiter (5) and Saturn (6) only, got body {planet}",
            vec![("name", name.to_string()), ("planet", planet.to_string())],
        ));
    }
    Ok((planet, sat, jd))
}

fn sat_view(name: &str, args: &[Value]) -> Result<(crate::satellites::SatView, usize), EpherError> {
    let (planet, sat, jd) = sat_args(name, args)?;
    let view = match planet {
        5 => crate::satellites::galilean(sat, jd)?,
        _ => crate::satellites::saturn_moon(sat, jd)?,
    };
    Ok((view, planet))
}

fn sat_fn(name: &str, args: &[Value], component: usize) -> Result<Value, EpherError> {
    let (view, _) = sat_view(name, args)?;
    let v = [view.x, view.y, view.z][component];
    Ok(Value::Float(v))
}

fn sat_sep_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (view, planet) = sat_view(name, args)?;
    let radius = if planet == 5 { 71492.0 } else { 60268.0 };
    Ok(Value::Float(view.separation_arcsec(radius)))
}

fn sat_phen_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (view, _) = sat_view(name, args)?;
    Ok(Value::Float(view.phenomenon()))
}

fn diam_fn(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let (body, jd) = body_arg(name, args)?;
    if body.name == "Pluto" {
        let (_, delta_au) = pluto_geometry(jd)?;
        let semi = (body.radius_km / (delta_au * AU_KM)).asin().to_degrees();
        return Ok(Value::Float(2.0 * semi));
    }
    let place = sky_place(body, jd, 0.0, 0.0)?;
    Ok(Value::Float(place.diam_deg))
}

// --- Pluto: the facade's own approximate ephemeris ---
//
// JPL's approximate Keplerian elements with rates (valid 1800-2050).
// Arcminute-grade, far below the crate's arcsecond class, and
// documented as such wherever the guide mentions Pluto.

#[derive(Clone)]
struct OrbitElements {
    a: f64,
    e: f64,
    inc: f64,
    node: f64,
    argp: f64,
    mean_anomaly: f64,
}

fn pluto_elements(jy2k: f64) -> OrbitElements {
    let t = jy2k / 100.0; // centuries past J2000
    let a = 39.482_116_75 - 0.000_315_96 * t;
    let e = 0.248_827_30 + 0.000_051_70 * t;
    let inc = 17.140_012_06 + 0.000_048_18 * t;
    let lon_peri = 224.068_916_29 - 0.040_629_42 * t;
    let node = 110.303_936_84 - 0.011_834_82 * t;
    let mean_longitude = 238.929_038_33 + 145.207_805_15 * t;
    OrbitElements {
        a,
        e,
        inc,
        node,
        argp: lon_peri - node,
        mean_anomaly: (mean_longitude - lon_peri).rem_euclid(360.0),
    }
}

/// Heliocentric ecliptic-J2000 position (AU) at the elements' own mean
/// anomaly.
fn elements_xyz(el: &OrbitElements) -> [f64; 3] {
    elements_xyz_at(el, el.mean_anomaly)
}

/// Pluto's (phase angle deg, geocentric distance AU), from its elements
/// and the snapshot's Earth position.
fn pluto_geometry(jd: f64) -> Result<(f64, f64), EpherError> {
    let system = system_snapshot(jd)?;
    let earth = snapshot_body(&system, "Earth")?;
    let earth_xyz = [
        json_f64(earth, "x_au")?,
        json_f64(earth, "y_au")?,
        json_f64(earth, "z_au")?,
    ];
    let jy2k = (jd_tt_of(jd) - solar_ephemeris::time::J2000) / 365.25;
    let xyz = elements_xyz(&pluto_elements(jy2k));
    let r = (xyz[0] * xyz[0] + xyz[1] * xyz[1] + xyz[2] * xyz[2]).sqrt();
    let d = [
        xyz[0] - earth_xyz[0],
        xyz[1] - earth_xyz[1],
        xyz[2] - earth_xyz[2],
    ];
    let delta = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let sun_earth =
        (earth_xyz[0] * earth_xyz[0] + earth_xyz[1] * earth_xyz[1] + earth_xyz[2] * earth_xyz[2])
            .sqrt();
    let phase = solar_ephemeris::physics::phase_angle_deg(r, delta, sun_earth);
    Ok((phase, delta))
}

/// TT Julian Date of a UTC Julian Date, through the crate's own
/// Delta-T policy.
pub(crate) fn jd_tt_of(jd_utc: f64) -> f64 {
    solar_ephemeris::timescales::AstroTime::from_jd_utc(jd_utc).jd_tt
}

fn pluto_mag(jd: f64) -> Result<f64, EpherError> {
    // H = -1.0 with a negligible phase term (documented approximation)
    let (_, delta) = pluto_geometry(jd)?;
    let jy2k = (jd_tt_of(jd) - solar_ephemeris::time::J2000) / 365.25;
    let xyz = elements_xyz(&pluto_elements(jy2k));
    let r = (xyz[0] * xyz[0] + xyz[1] * xyz[1] + xyz[2] * xyz[2]).sqrt();
    Ok(-1.0 + 5.0 * (r * delta).log10())
}

/// Pluto's apparent (ra, dec) of date, through the crate's public
/// reduction functions: elements to heliocentric J2000, minus the
/// snapshot's Earth, precessed to date with nutation in longitude.
/// Light-time and aberration are skipped (arcminute body, documented).
fn pluto_radec(jd: f64) -> Result<(f64, f64), EpherError> {
    let earth_xyz = earth_xyz_au(jd)?;
    Ok(pluto_radec_from(&earth_xyz, jd))
}

/// Earth's heliocentric position in AU, from the system snapshot.
fn earth_xyz_au(jd: f64) -> Result<[f64; 3], EpherError> {
    let system = system_snapshot(jd)?;
    let earth = snapshot_body(&system, "Earth")?;
    Ok([
        json_f64(earth, "x_au")?,
        json_f64(earth, "y_au")?,
        json_f64(earth, "z_au")?,
    ])
}

/// The Pluto reduction against a precomputed Earth position - the event
/// search samples it about 200 times per call, and the system snapshot
/// rebuilds the whole system each time.
fn pluto_radec_from(earth_xyz: &[f64; 3], jd: f64) -> (f64, f64) {
    let astro = solar_ephemeris::timescales::AstroTime::from_jd_utc(jd);
    let t = solar_ephemeris::time::centuries(astro.jd_tt);
    let (dpsi, deps) = solar_ephemeris::time::nutation_deg(t);
    let jy2k = (astro.jd_tt - solar_ephemeris::time::J2000) / 365.25;
    let xyz = elements_xyz(&pluto_elements(jy2k));
    let g = [
        xyz[0] - earth_xyz[0],
        xyz[1] - earth_xyz[1],
        xyz[2] - earth_xyz[2],
    ];
    let lon_j2000 = g[1].atan2(g[0]).to_degrees();
    let lat_j2000 = g[2].atan2((g[0] * g[0] + g[1] * g[1]).sqrt()).to_degrees();
    let (lon_date, lat_date) =
        solar_ephemeris::coords::precess_ecliptic_from_j2000(lon_j2000, lat_j2000, t);
    let eps_true = solar_ephemeris::time::mean_obliquity_deg(t) + deps;
    solar_ephemeris::coords::ecl_to_equ((lon_date + dpsi).rem_euclid(360.0), lat_date, eps_true)
}

/// Pluto's topocentric (alt, az), true and unrefracted, through the
/// crate's alt_az with the observer's local apparent sidereal time.
fn pluto_altaz(jd: f64, lat: f64, lon: f64) -> Result<(f64, f64), EpherError> {
    let earth_xyz = earth_xyz_au(jd)?;
    Ok(pluto_altaz_from(&earth_xyz, jd, lat, lon))
}

fn pluto_altaz_from(earth_xyz: &[f64; 3], jd: f64, lat: f64, lon: f64) -> (f64, f64) {
    let astro = solar_ephemeris::timescales::AstroTime::from_jd_utc(jd);
    let t = solar_ephemeris::time::centuries(astro.jd_tt);
    let (dpsi, deps) = solar_ephemeris::time::nutation_deg(t);
    let eps_true = solar_ephemeris::time::mean_obliquity_deg(t) + deps;
    let gast = solar_ephemeris::time::gast_deg(astro.jd_ut1, dpsi, eps_true);
    let lst = (gast + lon).rem_euclid(360.0);
    let (ra, dec) = pluto_radec_from(earth_xyz, jd);
    solar_ephemeris::coords::alt_az(ra, dec, lst, lat)
}

/// Pluto's rise / transit / set within the observer's local mean-solar
/// day, mirroring the crate's own event search: 10-minute sampling,
/// bisection on the crossing, and a parabolic culmination fit. The
/// horizon is geometric topocentric altitude -34' (standard refraction;
/// topocentric parallax is already in the alt/az reduction and Pluto's
/// semidiameter is negligible) - the crate's `standard_altitude_deg`
/// for everything past the Sun and Moon. NaN means the event does not
/// happen that day (the caller words it as a domain error).
fn pluto_event(jd: f64, lat: f64, lon: f64, key: &str) -> Result<f64, EpherError> {
    let earth_xyz = earth_xyz_au(jd)?;
    let offset = lon / 360.0;
    let day_start = ((jd - 0.5 + offset).floor() + 0.5) - offset;
    let alt_at = |t: f64| pluto_altaz_from(&earth_xyz, t, lat, lon).0;
    let steps = 144;
    let step = 1.0 / steps as f64;
    let mut prev_t = day_start;
    let mut prev_m = alt_at(prev_t) + 34.0 / 60.0;
    let mut transit_alt = alt_at(prev_t);
    let mut transit = prev_t;
    let mut rise = f64::NAN;
    let mut set = f64::NAN;
    for i in 1..=steps {
        let t = day_start + i as f64 * step;
        let alt = alt_at(t);
        let m = alt + 34.0 / 60.0;
        if alt > transit_alt {
            transit_alt = alt;
            transit = t;
        }
        if prev_m < 0.0 && m >= 0.0 && rise.is_nan() {
            rise = pluto_bisect(&earth_xyz, lat, lon, prev_t, t);
        }
        if prev_m >= 0.0 && m < 0.0 && set.is_nan() {
            set = pluto_bisect(&earth_xyz, lat, lon, prev_t, t);
        }
        prev_t = t;
        prev_m = m;
    }
    // three-point parabolic fit around the best sample (the crate's
    // culmination refinement)
    let a_m = alt_at(transit - step);
    let a_p = alt_at(transit + step);
    let denom = a_m - 2.0 * transit_alt + a_p;
    if denom < 0.0 {
        transit += 0.5 * (a_m - a_p) / denom * step;
    }
    Ok(match key {
        "rise_jd" => rise,
        "set_jd" => set,
        _ => transit,
    })
}

fn pluto_bisect(earth_xyz: &[f64; 3], lat: f64, lon: f64, mut a: f64, mut b: f64) -> f64 {
    let mut fa = pluto_altaz_from(earth_xyz, a, lat, lon).0 + 34.0 / 60.0;
    for _ in 0..24 {
        let m = 0.5 * (a + b);
        let fm = pluto_altaz_from(earth_xyz, m, lat, lon).0 + 34.0 / 60.0;
        if (fa < 0.0) == (fm < 0.0) {
            a = m;
            fa = fm;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

// --- Seasons (ADR-0037) ---
//
// The apparent solar longitude (the crate's sun_apparent_ecliptic,
// aberration and nutation included) crosses 0/90/180/270 degrees. A
// bisection over a generous window finds the crossing to sub-minute
// precision.

fn apparent_solar_longitude(jd: f64) -> f64 {
    let astro = solar_ephemeris::timescales::AstroTime::from_jd_utc(jd);
    let t = solar_ephemeris::time::centuries(astro.jd_tt);
    let (dpsi, _deps) = solar_ephemeris::time::nutation_deg(t);
    solar_ephemeris::planets::sun_apparent_ecliptic(astro.jd_tt, dpsi).0
}

fn season_jd(
    year: i32,
    target_deg: f64,
    start: (i32, u8),
    end: (i32, u8),
) -> Result<Value, EpherError> {
    let signed = |jd: f64| {
        let diff = (apparent_solar_longitude(jd) - target_deg).rem_euclid(360.0);
        if diff > 180.0 {
            diff - 360.0
        } else {
            diff
        }
    };
    let jd = |y: i32, m: u8| match calendar_jd(
        "jd",
        &[
            Value::float(y as f64),
            Value::float(m as f64),
            Value::float(1.0),
        ],
        None,
    ) {
        Ok(Value::Float(x)) => x,
        _ => unreachable!("season windows use valid months"),
    };
    let (mut a, mut b) = (jd(year, start.1), jd(end.0, end.1));
    let (mut fa, mut fb) = (signed(a), signed(b));
    if !(fa < 0.0 && fb > 0.0) {
        return Err(domain_error(
            "err-domain-season-crossing",
            "the season crossing for {year} fell outside its search window",
            vec![("year", year.to_string())],
        ));
    }
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        let fm = signed(m);
        if (fm < 0.0) == (fa < 0.0) {
            a = m;
            fa = fm;
        } else {
            b = m;
            fb = fm;
        }
    }
    let _ = fb;
    Ok(Value::Float(0.5 * (a + b)))
}

fn march_equinox(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let year = year_arg(name, args)?;
    season_jd(year, 0.0, (year, 1), (year, 4))
}

fn june_solstice(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let year = year_arg(name, args)?;
    season_jd(year, 90.0, (year, 4), (year, 7))
}

fn september_equinox(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let year = year_arg(name, args)?;
    season_jd(year, 180.0, (year, 7), (year, 10))
}

fn december_solstice(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let year = year_arg(name, args)?;
    season_jd(year, 270.0, (year, 10), (year + 1, 1))
}

fn year_arg(name: &str, args: &[Value]) -> Result<i32, EpherError> {
    let y = one_float(name, args)?;
    let year = crate::float_to_int(y).ok_or_else(|| {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-whole-number-year-got",
            "{name} expects a whole-number year, got {y}",
            vec![("name", name.to_string()), ("y", y.to_string())],
        ))
    })?;
    i32::try_from(year).map_err(|_| {
        domain_error(
            "err-domain-year-within-i32",
            "{name} needs a year within i32, got {year}",
            vec![("name", name.to_string()), ("year", year.to_string())],
        )
    })
}

// ===== The solar3d scene (ADR-0037 + the ADR-0015 amendment) =====

/// The fallback width of the solar pane's time window, in days on each
/// side of the drawn instant. The knob's span is the outermost
/// displayed orbit's period (ADR-0091); this month remains the floor
/// for panes with nothing orbit-bearing displayed — the legend can
/// hide every planet, and the pane still renders and animates (the
/// ADR-0039 empty pane). It was the ADR-0090 window itself: a
/// Julian Date is day-scaled, so over the generic ±2-day window (the
/// large-constant rule) Earth moves ~2° across the whole slider track
/// and play reads as frozen — a month is where the inner system
/// visibly comes alive. Shared by the web slider spans and the TUI
/// play bounds so both frontends animate the same sky at the same rate.
pub const SOLAR_TIME_WINDOW_DAYS: f64 = 30.0;

/// One sidereal year, in days: the Kepler constant that turns a
/// semi-major axis in AU into an orbital period in days.
pub const SIDEREAL_YEAR_DAYS: f64 = 365.256_898_3;

/// The slider/play window for a solar time constant with no
/// orbit-bearing body displayed: the fallback month,
/// `jd − 30 ..= jd + 30` (ADR-0090).
pub fn solar_time_span(jd: f64) -> (f64, f64) {
    (jd - SOLAR_TIME_WINDOW_DAYS, jd + SOLAR_TIME_WINDOW_DAYS)
}

/// The orbital period, in days, of an orbit sampled like a
/// [`SolarPath`]: the osculating ellipse's semi-major axis falls out
/// of the sampled points' extreme distances from the Sun (the focus
/// sits at the origin), `a = (r_max + r_min) / 2`, and Kepler's third
/// law turns AU into days. `None` for degenerate point sets.
pub fn orbit_period_days(points: &[[f64; 3]]) -> Option<f64> {
    let mut r_max = 0.0_f64;
    let mut r_min = f64::INFINITY;
    for [x, y, z] in points {
        if !(x.is_finite() && y.is_finite() && z.is_finite()) {
            continue;
        }
        let r = (x * x + y * y + z * z).sqrt();
        r_max = r_max.max(r);
        r_min = r_min.min(r);
    }
    if !r_min.is_finite() || r_max < 1e-9 {
        return None;
    }
    let a = (r_max + r_min) / 2.0;
    Some(SIDEREAL_YEAR_DAYS * a.powi(3).sqrt())
}

/// The slider/play window for a solar pane's time constant when the
/// pane displays `shown` orbits (the legend's checkboxes already
/// applied): the drawn Julian Date ± half the orbital period of the
/// OUTERMOST displayed body, so one play cycle — 200 ticks at the
/// 120 ms cadence, ~24 s — completes exactly that body's full orbit
/// (ADR-0091). Hiding the outermost planet hands the span to the next
/// one out; the sky date stays put, only the sweep shortens. With no
/// orbit displayed at all the month window stands (ADR-0090's
/// fallback, the ADR-0039 empty pane).
pub fn solar_time_span_for(jd: f64, shown: &[SolarPath]) -> (f64, f64) {
    let period = shown
        .iter()
        .filter_map(|p| orbit_period_days(&p.points))
        .fold(f64::NEG_INFINITY, f64::max);
    if period.is_finite() {
        (jd - period / 2.0, jd + period / 2.0)
    } else {
        solar_time_span(jd)
    }
}

/// Which orbit one play cycle completes (ADR-0107): the sweep
/// selector's choice. `All` is the ADR-0091 rule itself - the outermost
/// orbit on screen - which with everything checked is Pluto's ~248-year
/// orbit, so the inner planets blur and a pixel of the track is a
/// third of a year. `Inner` and `Giants` pin the sweep to one orbit of
/// a reference body instead, whatever else is checked, so the user can
/// keep the whole system on screen and still watch Mars travel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolarBand {
    Inner,
    Giants,
    All,
}

impl SolarBand {
    /// The selector's choices, in order.
    pub const ALL: [SolarBand; 3] = [SolarBand::Inner, SolarBand::Giants, SolarBand::All];

    /// The body whose orbit one cycle completes for a fixed band: Mars
    /// for the inner planets (a little under two Earth years, so Earth
    /// laps the Sun and Mercury sprints), Jupiter for the giants (the
    /// giant, ~12 years, Saturn's slow drift visible). `None` for `All`,
    /// which follows the outermost orbit on screen.
    pub fn reference_body(self) -> Option<i64> {
        match self {
            SolarBand::Inner => Some(4),
            SolarBand::Giants => Some(5),
            SolarBand::All => None,
        }
    }

    /// Whether `body` is one of the four terrestrials (Mercury..Mars).
    pub fn is_inner(body: i64) -> bool {
        (1..=4).contains(&body)
    }

    /// Whether `body` is one of the four giants (Jupiter..Neptune);
    /// Pluto is neither a terrestrial nor a giant.
    pub fn is_giant(body: i64) -> bool {
        (5..=8).contains(&body)
    }

    /// The planets the band's show preset leaves unchecked (ADR-0107):
    /// `Inner` keeps the terrestrials, `Giants` Jupiter through Neptune,
    /// `All` everything - Pluto included. The frame and the `All` sweep
    /// follow the shown set, so the preset also zooms the pane onto the
    /// band (the ADR-0091 refit on every legend change).
    pub fn hidden_bodies(self) -> Vec<i64> {
        match self {
            SolarBand::Inner => (1..=9).filter(|b| !Self::is_inner(*b)).collect(),
            SolarBand::Giants => (1..=9).filter(|b| !Self::is_giant(*b)).collect(),
            SolarBand::All => Vec::new(),
        }
    }

    /// The band's name as the selector prints it (untranslated, like the
    /// planets' names; the frontends may localize it through their own
    /// catalogs).
    pub fn name(self) -> &'static str {
        match self {
            SolarBand::Inner => "Inner",
            SolarBand::Giants => "Giants",
            SolarBand::All => "All",
        }
    }
}

/// The slider/play window for a solar pane's time knob under a sweep
/// band (ADR-0107): `All` is [`solar_time_span_for`] over the shown
/// orbits; `Inner` and `Giants` are the drawn Julian Date ± half the
/// reference body's orbit - read off the FULL scene, so the sweep does
/// not depend on whether that body happens to be checked. A degenerate
/// orbit falls back to the shown-orbit rule.
pub fn solar_time_span_for_band(
    jd: f64,
    band: SolarBand,
    full: &SolarScene,
    hidden: &[i64],
) -> (f64, f64) {
    let fallback = |shown: &[SolarPath]| solar_time_span_for(jd, shown);
    match band.reference_body() {
        Some(body) => full
            .orbits
            .iter()
            .find(|p| p.body == body)
            .and_then(|p| orbit_period_days(&p.points))
            .map(|period| (jd - period / 2.0, jd + period / 2.0))
            .unwrap_or_else(|| fallback(&full.shown(hidden).orbits)),
        None => fallback(&full.shown(hidden).orbits),
    }
}

/// A Julian Date as a calendar date and UTC clock time, `YYYY-MM-DD
/// HH:MM` - the way the solar pane names the instant it draws
/// (ADR-0106). The same conversion as `date`/`time`/`iso` (Meeus ch. 7),
/// to the minute: a pane's epoch line and knob do not need seconds,
/// and a play tick moves the inner planets by hours at the least.
/// Errors on a Julian Date before the epoch, like they do.
pub fn jd_date_time(jd: f64) -> Result<String, EpherError> {
    jd_to_ymdhms("jd", jd, Round::Carry).map(|(y, m, d, h, mi, _)| {
        format!(
            "{}{:04}-{:02}-{:02} {:02}:{:02}",
            if y < 0 { "-" } else { "" },
            y.abs(),
            m,
            d,
            h,
            mi
        )
    })
}

/// A Julian Date as the pane spells it: `JD 2459031.5` - three decimals
/// at most (about a minute and a half of time), trailing zeros dropped.
/// One spelling for the epoch line and the knob's value (ADR-0106), so
/// the two never disagree in precision.
pub fn jd_label(jd: f64) -> String {
    let mut text = format!("{jd:.3}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    format!("JD {text}")
}

/// The solar pane's epoch line (ADR-0106): the calendar date and UTC
/// clock time beside the Julian Date itself, `2020-07-01 00:00 UTC · JD
/// 2459031.5` - the date for the astronomer, the JD for the script
/// that asked for it. A date the conversion refuses degrades to the
/// Julian Date alone rather than an error on the pane.
pub fn solar_epoch_label(jd: f64) -> String {
    match jd_date_time(jd) {
        Ok(when) => format!("{when} UTC · {}", jd_label(jd)),
        Err(_) => jd_label(jd),
    }
}

/// Evaluate a `solar3d` time expression (any expression producing a
/// Julian Date: `now()`, `t`, `jd(2020, 1, 1)`). One helper for all the
/// frontends, so the grammar and the error voice agree everywhere.
pub fn eval_jd(source: &str, env: &crate::Env) -> Result<f64, EpherError> {
    match crate::eval(&crate::parse(source)?, env)? {
        Value::Float(jd) => Ok(jd),
        other => Err(EpherError::Type(KeyedMessage::new(
            "err-type-solar3d-needs-a-julian-date-number",
            "solar3d needs a number (a Julian Date), got {other}",
            vec![("other", other.to_string())],
        ))),
    }
}
//
// One builder, one snapshot: the scene is the data the 3D pane renders -
// orbit curves sampled from the snapshot's osculating elements, trails
// that end where each body is now, and labelled dots. Frontends project
// through the shared View3D and draw with their existing renderers.

/// Colour per body, used by the SVG renderer and by the live legends
/// (the pane's legend checkboxes carry the same hex). Visible against
/// the dark default theme at better than 3:1, like the curve palette.
pub fn body_color(body: i64) -> &'static str {
    match body {
        1 => "#9a9ba2",  // Mercury - grey
        2 => "#ffb340",  // Venus - amber
        3 => "#4da3ff",  // Earth - blue
        4 => "#ff6b5e",  // Mars - red-orange
        5 => "#d8a25e",  // Jupiter - tan
        6 => "#e8d59b",  // Saturn - pale gold
        7 => "#7fd8d0",  // Uranus - pale cyan
        8 => "#5e7bff",  // Neptune - deep blue
        9 => "#c39dff",  // Pluto - violet
        10 => "#ffd75e", // Sun - yellow
        _ => "#d9dade",  // Moon - silver
    }
}

/// The display name of a body number (legends, labels, alt text).
pub fn body_name(body: i64) -> &'static str {
    match body {
        1 => "Mercury",
        2 => "Venus",
        3 => "Earth",
        4 => "Mars",
        5 => "Jupiter",
        6 => "Saturn",
        7 => "Uranus",
        8 => "Neptune",
        9 => "Pluto",
        10 => "Sun",
        11 => "Moon",
        _ => "body",
    }
}

/// One body's orbit (or trail) in heliocentric ecliptic-J2000 AU.
#[derive(Debug, Clone, PartialEq)]
pub struct SolarPath {
    pub body: i64,
    pub points: Vec<[f64; 3]>,
}

/// One body's position now, in heliocentric ecliptic-J2000 AU.
#[derive(Debug, Clone, PartialEq)]
pub struct SolarDot {
    pub body: i64,
    pub xyz: [f64; 3],
}

/// The solar system at an instant: what `solar3d` renders.
#[derive(Debug, Clone, PartialEq)]
pub struct SolarScene {
    pub jd: f64,
    pub orbits: Vec<SolarPath>,
    pub trails: Vec<SolarPath>,
    pub dots: Vec<SolarDot>,
}

/// The Sun's DSL body number (ADR-0037): the scene's anchor. The Sun
/// sits at the origin of every frame and is NEVER hidden - a legend
/// offers no checkbox for it (web) and the `v` chooser no digit (TUI),
/// so the one body every orbit is drawn around is always on screen.
pub const SUN_BODY: i64 = 10;

/// Whether a body can be hidden from a solar pane. Only the Sun is
/// pinned; every planet - Earth included, it is an ordinary body here,
/// not the observer - toggles like the others (ADR-0104).
pub fn solar_is_pinned(body: i64) -> bool {
    body == SUN_BODY
}

impl SolarScene {
    /// The scene with `hidden` removed, the exact filter every frontend
    /// and every export renders through: an unchecked body's orbit,
    /// trail, and dot leave together. The pinned body (the Sun) ignores
    /// the list, so a stale or hostile `hidden` can never empty the
    /// centre of the frame.
    pub fn shown(&self, hidden: &[i64]) -> SolarScene {
        let keep = |body: i64| solar_is_pinned(body) || !hidden.contains(&body);
        SolarScene {
            jd: self.jd,
            orbits: self
                .orbits
                .iter()
                .filter(|p| keep(p.body))
                .cloned()
                .collect(),
            trails: self
                .trails
                .iter()
                .filter(|p| keep(p.body))
                .cloned()
                .collect(),
            dots: self.dots.iter().filter(|d| keep(d.body)).cloned().collect(),
        }
    }

    /// A camera above the ecliptic. The zoom state starts at the same
    /// 30.0 reference as every other 3D view, so the pane opens fitted
    /// to the scene (the ADR-0015 amendment inherits the pane's
    /// controls).
    pub fn default_view(&self) -> crate::graph::View3D {
        crate::graph::View3D {
            yaw: 0.8,
            pitch: 0.9,
            camera: 30.0,
        }
    }
}

/// Build the scene at a Julian Date. One system snapshot feeds dots
/// (exact positions) and orbits (osculating elements sampled as
/// ellipses); Pluto rides the facade's own elements throughout.
pub fn solar_scene(jd: f64) -> Result<SolarScene, EpherError> {
    const ORBIT_SAMPLES: usize = 512;
    const TRAIL_POINTS: usize = 48;
    let system = system_snapshot(jd)?;
    let astro = solar_ephemeris::timescales::AstroTime::from_jd_utc(jd);
    let jy2k = (astro.jd_tt - solar_ephemeris::time::J2000) / 365.25;

    let snapshot_xyz = |name: &str| -> Result<[f64; 3], EpherError> {
        let entry = snapshot_body(&system, name)?;
        Ok([
            json_f64(entry, "x_au")?,
            json_f64(entry, "y_au")?,
            json_f64(entry, "z_au")?,
        ])
    };
    let snapshot_elements = |name: &str| -> Result<OrbitElements, EpherError> {
        let entry = snapshot_body(&system, name)?;
        Ok(OrbitElements {
            a: json_f64(entry, "a_au")?,
            e: json_f64(entry, "ecc")?,
            inc: json_f64(entry, "inc_deg")?,
            node: json_f64(entry, "node_deg")?,
            argp: json_f64(entry, "argp_deg")?,
            mean_anomaly: 0.0,
        })
    };

    // Dots first: the Sun at the origin, then the snapshot's bodies at
    // their exact positions, Pluto from its elements. The Moon is not a
    // dot (ADR-0104): at heliocentric scale it sits on Earth to sub-pixel
    // distance, so it only ever overpainted Earth and the Sun, and it
    // stayed behind as an orphan when Earth was unchecked. Earth is an
    // ordinary planet in this scene, one dot among nine.
    let mut dots = vec![SolarDot {
        body: SUN_BODY,
        xyz: [0.0; 3],
    }];
    for (number, name) in [
        (1, "Mercury"),
        (2, "Venus"),
        (3, "Earth"),
        (4, "Mars"),
        (5, "Jupiter"),
        (6, "Saturn"),
        (7, "Uranus"),
        (8, "Neptune"),
    ] {
        dots.push(SolarDot {
            body: number,
            xyz: snapshot_xyz(name)?,
        });
    }
    dots.push(SolarDot {
        body: 9,
        xyz: elements_xyz(&pluto_elements(jy2k)),
    });

    // Orbits: the osculating ellipse, sampled densely over the mean
    // anomaly - one per planet; the Sun has none (it is the focus).
    let mut orbits = Vec::new();
    let mut trails = Vec::new();
    for body in [1, 2, 3, 4, 5, 6, 7, 8, 9] {
        let el = if body == 9 {
            pluto_elements(jy2k)
        } else {
            snapshot_elements(body_name(body))?
        };
        let points: Vec<[f64; 3]> = (0..ORBIT_SAMPLES)
            .map(|k| elements_xyz_at(&el, 360.0 * k as f64 / ORBIT_SAMPLES as f64))
            .collect();
        // The trail is the arc of the same ellipse ending at the body's
        // current position: find the sample nearest the dot and walk
        // backwards. Sampling is dense enough that the seam is invisible
        // (0.7 degrees of mean anomaly).
        let dot = dots
            .iter()
            .find(|d| d.body == body)
            .map(|d| d.xyz)
            .unwrap_or([0.0; 3]);
        let nearest = points
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let da = a
                    .iter()
                    .zip(dot.iter())
                    .map(|(x, y)| (x - y) * (x - y))
                    .sum::<f64>();
                let db = b
                    .iter()
                    .zip(dot.iter())
                    .map(|(x, y)| (x - y) * (x - y))
                    .sum::<f64>();
                da.total_cmp(&db)
            })
            .map(|(i, _)| i)
            .unwrap_or(0);
        let n = points.len();
        // oldest first, so the trail's drawing order ends at the dot
        let trail: Vec<[f64; 3]> = (0..TRAIL_POINTS)
            .map(|k| points[(nearest + n - (TRAIL_POINTS - 1 - k)) % n])
            .collect();
        orbits.push(SolarPath { body, points });
        trails.push(SolarPath {
            body,
            points: trail,
        });
    }

    Ok(SolarScene {
        jd,
        orbits,
        trails,
        dots,
    })
}

/// Position on an orbit at a given mean anomaly (degrees) - the same
/// elements-to-ecliptic rotation [`elements_xyz`] applies, parameterized.
fn elements_xyz_at(el: &OrbitElements, mean_anomaly_deg: f64) -> [f64; 3] {
    let (ma, e) = (mean_anomaly_deg.to_radians(), el.e);
    let mut ea = ma + e * ma.sin();
    for _ in 0..60 {
        let residual = ea - e * ea.sin() - ma;
        if residual.abs() < 1e-14 {
            break;
        }
        ea -= residual / (1.0 - e * ea.cos());
    }
    let (a, i, node, argp) = (
        el.a,
        el.inc.to_radians(),
        el.node.to_radians(),
        el.argp.to_radians(),
    );
    let xp = a * (ea.cos() - e);
    let yp = a * (1.0 - e * e).sqrt() * ea.sin();
    let (so, co) = node.sin_cos();
    let (sw, cw) = argp.sin_cos();
    let (si, ci) = i.sin_cos();
    [
        (cw * co - sw * so * ci) * xp + (-sw * co - cw * so * ci) * yp,
        (cw * so + sw * co * ci) * xp + (-sw * so + cw * co * ci) * yp,
        sw * si * xp + cw * si * yp,
    ]
}
