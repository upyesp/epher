//! The solar pane's time-window rules (ADR-0090 + the ADR-0091
//! amendment + the ADR-0107 sweep bands): the knob spans the outermost
//! displayed orbit, one play cycle completes that orbit, the month
//! window survives only as the nothing-displayed fallback, and a sweep
//! band can pin the cycle to Mars's or Jupiter's orbit instead.

use epher_core::astro::{solar_time_span, solar_time_span_for, SolarPath};

fn unit_circle_orbit(body: i64, radius: f64) -> SolarPath {
    let points: Vec<[f64; 3]> = (0..64)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 64.0;
            [radius * a.cos(), radius * a.sin(), 0.0]
        })
        .collect();
    SolarPath { body, points }
}

fn ellipse_orbit(body: i64, a: f64, e: f64) -> SolarPath {
    // True-anomaly samples of an ellipse with the Sun at the focus:
    // r ranges over a(1−e)..a(1+e), so the sampled extremes pin a.
    let points: Vec<[f64; 3]> = (0..360)
        .map(|k| {
            let nu = std::f64::consts::TAU * k as f64 / 360.0;
            let r = a * (1.0 - e * e) / (1.0 + e * nu.cos());
            [r * nu.cos(), r * nu.sin(), 0.0]
        })
        .collect();
    SolarPath { body, points }
}

#[test]
fn orbit_period_of_a_circular_orbit_is_one_kepler_year_per_unit_axis() {
    let period = epher_core::astro::orbit_period_days(&unit_circle_orbit(3, 1.0).points)
        .expect("a circle has a period");
    assert!(
        (period - epher_core::astro::SIDEREAL_YEAR_DAYS).abs() < 1e-6,
        "a = 1 AU orbits in one sidereal year: {period}"
    );
}

#[test]
fn orbit_period_follows_kepler_from_the_sampled_extremes() {
    // a = 4 AU, e = 0.25: the samples reach r = 3 and r = 5, whose
    // average recovers a, and Kepler gives 365.2569 × 4^1.5 days.
    let period = epher_core::astro::orbit_period_days(&ellipse_orbit(5, 4.0, 0.25).points)
        .expect("an ellipse has a period");
    let want = epher_core::astro::SIDEREAL_YEAR_DAYS * 8.0;
    assert!((period - want).abs() < 1.0, "P {period} vs Kepler {want}");
    assert!(
        epher_core::astro::orbit_period_days(&[]).is_none(),
        "no points, no period"
    );
    assert!(
        epher_core::astro::orbit_period_days(&[[0.0; 3]]).is_none(),
        "a point collapsed onto the Sun has no orbit"
    );
}

#[test]
fn the_knob_spans_the_outermost_displayed_orbit() {
    let jd = 2_461_366.5;
    let scene = epher_core::astro::solar_scene(jd).expect("the scene builds");

    // Everything displayed: Pluto rides the facade's elements and is
    // the outermost orbit, ~248 years — one 24 s cycle covers exactly
    // that one orbit (the width IS the period).
    let (lo, hi) = solar_time_span_for(jd, &scene.orbits);
    assert!((lo + hi - 2.0 * jd).abs() < 1e-9, "centered on jd");
    let width = hi - lo;
    assert!(
        (88_000.0..94_000.0).contains(&width),
        "one cycle is Pluto's orbit: {width} days"
    );
    let pluto_period = epher_core::astro::orbit_period_days(
        &scene
            .orbits
            .iter()
            .find(|p| p.body == 9)
            .expect("Pluto orbits")
            .points,
    )
    .expect("Pluto has a period");
    assert!(
        (width - pluto_period).abs() < 1e-6,
        "the sweep width equals the outermost period"
    );
    assert!(
        (lo - (jd - width / 2.0)).abs() < 1e-9,
        "the window centers on the drawn instant"
    );

    // Earth only: one cycle is exactly one year.
    let earth: Vec<SolarPath> = scene
        .orbits
        .iter()
        .filter(|p| p.body == 3)
        .cloned()
        .collect();
    let (lo, hi) = solar_time_span_for(jd, &earth);
    assert!(
        ((hi - lo) - epher_core::astro::SIDEREAL_YEAR_DAYS).abs() < 5.0,
        "Earth's cycle is a year: {}",
        hi - lo
    );

    // The outermost DISPLAYED body governs: Mercury beside Neptune
    // still spans Neptune's ~165-year orbit.
    let two: Vec<SolarPath> = scene
        .orbits
        .iter()
        .filter(|p| p.body == 1 || p.body == 8)
        .cloned()
        .collect();
    let (_, hi_two) = solar_time_span_for(jd, &two);
    let neptune_period = epher_core::astro::orbit_period_days(
        &scene
            .orbits
            .iter()
            .find(|p| p.body == 8)
            .expect("Neptune orbits")
            .points,
    )
    .expect("Neptune has a period");
    assert!(
        ((hi_two - jd) * 2.0 - neptune_period).abs() < 1e-6,
        "the span follows Neptune, not Mercury"
    );
}

#[test]
fn nothing_displayed_falls_back_to_the_month_window() {
    let jd = 2_461_366.5;
    assert_eq!(solar_time_span_for(jd, &[]), solar_time_span(jd));
    // A path with no usable points contributes nothing and never
    // poisons the span of the others.
    let degenerate = SolarPath {
        body: 11,
        points: Vec::new(),
    };
    let earth = unit_circle_orbit(3, 1.0);
    let (lo, hi) = solar_time_span_for(jd, &[degenerate, earth.clone()]);
    assert!(
        ((hi - lo) - epher_core::astro::SIDEREAL_YEAR_DAYS).abs() < 1e-6,
        "the moon's empty orbit is skipped"
    );
}

// ===== the sweep bands and show presets (ADR-0107) =====

#[test]
fn a_fixed_band_pins_the_sweep_to_its_reference_orbit() {
    use epher_core::astro::{solar_time_span_for_band, SolarBand};
    let jd = 2_461_366.5;
    let scene = epher_core::astro::solar_scene(jd).expect("the scene builds");
    let period = |body: i64| {
        epher_core::astro::orbit_period_days(
            &scene
                .orbits
                .iter()
                .find(|p| p.body == body)
                .expect("orbit")
                .points,
        )
        .expect("period")
    };
    for (band, body) in [(SolarBand::Inner, 4), (SolarBand::Giants, 5)] {
        let (lo, hi) = solar_time_span_for_band(jd, band, &scene, &[]);
        assert!((lo + hi - 2.0 * jd).abs() < 1e-9, "centered on jd");
        assert!(
            ((hi - lo) - period(body)).abs() < 1e-6,
            "{band:?}: one {body} orbit"
        );
    }
    // Inner is a little under two years, Giants about twelve.
    let (ilo, ihi) = solar_time_span_for_band(jd, SolarBand::Inner, &scene, &[]);
    assert!((680.0..690.0).contains(&(ihi - ilo)), "{}", ihi - ilo);
    let (glo, ghi) = solar_time_span_for_band(jd, SolarBand::Giants, &scene, &[]);
    assert!((4300.0..4370.0).contains(&(ghi - glo)), "{}", ghi - glo);
    // The reference orbit is read off the FULL scene: hiding Mars or
    // Jupiter changes nothing for a fixed band.
    let (a, b) = solar_time_span_for_band(jd, SolarBand::Inner, &scene, &[4, 5, 9]);
    assert_eq!((a, b), (ilo, ihi), "Inner ignores the checkboxes");
    // All is the ADR-0091 rule: the outermost SHOWN orbit.
    let all = solar_time_span_for_band(jd, SolarBand::All, &scene, &[]);
    assert_eq!(all, solar_time_span_for(jd, &scene.orbits));
    let all_no_pluto = solar_time_span_for_band(jd, SolarBand::All, &scene, &[9]);
    assert_eq!(
        all_no_pluto,
        solar_time_span_for(jd, &scene.shown(&[9]).orbits)
    );
    assert!(all_no_pluto.1 - all_no_pluto.0 < all.1 - all.0);
    // Nothing shown: All keeps the month fallback, a fixed band its orbit.
    let nothing = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    assert_eq!(
        solar_time_span_for_band(jd, SolarBand::All, &scene, &nothing),
        solar_time_span(jd)
    );
    assert_eq!(
        solar_time_span_for_band(jd, SolarBand::Giants, &scene, &nothing),
        (glo, ghi)
    );
}

#[test]
fn the_show_presets_check_their_band_and_pluto_stays_with_all() {
    use epher_core::astro::SolarBand;
    assert_eq!(SolarBand::Inner.hidden_bodies(), vec![5, 6, 7, 8, 9]);
    assert_eq!(SolarBand::Giants.hidden_bodies(), vec![1, 2, 3, 4, 9]);
    assert!(SolarBand::All.hidden_bodies().is_empty());
    // The presets partition the eight planets: what one shows, the
    // other hides. Pluto belongs to neither band - both presets hide
    // it, and only All shows it.
    for body in 1..=8 {
        let inner = SolarBand::Inner.hidden_bodies().contains(&body);
        let giant = SolarBand::Giants.hidden_bodies().contains(&body);
        assert_ne!(inner, giant, "body {body} is in exactly one band's preset");
    }
    assert!(!SolarBand::is_inner(9) && !SolarBand::is_giant(9));
    assert!(SolarBand::Inner.hidden_bodies().contains(&9));
    assert!(SolarBand::Giants.hidden_bodies().contains(&9));
    assert!(SolarBand::is_inner(1) && SolarBand::is_inner(4));
    assert!(SolarBand::is_giant(5) && SolarBand::is_giant(8));
    // A preset applied through the shared filter keeps the pinned Sun.
    let scene = epher_core::astro::solar_scene(2_461_366.5).expect("scene");
    for band in SolarBand::ALL {
        let shown = scene.shown(&band.hidden_bodies());
        assert!(shown
            .dots
            .iter()
            .any(|d| d.body == epher_core::astro::SUN_BODY));
        let outermost = shown.orbits.iter().map(|p| p.body).max();
        match band {
            SolarBand::Inner => assert_eq!(outermost, Some(4)),
            SolarBand::Giants => assert_eq!(outermost, Some(8)),
            SolarBand::All => assert_eq!(outermost, Some(9)),
        }
    }
    let names: Vec<&str> = SolarBand::ALL.iter().map(|b| b.name()).collect();
    assert_eq!(names, ["Inner", "Giants", "All"]);
}

// ===== the epoch line (ADR-0106) =====

#[test]
fn the_epoch_label_names_the_date_and_the_julian_date() {
    use epher_core::astro::{jd_date_time, solar_epoch_label};
    // JD 2459031.5 is 2020-07-01 00:00 UTC.
    let jd = 2_459_031.5;
    assert_eq!(jd_date_time(jd).unwrap(), "2020-07-01 00:00");
    assert_eq!(solar_epoch_label(jd), "2020-07-01 00:00 UTC · JD 2459031.5");
    // Noon the same day.
    assert_eq!(jd_date_time(jd + 0.5).unwrap(), "2020-07-01 12:00");
    // A tenth of a day is 02:24.
    assert_eq!(jd_date_time(jd + 0.1).unwrap(), "2020-07-01 02:24");
    assert_eq!(
        solar_epoch_label(jd + 0.1),
        "2020-07-01 02:24 UTC · JD 2459031.6"
    );
    // One JD spelling for the epoch line and the knob: three decimals at
    // most, trailing zeros dropped (a half day is `.5`, not `.500`).
    assert_eq!(
        solar_epoch_label(2_461_404.057),
        "2026-12-29 13:22 UTC · JD 2461404.057"
    );
    // The same conversion `date`/`time` use: a JD that rounds up to
    // the next minute carries, and one that rounds past midnight
    // carries into the day.
    assert_eq!(
        jd_date_time(jd + 86_399.6 / 86_400.0).unwrap(),
        "2020-07-02 00:00"
    );
    // Years before 1 keep astronomical numbering's sign: the epoch,
    // JD 0, is 1 January -4712 at noon.
    assert_eq!(jd_date_time(0.0).unwrap(), "-4712-01-01 12:00");
    // A Julian Date before the epoch, or one that is no number at all,
    // is refused, and the pane's label degrades to the Julian Date
    // instead of an error.
    assert!(jd_date_time(-1.0).is_err());
    assert_eq!(solar_epoch_label(-1.0), "JD -1");
    assert!(jd_date_time(f64::NAN).is_err());
    assert!(jd_date_time(f64::INFINITY).is_err());
    assert!(solar_epoch_label(f64::NAN).starts_with("JD "));
}
