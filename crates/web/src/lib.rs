//! epher-web, the Yew frontend compiled to `wasm32-unknown-unknown`, shared by
//! the PWA and the Tauri desktop shell (ADR-0001).
//!
//! A thin component over the shared [`Session`]: input line, result, history,
//! and the graph panel (ADR-0006/0014, the core samples and analyzes, this
//! file is presentation glue: curves, trace, points of interest, sliders).
//! Inside the desktop shell, persistence goes through the native store via
//! the Tauri IPC bridge (ADR-0010); in the browser, the session is the whole
//! state.

mod bridge;
pub mod graph;

use crate::graph::{Graph, Graph3D};
use bridge::{Bridge, InitState};
use epher_core::graph::{
    analyze, free_names, parse_graph_source, sample_data_plot, sample_spec, CurveKind, CurveSpec,
    DataPlot, InterestPoint, SampledCurve,
};
use epher_core::{CatalogKind, DisplayPrefs, Env, HistoryEntry, Notation, Session, Value};
use epher_i18n::Localizer;
use epher_shell::{classify, message, prepare};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlElement, HtmlInputElement, HtmlTextAreaElement};
use yew::events::{InputEvent, SubmitEvent};
use yew::prelude::*;

/// Live graph-interaction state. The SVG's event listeners are attached
/// once, at mount, so the callbacks they hold must read current values,
/// but a cloned `UseStateHandle` reads the snapshot it was created with
/// (Yew replaces the handle's inner `Rc` on every `set`). This cell is the
/// live copy; the Yew states mirror it for rendering.
#[derive(Default)]
struct GraphLive {
    curves: Vec<SampledCurve>,
    trace: Option<graph::TracePoint>,
    /// The environment the pane's plots were DRAWN against (ADR-0012
    /// amendment): a multi-piece submit runs in a script scope that
    /// closes before the session is published, and its definitions do
    /// not cross back — yet every re-sample (zoom, reset, slider, tick)
    /// must still see them, or the pane silently wipes. Re-samples
    /// absorb this over the live session (fresh bindings win, stored
    /// defs fill the gaps).
    draw_env: Option<Env>,
}

/// A running parameter animation (ADR-0015): the constant `name` steps by
/// `step` between `lo` and `hi`, wrapping around; `value` is the next value
/// to apply on the coming tick.
#[derive(Debug, Clone, PartialEq)]
struct PlaySpec {
    name: String,
    lo: f64,
    hi: f64,
    step: f64,
    value: f64,
    /// The 3D viewBox frozen at play start: while playing, the plot keeps
    /// this box so the layout (and the pause button) stay put.
    freeze: Option<String>,
}

impl PlaySpec {
    fn ticked(&self) -> PlaySpec {
        let mut next = self.value + self.step;
        if next > self.hi {
            next = self.lo;
        }
        PlaySpec {
            value: next,
            ..self.clone()
        }
    }
}

/// Re-span a running solar play for a new sweep band or hidden set
/// (#459, ADR-0107, ADR-0109): playback keeps running at the watched
/// value, the window re-centres on it at the band's width, the 200-tick
/// step follows the new span (~24 s per cycle), and `new_freeze`
/// refreshes the frozen frame when the hidden set changed the fit.
fn respan_solar_play(
    play: &UseStateHandle<Option<PlaySpec>>,
    play_cell: &UseStateHandle<Rc<RefCell<Option<PlaySpec>>>>,
    band: epher_core::astro::SolarBand,
    scene: &epher_core::astro::SolarScene,
    hidden: &[i64],
    new_freeze: Option<Option<String>>,
) {
    let Some(spec) = (*play_cell).borrow().clone() else {
        return;
    };
    let (lo, hi) = solar_band_span(spec.value, band, scene, hidden);
    let step = play_step(lo, hi);
    let updated = PlaySpec {
        lo,
        hi,
        step,
        freeze: new_freeze.unwrap_or(spec.freeze.clone()),
        ..spec
    };
    play.set(Some(updated.clone()));
    *play_cell.borrow_mut() = Some(updated);
}

/// The names of session constants any plotted expression references; each
/// becomes a live slider (ADR-0014). Surfaces count too (ADR-0015): their
/// constants animate the mesh the same way.
/// The slider span for a constant whose value is `v`: the base −10..10
/// window while the value lives inside it, otherwise a tight v±2 window.
/// A raw `min(-10, v-2) .. max(10, v+2)` union turns a Julian Date
/// (≈ 2.46e6) into a 2.46-million-wide slider no one can drag, and play
/// would wrap from v to −10 the first cycle. The window changes ONLY
/// outside the base span (ADR-0055): an earlier ±8 cutoff let the window
/// chase the value between 8 and 10, so the thumb jumped back mid-track
/// while dragging or playing instead of travelling to the end and
/// wrapping cleanly. The tight window keeps the ADR-0015 play cycle
/// honest for large constants: step 0.1 over v±2 loops in ≈ 5 s.
fn slider_span(v: f64) -> (f64, f64) {
    if (-10.0..=10.0).contains(&v) {
        (-10.0, 10.0)
    } else {
        (v - 2.0, v + 2.0)
    }
}

/// The FALLBACK slider/play span for a SOLAR pane's time constant
/// (ADR-0090): the drawn Julian Date ±
/// [`epher_core::astro::SOLAR_TIME_WINDOW_DAYS`] — a month-wide
/// window, not the generic large-constant ±2 (Earth crosses ~2° over
/// that whole track and play reads as frozen). The generic rule keeps
/// governing every other pane. The solar knob's real span follows the
/// displayed bodies: see [`solar_slider_span_shown`].
pub fn solar_slider_span(v: f64) -> (f64, f64) {
    epher_core::astro::solar_time_span(v)
}

/// The slider/play span for a SOLAR pane's time constant with the
/// legend's per-body checkboxes applied (ADR-0091): the drawn Julian
/// Date ± half the orbital period of the OUTERMOST DISPLAYED body, so
/// one ~24 s play cycle completes exactly that body's full orbit.
/// With no orbit-bearing body displayed (every checkbox unchecked,
/// the ADR-0039 empty pane) the month window stands.
pub fn solar_slider_span_shown(
    v: f64,
    scene: &epher_core::astro::SolarScene,
    hidden: &[i64],
) -> (f64, f64) {
    let shown: Vec<epher_core::astro::SolarPath> = scene
        .orbits
        .iter()
        .filter(|p| !hidden.contains(&p.body))
        .cloned()
        .collect();
    epher_core::astro::solar_time_span_for(v, &shown)
}

/// The sweep-band window for a solar pane's time knob (#459,
/// ADR-0107): `Inner` pins one cycle to Mars's orbit and `Giants` to
/// Jupiter's (reference bodies read from the FULL scene, whatever the
/// legend hides), while `All` keeps ADR-0091's outermost shown orbit
/// rule (and the month fallback when nothing is shown). Wraps core's
/// [`epher_core::astro::solar_time_span_for_band`] so the pane and its
/// pure tests share one rule.
pub fn solar_band_span(
    centre: f64,
    band: epher_core::astro::SolarBand,
    scene: &epher_core::astro::SolarScene,
    hidden: &[i64],
) -> (f64, f64) {
    epher_core::astro::solar_time_span_for_band(centre, band, scene, hidden)
}

/// The Fluent key naming a sweep band's button (ADR-0107): the frame
/// presets and the sweep selector share the same three labels.
fn solar_band_key(band: epher_core::astro::SolarBand) -> &'static str {
    use epher_core::astro::SolarBand;
    match band {
        SolarBand::Inner => "solar3d-band-inner",
        SolarBand::Giants => "solar3d-band-giants",
        SolarBand::All => "solar3d-band-all",
    }
}

/// The anchored-window rule for a solar time knob (#459, ADR-0109,
/// superseding ADR-0090/0091's value-centred span for the solar knob
/// only): once a window is drawn it stays put while the user scrubs;
/// the live value travels INSIDE the fixed min and max instead of
/// dragging the track along with it. `anchor` is that frozen `(lo, hi)`;
/// `None` means the pane has just appeared or a structural change landed
/// (fresh pane, legend toggle, preset, sweep change, start of play), so
/// the window is drawn around `value` (the pane's drawn instant) under
/// the sweep band. Curve knobs never use this rule.
pub fn solar_knob_window(
    anchor: Option<(f64, f64)>,
    value: f64,
    band: epher_core::astro::SolarBand,
    scene: &epher_core::astro::SolarScene,
    hidden: &[i64],
) -> (f64, f64) {
    anchor.unwrap_or_else(|| solar_band_span(value, band, scene, hidden))
}

/// What a solar time knob's value cell says for the Julian Date it
/// holds (ADR-0106): the calendar date and clock time as the cell's
/// text, the Julian Date beside it in a muted span, and the pane's
/// epoch label as the cell's title. Every piece is a core helper's own
/// spelling - the pane never writes a date itself - so the knob, the
/// epoch line and the `date`/`time`/`iso` builtins can never disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolarKnobValue {
    /// `2020-07-01 00:00`; a Julian Date the calendar refuses (before
    /// its epoch) is the Julian Date alone, as the epoch line degrades.
    pub date_time: String,
    /// `JD 2459031.5`, to set beside the date; `None` when it would only
    /// repeat `date_time`.
    pub jd: Option<String>,
    /// The cell's title: the epoch line's label, `2020-07-01 00:00 UTC ·
    /// JD 2459031.5`.
    pub title: String,
}

/// The solar time knob's value for the Julian Date `jd`; see
/// [`SolarKnobValue`].
pub fn solar_knob_value(jd: f64) -> SolarKnobValue {
    let title = epher_core::astro::solar_epoch_label(jd);
    match epher_core::astro::jd_date_time(jd) {
        Ok(date_time) => SolarKnobValue {
            date_time,
            jd: Some(epher_core::astro::jd_label(jd)),
            title,
        },
        Err(_) => SolarKnobValue {
            date_time: epher_core::astro::jd_label(jd),
            jd: None,
            title,
        },
    }
}

/// The play-loop step for a span: 200 ticks per full cycle at the
/// loop's 120 ms cadence, so a cycle always lasts ~24 s (ADR-0015's
/// vendor-norm speed) whatever the span's width. Over the base −10..10
/// span this is the historical 0.1 exactly; over the solar month
/// window it is 0.3 days per tick, where the inner planets visibly
/// travel frame to frame.
pub fn play_step(lo: f64, hi: f64) -> f64 {
    (hi - lo) / 200.0
}

/// Whether the tune panel offers `name` a slider (ADR-0014/0015): a
/// constant the user defined — interactively this session (the
/// session's const sources) or inside the script that drew the current
/// pane. A script's constants evaporate from the session when its
/// scope closes (ADR-0012 amendment — merging them back was considered
/// and rejected), so the published session never records their
/// sources; the pane's knobs must survive the close exactly as the
/// pane's re-samples do, through the draw-time environment. Built-in
/// constants (`pi`, `h`) are inherited, never defined here, and get no
/// slider.
fn slider_gate(session: &Session, draw_env: Option<&Env>, name: &str) -> bool {
    session.const_sources().contains_key(name) || draw_env.is_some_and(|e| e.defines(name))
}

/// The value a tune-panel row shows: the session's constant first
/// (fresh — a slider drag or play tick rewrites it in place,
/// ADR-0014), falling back to the draw-time snapshot for a
/// script-scoped constant the session never received.
pub fn tune_value(session: &Session, draw_env: Option<&Env>, name: &str) -> Option<f64> {
    const_value(session, name).or_else(|| {
        draw_env.and_then(|e| match e.constant(name) {
            Some(Value::Float(v)) => Some(*v),
            _ => None,
        })
    })
}

pub fn slider_names(
    curves: &[SampledCurve],
    surfaces: &[epher_core::graph::Surface],
    session: &Session,
    draw_env: Option<&Env>,
) -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    for c in curves {
        let mut visit = |expr: &epher_core::Expression| {
            let mut found = std::collections::BTreeSet::new();
            free_names(expr, &mut found);
            for n in found {
                if slider_gate(session, draw_env, &n) {
                    names.insert(n);
                }
            }
        };
        match &c.kind {
            CurveKind::Cartesian(e) => visit(e),
            CurveKind::Parametric { x, y } => {
                visit(x);
                visit(y);
            }
            CurveKind::Polar(e) => visit(e),
            CurveKind::Implicit(e) => visit(e),
        }
    }
    for surface in surfaces {
        if let Ok((expr, _)) = epher_core::graph::parse_surface_source(&surface.source) {
            let mut found = std::collections::BTreeSet::new();
            free_names(&expr, &mut found);
            for n in found {
                if slider_gate(session, draw_env, &n) {
                    names.insert(n);
                }
            }
        }
    }
    names.into_iter().collect()
}

/// The constants a 3D curve set references; the 3D pane's sliders
/// (ADR-0054).
pub fn curve3d_slider_names(
    curves: &[epher_core::graph::SpaceCurve],
    session: &Session,
    draw_env: Option<&Env>,
) -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    for c in curves {
        if let Ok((x, y, z, _)) = epher_core::graph::parse_space_curve_source(&c.source) {
            let mut found = std::collections::BTreeSet::new();
            free_names(&x, &mut found);
            free_names(&y, &mut found);
            free_names(&z, &mut found);
            for n in found {
                if slider_gate(session, draw_env, &n) {
                    names.insert(n);
                }
            }
        }
    }
    names.into_iter().collect()
}

/// The constants the solar pane's time expression references; the source
/// is stored as written (e.g. `t` or `now() + 10`), so its free names come
/// straight from the expression tree (ADR-0037).
pub fn solar_slider_names(source: &str, session: &Session, draw_env: Option<&Env>) -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    if let Ok(expr) = epher_core::parse(source) {
        let mut found = std::collections::BTreeSet::new();
        free_names(&expr, &mut found);
        for n in found {
            if slider_gate(session, draw_env, &n) {
                names.insert(n);
            }
        }
    }
    names.into_iter().collect()
}

/// The visible name of the synthetic anonymous time knob a solar pane
/// shows when its time expression references no tunable constant
/// (#458, ADR-0109).
pub const SOLAR_TIME_KNOB: &str = "t";

/// One time-knob row a solar pane lists: `synthetic` marks the
/// anonymous `t` knob bound to the scene's own instant (it defines no
/// session constant and adds nothing to history).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolarKnob {
    pub name: String,
    pub synthetic: bool,
}

/// Which time knobs a solar pane lists (#458, ADR-0109): none without a
/// drawn scene; with a scene, the tunable constants its time expression
/// references when it references any, otherwise the single anonymous
/// `t` knob bound to the scene's own instant - so a literal
/// `jd(2020, 7, 1)` or `now()` is scrubbable and playable without
/// defining a constant, while a constant-knob pane never gets a second
/// knob.
pub fn solar_pane_knobs(
    source: Option<&str>,
    has_scene: bool,
    session: &Session,
    draw_env: Option<&Env>,
) -> Vec<SolarKnob> {
    if !has_scene {
        return Vec::new();
    }
    let names = source
        .map(|src| solar_slider_names(src, session, draw_env))
        .unwrap_or_default();
    if names.is_empty() {
        vec![SolarKnob {
            name: SOLAR_TIME_KNOB.to_string(),
            synthetic: true,
        }]
    } else {
        names
            .into_iter()
            .map(|name| SolarKnob {
                name,
                synthetic: false,
            })
            .collect()
    }
}

/// Whether a row named `name` is the synthetic anonymous solar time knob
/// for the pane's current state: [`solar_pane_knobs`] decides, so a drag
/// or a play tick applies the anonymous knob by the same rule the row
/// builder renders it with.
fn is_synthetic_solar_knob(
    source: Option<&str>,
    has_scene: bool,
    name: &str,
    session: &Session,
    draw_env: Option<&Env>,
) -> bool {
    solar_pane_knobs(source, has_scene, session, draw_env)
        .iter()
        .any(|k| k.synthetic && k.name == name)
}

/// Apply a step of the anonymous solar time knob (ADR-0109, #458): it
/// defines no session constant and writes no history, rebuilding the
/// scene at the chosen instant instead. Returns true when `name` is that
/// knob and the step was applied; false for an ordinary constant knob.
fn apply_synthetic_solar_knob(
    name: &str,
    value: f64,
    session: &Session,
    draw_env: Option<&Env>,
    solar_source: Option<&str>,
    solar_handle: &UseStateHandle<Option<epher_core::astro::SolarScene>>,
) -> bool {
    if !is_synthetic_solar_knob(
        solar_source,
        (**solar_handle).is_some(),
        name,
        session,
        draw_env,
    ) {
        return false;
    }
    let mut solar = (**solar_handle).clone();
    if let Ok(fresh) = epher_core::astro::solar_scene(value) {
        solar = Some(fresh);
    }
    solar_handle.set(solar);
    true
}

/// The spec that would reproduce a sampled curve (slider re-sampling).
fn curve_spec(c: &SampledCurve) -> CurveSpec {
    CurveSpec {
        kind: c.kind.clone(),
        domain: c.domain,
        fill: c.fill,
    }
}

/// The environment re-samples run against: the live session (fresh
/// bindings — moved constants, `ans`) with the pane's draw-time
/// definitions absorbed. A script-scoped `def` draws its plot but does
/// not cross back into the session (ADR-0012 amendment), so without the
/// absorbed snapshot every re-sample would silently drop the curve:
/// `sample_spec` reports a fully-undefined domain as `Ok` with no
/// points, not an error.
fn sampling_env(session: &Session, draw_env: Option<&Env>) -> Env {
    let mut env = session.env().clone();
    if let Some(draw) = draw_env {
        env.absorb_defs(draw);
    }
    env
}

/// Re-sample every curve against the (possibly changed) sampling
/// environment. A re-sample that loses every point (`Ok` with no
/// samples — the definition is gone from the env, or the domain is
/// fully undefined) never replaces drawn samples: the pane keeps
/// rendering what the user drew instead of silently wiping it, and an
/// errored re-sample keeps them too. `pub` so the graph tests drive
/// this real loop instead of hand-copying its guard.
pub fn resample(curves: &mut [SampledCurve], env: &Env) {
    for c in curves.iter_mut() {
        if let Ok(samples) = sample_spec(&curve_spec(c), 120, env) {
            if !samples.is_empty() || c.samples.is_empty() {
                c.samples = samples;
            }
        }
    }
}

/// Re-sample every surface against the current environment (a moved
/// constant changes the mesh).
fn resample_surfaces(surfaces: &mut [epher_core::graph::Surface], env: &Env) {
    for surface in surfaces.iter_mut() {
        if let Ok(fresh) = epher_core::graph::sample_surface(&surface.source, 30, env) {
            *surface = fresh;
        }
    }
}

/// Re-sample every 3D parametric curve against the current environment
/// (ADR-0054): a moved constant reshapes the curve.
fn resample_space_curves(curves: &mut [epher_core::graph::SpaceCurve], env: &Env) {
    for c in curves.iter_mut() {
        if let Ok(fresh) = epher_core::graph::sample_space_curve(&c.source, 240, env) {
            *c = fresh;
        }
    }
}

/// Does a space curve's source reference this name? (The animation
/// tick re-samples only the curves that do.)
fn space_curve_references(curve: &epher_core::graph::SpaceCurve, name: &str) -> bool {
    match epher_core::graph::parse_space_curve_source(&curve.source) {
        Ok((x, y, z, _)) => {
            let mut found = std::collections::BTreeSet::new();
            free_names(&x, &mut found);
            free_names(&y, &mut found);
            free_names(&z, &mut found);
            found.contains(name)
        }
        Err(_) => false,
    }
}

/// Rebuild the solar system scene when its time expression references a
/// session constant - `const t = now(); solar3d t` replays through
/// the existing playback transport (ADR-0037). A scene whose expression
/// mentions no constant never rebuilds.
fn resample_solar(
    solar: &mut Option<epher_core::astro::SolarScene>,
    source: &Option<String>,
    env: &Env,
) {
    let Some(_scene) = solar.as_ref() else {
        return;
    };
    let Some(src) = source.as_deref() else {
        return;
    };
    let mut names = std::collections::BTreeSet::new();
    if let Ok(expr) = epher_core::parse(src) {
        epher_core::graph::free_names(&expr, &mut names);
    }
    if !names.iter().any(|n| env.constant(n).is_some()) {
        return;
    }
    if let Ok(jd) = epher_core::astro::eval_jd(src, env) {
        if let Ok(fresh) = epher_core::astro::solar_scene(jd) {
            *solar = Some(fresh);
        }
    }
}

/// Does the curve's expression reference `name`? The animation tick only
/// re-samples what moves (ADR-0015): curves that do not mention the
/// animated constant keep their samples.
fn curve_references(c: &SampledCurve, name: &str) -> bool {
    let mut names = std::collections::BTreeSet::new();
    match &c.kind {
        epher_core::graph::CurveKind::Cartesian(e) => epher_core::graph::free_names(e, &mut names),
        epher_core::graph::CurveKind::Parametric { x, y } => {
            epher_core::graph::free_names(x, &mut names);
            epher_core::graph::free_names(y, &mut names);
        }
        epher_core::graph::CurveKind::Polar(e) => epher_core::graph::free_names(e, &mut names),
        epher_core::graph::CurveKind::Implicit(e) => epher_core::graph::free_names(e, &mut names),
    }
    names.contains(name)
}

/// The surface counterpart of [`curve_references`].
fn surface_references(surface: &epher_core::graph::Surface, name: &str) -> bool {
    let Ok((expr, _)) = epher_core::graph::parse_surface_source(&surface.source) else {
        return true; // unknown: re-sample to be safe
    };
    let mut names = std::collections::BTreeSet::new();
    epher_core::graph::free_names(&expr, &mut names);
    names.contains(name)
}

/// Localized renderer labels for the analyzed points of interest.
fn poi_labels(points: &[InterestPoint], localizer: &Localizer) -> Vec<graph::Poi> {
    points
        .iter()
        .map(|p| {
            let key = match p.kind {
                epher_core::graph::InterestKind::Root => "poi-root",
                epher_core::graph::InterestKind::Intersection => "poi-intersection",
                epher_core::graph::InterestKind::Maximum => "poi-maximum",
                epher_core::graph::InterestKind::Minimum => "poi-minimum",
            };
            graph::Poi {
                kind: p.kind,
                label: localizer.lookup(key),
                x: p.x,
                y: p.y,
                curve: p.curve,
            }
        })
        .collect()
}

/// The user-facing line for a core error (ADR-0098): an error with a
/// message key goes through the shared catalogue helper with its typed
/// arguments; anything without a key yet keeps the English Display
/// line. The graph pane's direct sampling paths need this wrapper
/// because they call the core samplers with the session env instead of
/// through submit, whose errors the session renderer already
/// localises.
fn error_line(e: &epher_core::EpherError, localizer: &Localizer) -> String {
    epher_i18n::error_line(
        localizer,
        e.message_key(),
        &e.message_args(),
        &e.to_string(),
    )
}

/// Point the session's error rendering at this Localizer (ADR-0098).
/// Called wherever the Localizer is resolved or replaced: mount, the
/// store apply, the startup language load, the menu, and the language
/// command, so a language switch localises later errors without a
/// reload. The submit path clones the live session, and the renderer
/// travels with the clone (an Arc field), so one install covers the
/// submissions read from that snapshot.
fn install_error_renderer(session: &mut Session, localizer: &Localizer) {
    let localizer = localizer.clone();
    session.set_error_renderer(Some(Box::new(move |e| error_line(e, &localizer))));
}

/// The value of a session constant as an f64, when it is one.
fn const_value(session: &Session, name: &str) -> Option<f64> {
    match session.env().constant(name)? {
        Value::Float(v) => Some(*v),
        _ => None,
    }
}

/// The curve whose sampled points are the closest to a trace position.
fn curve_at(curves: &[SampledCurve], index: usize) -> Option<&SampledCurve> {
    curves.get(index)
}

// ===== keypad (ADR-0016) =====

/// What a keypad press does: insert text at the cursor, insert `name(`,
/// submit the form, clear the entry, or backspace. The scripting language
/// itself is untouched; the keypad is a second spelling of the same input.
#[derive(Clone, Copy, PartialEq)]
enum KeyAction {
    Text(&'static str),
    Call(&'static str),
    Submit,
    Clear,
    Backspace,
}

/// The FTL key of a key's meaning (ADR-0039): `key-hint-*`. Empty for
/// the self-evident digit keys, whose labels speak for themselves.
struct KeyDef {
    label: &'static str,
    act: KeyAction,
    cls: &'static str,
    hint: &'static str,
}

struct TabDef {
    id: &'static str,
    label: &'static str,
    i18n: &'static str,
    keys: &'static [KeyDef],
}

const fn key(label: &'static str, act: KeyAction, cls: &'static str, hint: &'static str) -> KeyDef {
    KeyDef {
        label,
        act,
        cls,
        hint,
    }
}

/// Every function, constant, and command the language supports, grouped
/// like a scientific calculator's key banks (ADR-0016). Labels are the
/// language tokens themselves (ADR-0007; the language is never
/// localized); `÷`/`×`/`−` show the operator glyphs but insert the ASCII
/// tokens the language spells them with.
static TABS: &[TabDef] = &[
    TabDef {
        id: "digits",
        label: "123",
        i18n: "keypad-tab-digits",
        keys: &[
            key("C", KeyAction::Clear, "act", "key-hint-clear"),
            key("⌫", KeyAction::Backspace, "act", "key-hint-backspace"),
            key("(", KeyAction::Text("("), "op", "key-hint-lpar"),
            key(")", KeyAction::Text(")"), "op", "key-hint-rpar"),
            key("÷", KeyAction::Text("/"), "op", "key-hint-div"),
            key("7", KeyAction::Text("7"), "", ""),
            key("8", KeyAction::Text("8"), "", ""),
            key("9", KeyAction::Text("9"), "", ""),
            key("×", KeyAction::Text("*"), "op", "key-hint-mul"),
            key("−", KeyAction::Text("-"), "op", "key-hint-sub"),
            key("4", KeyAction::Text("4"), "", ""),
            key("5", KeyAction::Text("5"), "", ""),
            key("6", KeyAction::Text("6"), "", ""),
            key("+", KeyAction::Text("+"), "op", "key-hint-add"),
            key("^", KeyAction::Text("^"), "op", "key-hint-pow"),
            key("1", KeyAction::Text("1"), "", ""),
            key("2", KeyAction::Text("2"), "", ""),
            key("3", KeyAction::Text("3"), "", ""),
            key(";", KeyAction::Text(";"), "op", "key-hint-semi"),
            key(",", KeyAction::Text(","), "op", "key-hint-comma"),
            key("0", KeyAction::Text("0"), "", ""),
            key(".", KeyAction::Text("."), "", ""),
            // The newline key (ADR-0016 amendment): ans lives on the
            // pigreco tab, and a real newline in the entry is how
            // multi-line scripts are composed on touch.
            key("\u{23CE}", KeyAction::Text("\n"), "op", "key-hint-newline"),
            key("=", KeyAction::Submit, "eq", "key-hint-equals"),
        ],
    },
    TabDef {
        id: "trig",
        label: "trig",
        i18n: "keypad-tab-trig",
        keys: &[
            key("sin", KeyAction::Call("sin"), "fn", "key-hint-sin"),
            key("cos", KeyAction::Call("cos"), "fn", "key-hint-cos"),
            key("tan", KeyAction::Call("tan"), "fn", "key-hint-tan"),
            key("asin", KeyAction::Call("asin"), "fn", "key-hint-asin"),
            key("acos", KeyAction::Call("acos"), "fn", "key-hint-acos"),
            key("atan", KeyAction::Call("atan"), "fn", "key-hint-atan"),
            key("sinh", KeyAction::Call("sinh"), "fn", "key-hint-sinh"),
            key("cosh", KeyAction::Call("cosh"), "fn", "key-hint-cosh"),
            key("tanh", KeyAction::Call("tanh"), "fn", "key-hint-tanh"),
            key("asinh", KeyAction::Call("asinh"), "fn", "key-hint-asinh"),
            key("acosh", KeyAction::Call("acosh"), "fn", "key-hint-acosh"),
            key("atanh", KeyAction::Call("atanh"), "fn", "key-hint-atanh"),
            key("deg", KeyAction::Call("deg"), "fn", "key-hint-deg"),
            key("rad", KeyAction::Call("rad"), "fn", "key-hint-rad"),
            key("atan2", KeyAction::Call("atan2"), "fn", "key-hint-atan2"),
        ],
    },
    TabDef {
        id: "func",
        label: "ƒ",
        i18n: "keypad-tab-func",
        keys: &[
            key("ln", KeyAction::Call("ln"), "fn", "key-hint-ln"),
            key("log", KeyAction::Call("log"), "fn", "key-hint-log"),
            key("log2", KeyAction::Call("log2"), "fn", "key-hint-log2"),
            key("logb", KeyAction::Call("logb"), "fn", "key-hint-logb"),
            key("exp", KeyAction::Call("exp"), "fn", "key-hint-exp"),
            key("sqrt", KeyAction::Call("sqrt"), "fn", "key-hint-sqrt"),
            key("cbrt", KeyAction::Call("cbrt"), "fn", "key-hint-cbrt"),
            key("root", KeyAction::Call("root"), "fn", "key-hint-root"),
            key("hypot", KeyAction::Call("hypot"), "fn", "key-hint-hypot"),
            key("abs", KeyAction::Call("abs"), "fn", "key-hint-abs"),
            key("floor", KeyAction::Call("floor"), "fn", "key-hint-floor"),
            key("ceil", KeyAction::Call("ceil"), "fn", "key-hint-ceil"),
            key("round", KeyAction::Call("round"), "fn", "key-hint-round"),
            key("trunc", KeyAction::Call("trunc"), "fn", "key-hint-trunc"),
            key("sign", KeyAction::Call("sign"), "fn", "key-hint-sign"),
            key("min", KeyAction::Call("min"), "fn", "key-hint-min"),
            key("max", KeyAction::Call("max"), "fn", "key-hint-max"),
            // Complex parts and calculus (ADR-0043, ADR-0055 keypad).
            key("re", KeyAction::Call("re"), "fn", "key-hint-re"),
            key("im", KeyAction::Call("im"), "fn", "key-hint-im"),
            key("arg", KeyAction::Call("arg"), "fn", "key-hint-arg"),
            key("conj", KeyAction::Call("conj"), "fn", "key-hint-conj"),
            key(
                "derivative",
                KeyAction::Call("derivative"),
                "fn",
                "key-hint-derivative",
            ),
            key(
                "integral",
                KeyAction::Call("integral"),
                "fn",
                "key-hint-integral",
            ),
        ],
    },
    TabDef {
        id: "num",
        label: "nΣ",
        i18n: "keypad-tab-num",
        keys: &[
            key("gcd", KeyAction::Call("gcd"), "fn", "key-hint-gcd"),
            key("lcm", KeyAction::Call("lcm"), "fn", "key-hint-lcm"),
            key("mod", KeyAction::Call("mod"), "fn", "key-hint-mod"),
            key("fact", KeyAction::Call("fact"), "fn", "key-hint-fact"),
            key("ncr", KeyAction::Call("ncr"), "fn", "key-hint-ncr"),
            key("npr", KeyAction::Call("npr"), "fn", "key-hint-npr"),
            key("sum", KeyAction::Call("sum"), "fn", "key-hint-sum"),
            key(
                "product",
                KeyAction::Call("product"),
                "fn",
                "key-hint-product",
            ),
            key("mean", KeyAction::Call("mean"), "fn", "key-hint-mean"),
            key("median", KeyAction::Call("median"), "fn", "key-hint-median"),
            key(
                "variance",
                KeyAction::Call("variance"),
                "fn",
                "key-hint-variance",
            ),
            key("stdev", KeyAction::Call("stdev"), "fn", "key-hint-stdev"),
            // The percent key (ADR-0042): the transparent /100 suffix.
            // It lives here, not on the digits tab: that bank is exactly
            // full (the = key spans two cells of the five-row grid), so
            // any addition scrolls the 123 tab (ADR-0042 amendment).
            key("%", KeyAction::Text("%"), "op", "key-hint-percent"),
            // The seeded-random keys (ADR-0045, ADR-0055 keypad): the
            // generator family joins the statistics bank.
            key(
                "randint",
                KeyAction::Call("randint"),
                "fn",
                "key-hint-randint",
            ),
            key("random", KeyAction::Call("random"), "fn", "key-hint-random"),
            key(
                "randseed",
                KeyAction::Call("randseed"),
                "fn",
                "key-hint-randseed",
            ),
            key("randn", KeyAction::Call("randn"), "fn", "key-hint-randn"),
        ],
    },
    TabDef {
        id: "data",
        label: "data",
        i18n: "keypad-tab-data",
        keys: &[
            // The data-type keys (ADR-0055 keypad): matrices `[[1,2],[3,4]]`,
            // lists `{1,2,3}`, and strings `"text"` are typed from one bank
            // (the 123 tab is untouched and holds no brackets).
            key("[", KeyAction::Text("["), "op", "key-hint-lsqb"),
            key("]", KeyAction::Text("]"), "op", "key-hint-rsqb"),
            key("{", KeyAction::Text("{"), "op", "key-hint-lbrace"),
            key("}", KeyAction::Text("}"), "op", "key-hint-rbrace"),
            key("\"", KeyAction::Text("\""), "op", "key-hint-quote"),
            key("det", KeyAction::Call("det"), "fn", "key-hint-det"),
            key("inv", KeyAction::Call("inv"), "fn", "key-hint-inv"),
            key(
                "transpose",
                KeyAction::Call("transpose"),
                "fn",
                "key-hint-transpose",
            ),
            key("rref", KeyAction::Call("rref"), "fn", "key-hint-rref"),
            key("dim", KeyAction::Call("dim"), "fn", "key-hint-dim"),
            key("str", KeyAction::Call("str"), "fn", "key-hint-str"),
            key("len", KeyAction::Call("len"), "fn", "key-hint-len"),
            // The string library (ADR-0064), beside the string types.
            key("upper", KeyAction::Call("upper"), "fn", "key-hint-upper"),
            key("lower", KeyAction::Call("lower"), "fn", "key-hint-lower"),
            key("trim", KeyAction::Call("trim"), "fn", "key-hint-trim"),
            key("substr", KeyAction::Call("substr"), "fn", "key-hint-substr"),
            key("split", KeyAction::Call("split"), "fn", "key-hint-split"),
            key("join", KeyAction::Call("join"), "fn", "key-hint-join"),
            key("find", KeyAction::Call("find"), "fn", "key-hint-find"),
            key(
                "replace",
                KeyAction::Call("replace"),
                "fn",
                "key-hint-replace",
            ),
            key("fixed", KeyAction::Call("fixed"), "fn", "key-hint-fixed"),
        ],
    },
    TabDef {
        id: "dist",
        label: "dist",
        i18n: "keypad-tab-dist",
        keys: &[
            // The stats-class keys (ADR-0054, ADR-0055 keypad): fits,
            // tests, and the distribution family in one bank.
            key("linreg", KeyAction::Call("linreg"), "fn", "key-hint-linreg"),
            key(
                "quadreg",
                KeyAction::Call("quadreg"),
                "fn",
                "key-hint-quadreg",
            ),
            key("expreg", KeyAction::Call("expreg"), "fn", "key-hint-expreg"),
            key("powreg", KeyAction::Call("powreg"), "fn", "key-hint-powreg"),
            key("logreg", KeyAction::Call("logreg"), "fn", "key-hint-logreg"),
            key("anova", KeyAction::Call("anova"), "fn", "key-hint-anova"),
            key(
                "ttestpaired",
                KeyAction::Call("ttestpaired"),
                "fn",
                "key-hint-ttestpaired",
            ),
            key(
                "normcdf",
                KeyAction::Call("normcdf"),
                "fn",
                "key-hint-normcdf",
            ),
            key(
                "normpdf",
                KeyAction::Call("normpdf"),
                "fn",
                "key-hint-normpdf",
            ),
            key(
                "invnorm",
                KeyAction::Call("invnorm"),
                "fn",
                "key-hint-invnorm",
            ),
            key("tcdf", KeyAction::Call("tcdf"), "fn", "key-hint-tcdf"),
            key("tpdf", KeyAction::Call("tpdf"), "fn", "key-hint-tpdf"),
            key("invt", KeyAction::Call("invt"), "fn", "key-hint-invt"),
            key("ttest", KeyAction::Call("ttest"), "fn", "key-hint-ttest"),
            key(
                "tinterval",
                KeyAction::Call("tinterval"),
                "fn",
                "key-hint-tinterval",
            ),
            key("ztest", KeyAction::Call("ztest"), "fn", "key-hint-ztest"),
            key(
                "zinterval",
                KeyAction::Call("zinterval"),
                "fn",
                "key-hint-zinterval",
            ),
            key(
                "binomcdf",
                KeyAction::Call("binomcdf"),
                "fn",
                "key-hint-binomcdf",
            ),
            key(
                "binompdf",
                KeyAction::Call("binompdf"),
                "fn",
                "key-hint-binompdf",
            ),
            key(
                "poissoncdf",
                KeyAction::Call("poissoncdf"),
                "fn",
                "key-hint-poissoncdf",
            ),
            key(
                "poissonpdf",
                KeyAction::Call("poissonpdf"),
                "fn",
                "key-hint-poissonpdf",
            ),
            key(
                "chi2cdf",
                KeyAction::Call("chi2cdf"),
                "fn",
                "key-hint-chi2cdf",
            ),
            key(
                "chi2pdf",
                KeyAction::Call("chi2pdf"),
                "fn",
                "key-hint-chi2pdf",
            ),
            key(
                "invchi2",
                KeyAction::Call("invchi2"),
                "fn",
                "key-hint-invchi2",
            ),
        ],
    },
    TabDef {
        id: "fin",
        label: "$",
        i18n: "keypad-tab-fin",
        keys: &[
            // The finance keys (ADR-0050, ADR-0055 keypad).
            key("tvm_n", KeyAction::Call("tvm_n"), "fn", "key-hint-tvm_n"),
            key("tvm_i", KeyAction::Call("tvm_i"), "fn", "key-hint-tvm_i"),
            key("tvm_pv", KeyAction::Call("tvm_pv"), "fn", "key-hint-tvm_pv"),
            key(
                "tvm_pmt",
                KeyAction::Call("tvm_pmt"),
                "fn",
                "key-hint-tvm_pmt",
            ),
            key("tvm_fv", KeyAction::Call("tvm_fv"), "fn", "key-hint-tvm_fv"),
            key("npv", KeyAction::Call("npv"), "fn", "key-hint-npv"),
            key("irr", KeyAction::Call("irr"), "fn", "key-hint-irr"),
            key("amort", KeyAction::Call("amort"), "fn", "key-hint-amort"),
            key(
                "compound_interest",
                KeyAction::Call("compound_interest"),
                "fn",
                "key-hint-compound_interest",
            ),
            key(
                "simple_interest",
                KeyAction::Call("simple_interest"),
                "fn",
                "key-hint-simple_interest",
            ),
        ],
    },
    TabDef {
        id: "conv",
        label: "0x",
        i18n: "keypad-tab-conv",
        keys: &[
            key("frac", KeyAction::Call("frac"), "fn", "key-hint-frac"),
            key("dec", KeyAction::Call("dec"), "fn", "key-hint-dec"),
            key("big", KeyAction::Call("big"), "fn", "key-hint-big"),
            key("bin", KeyAction::Call("bin"), "fn", "key-hint-bin"),
            key("oct", KeyAction::Call("oct"), "fn", "key-hint-oct"),
            key("hex", KeyAction::Call("hex"), "fn", "key-hint-hex"),
            key("!", KeyAction::Text("!"), "fn", "key-hint-fact"),
        ],
    },
    TabDef {
        id: "const",
        label: "π∇",
        i18n: "keypad-tab-const",
        keys: &[
            key("pi", KeyAction::Text("pi"), "fn", "key-hint-pi"),
            key("e", KeyAction::Text("e"), "fn", "key-hint-e"),
            key("tau", KeyAction::Text("tau"), "fn", "key-hint-tau"),
            key("phi", KeyAction::Text("phi"), "fn", "key-hint-phi"),
            key("x", KeyAction::Text("x"), "fn", "key-hint-x"),
            key("t", KeyAction::Text("t"), "fn", "key-hint-t"),
            key("ans", KeyAction::Text("ans"), "fn", "key-hint-ans"),
            key("graph", KeyAction::Text("graph "), "fn", "key-hint-graph"),
            key(
                "graph3d",
                KeyAction::Text("graph3d "),
                "fn",
                "key-hint-graph3d",
            ),
            key(
                "solar3d",
                KeyAction::Text("solar3d "),
                "fn",
                "key-hint-solar3d",
            ),
            key("table", KeyAction::Text("table "), "fn", "key-hint-table"),
        ],
    },
    TabDef {
        id: "astro",
        label: "☉",
        i18n: "keypad-tab-astro",
        keys: &[
            // time (ADR-0037)
            key("jd", KeyAction::Call("jd"), "fn", "key-hint-jd"),
            key("mjd", KeyAction::Call("mjd"), "fn", "key-hint-mjd"),
            key("date", KeyAction::Call("date"), "fn", "key-hint-date"),
            key("time", KeyAction::Call("time"), "fn", "key-hint-time"),
            key("iso", KeyAction::Call("iso"), "fn", "key-hint-iso"),
            key("now", KeyAction::Call("now"), "fn", "key-hint-now"),
            key(
                "delta_t",
                KeyAction::Call("delta_t"),
                "fn",
                "key-hint-delta_t",
            ),
            key("lst", KeyAction::Call("lst"), "fn", "key-hint-lst"),
            // angles
            key(
                "hms2deg",
                KeyAction::Call("hms2deg"),
                "fn",
                "key-hint-hms2deg",
            ),
            key(
                "dms2deg",
                KeyAction::Call("dms2deg"),
                "fn",
                "key-hint-dms2deg",
            ),
            key(
                "deg2hms",
                KeyAction::Call("deg2hms"),
                "fn",
                "key-hint-deg2hms",
            ),
            key(
                "deg2dms",
                KeyAction::Call("deg2dms"),
                "fn",
                "key-hint-deg2dms",
            ),
            key("kepler", KeyAction::Call("kepler"), "fn", "key-hint-kepler"),
            // positions
            key("ra", KeyAction::Call("ra"), "fn", "key-hint-ra"),
            key("decl", KeyAction::Call("decl"), "fn", "key-hint-decl"),
            key("dist", KeyAction::Call("dist"), "fn", "key-hint-dist"),
            key("alt", KeyAction::Call("alt"), "fn", "key-hint-alt"),
            key("az", KeyAction::Call("az"), "fn", "key-hint-az"),
            // events and brightness
            key("rise", KeyAction::Call("rise"), "fn", "key-hint-rise"),
            key("set", KeyAction::Call("set"), "fn", "key-hint-set"),
            key(
                "transit",
                KeyAction::Call("transit"),
                "fn",
                "key-hint-transit",
            ),
            key("mag", KeyAction::Call("mag"), "fn", "key-hint-mag"),
            key("phase", KeyAction::Call("phase"), "fn", "key-hint-phase"),
            key("illum", KeyAction::Call("illum"), "fn", "key-hint-illum"),
            key("diam", KeyAction::Call("diam"), "fn", "key-hint-diam"),
            key(
                "airmass",
                KeyAction::Call("airmass"),
                "fn",
                "key-hint-airmass",
            ),
            key("dawes", KeyAction::Call("dawes"), "fn", "key-hint-dawes"),
            key(
                "dist_mod",
                KeyAction::Call("dist_mod"),
                "fn",
                "key-hint-dist_mod",
            ),
            // flux and seasons
            key("mag2jy", KeyAction::Call("mag2jy"), "fn", "key-hint-mag2jy"),
            key("jy2mag", KeyAction::Call("jy2mag"), "fn", "key-hint-jy2mag"),
            key(
                "march_equinox",
                KeyAction::Call("march_equinox"),
                "fn",
                "key-hint-march_equinox",
            ),
            key(
                "june_solstice",
                KeyAction::Call("june_solstice"),
                "fn",
                "key-hint-june_solstice",
            ),
            key(
                "september_equinox",
                KeyAction::Call("september_equinox"),
                "fn",
                "key-hint-september_equinox",
            ),
            key(
                "december_solstice",
                KeyAction::Call("december_solstice"),
                "fn",
                "key-hint-december_solstice",
            ),
            // constants
            key("au", KeyAction::Text("au"), "fn", "key-hint-au"),
            key("pc", KeyAction::Text("pc"), "fn", "key-hint-pc"),
            key("ly", KeyAction::Text("ly"), "fn", "key-hint-ly"),
            key("c", KeyAction::Text("c"), "fn", "key-hint-c"),
            key("g", KeyAction::Text("g"), "fn", "key-hint-g"),
            key("h", KeyAction::Text("h"), "fn", "key-hint-h"),
            key("h_bar", KeyAction::Text("h_bar"), "fn", "key-hint-h_bar"),
            key("k_b", KeyAction::Text("k_b"), "fn", "key-hint-k_b"),
            key(
                "sigma_sb",
                KeyAction::Text("sigma_sb"),
                "fn",
                "key-hint-sigma_sb",
            ),
            key("m_sun", KeyAction::Text("m_sun"), "fn", "key-hint-m_sun"),
            key("r_sun", KeyAction::Text("r_sun"), "fn", "key-hint-r_sun"),
            key("l_sun", KeyAction::Text("l_sun"), "fn", "key-hint-l_sun"),
            key(
                "m_earth",
                KeyAction::Text("m_earth"),
                "fn",
                "key-hint-m_earth",
            ),
            key(
                "r_earth",
                KeyAction::Text("r_earth"),
                "fn",
                "key-hint-r_earth",
            ),
            // unit suffixes (the leading space is part of the literal)
            key("AU", KeyAction::Text(" AU"), "fn", "key-hint-u-au"),
            key("pc", KeyAction::Text(" pc"), "fn", "key-hint-u-pc"),
            key("ly", KeyAction::Text(" ly"), "fn", "key-hint-u-ly"),
            key("deg", KeyAction::Text(" deg"), "fn", "key-hint-u-deg"),
            key(
                "arcmin",
                KeyAction::Text(" arcmin"),
                "fn",
                "key-hint-u-arcmin",
            ),
            key(
                "arcsec",
                KeyAction::Text(" arcsec"),
                "fn",
                "key-hint-u-arcsec",
            ),
            key("min", KeyAction::Text(" min"), "fn", "key-hint-u-min"),
            key("hr", KeyAction::Text(" hr"), "fn", "key-hint-u-hr"),
            key("d", KeyAction::Text(" d"), "fn", "key-hint-u-d"),
            key("yr", KeyAction::Text(" yr"), "fn", "key-hint-u-yr"),
            key("Jy", KeyAction::Text(" Jy"), "fn", "key-hint-u-jy"),
        ],
    },
];

/// The name of a language in itself; the menu lists languages the way
/// their speakers write them, independent of the UI language.
fn native_language_name(code: &str) -> &str {
    match code {
        "en" => "English",
        "zh-CN" => "\u{7b80}\u{4f53}\u{4e2d}\u{6587}",
        "hi" => "\u{939}\u{93f}\u{928}\u{94d}\u{926}\u{940}",
        "es" => "Espa\u{f1}ol",
        "fr" => "Fran\u{e7}ais",
        "ar" => "\u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}\u{629}",
        "de" => "Deutsch",
        "pt" => "Portugu\u{ea}s",
        _ => code,
    }
}

/// File → Save: start a Blob download of `text` as `filename` (the
/// browser fallback when the save picker is unavailable).
/// The panes sit side by side from 880px up (ADR-0016); below that they
/// form a swipeable horizontal strip, so "show the graph" means sliding
/// the strip across. Mirrors the CSS breakpoint (879.98px).
fn mobile_layout() -> bool {
    web_sys::window()
        .and_then(|w| w.inner_width().ok())
        .and_then(|v| v.as_f64())
        .map(|w| w < 880.0)
        .unwrap_or(false)
}

/// Put text in the expression entry with the cursor at its end, and on
/// desktop layouts focus the entry. Loading a history pick, a shared
/// link (ADR-0038), and a double-clicked `.epher` file (ADR-0069) all
/// stage contents this way: placed, never auto-evaluated.
fn stage_in_entry(
    input: &UseStateHandle<String>,
    cursor_cell: &UseStateHandle<Rc<RefCell<(usize, usize)>>>,
    input_ref: &yew::NodeRef,
    text: String,
) {
    input.set(text.clone());
    *cursor_cell.borrow_mut() = (text.chars().count(), text.chars().count());
    if !mobile_layout() {
        if let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() {
            let _ = ta.focus();
        }
    }
}

/// The row the history walk (ADR-0093) currently recalls, if the entry
/// still shows the text it loaded: `recall` is `(displayed row, text)`,
/// and any other change to the entry ends the walk by construction, so
/// typing, a click on a row, a staged file, or the keypad need no
/// reset of their own. `None` when no walk is active.
fn recalled_row(recall: &Option<(usize, String)>, entry: &str) -> Option<usize> {
    recall
        .as_ref()
        .filter(|(_, text)| text == entry)
        .map(|(row, _)| *row)
}

/// One active grab-bar drag (ADR-0060): where the gesture began, the
/// heights it works between, and the flick velocity. Lives in a cell
/// the pointer handlers read and write without re-rendering, the
/// dragged height lands on the DOM directly. `pending_y` carries the
/// newest pointer sample; an armed animation frame applies it, so a
/// 1000 Hz mouse writes one height per display frame, not one per
/// event (`frame_armed` / `frame_handle` track that frame). `vel` is
/// the frame-to-frame velocity the release snap reads.
struct KeypadDrag {
    pointer_id: i32,
    y0: f64,
    start_h: f64,
    open_h: f64,
    last_y: f64,
    last_t: f64,
    pending_y: Option<f64>,
    frame_armed: bool,
    frame_handle: i32,
    vel: f64,
}

/// The drag's release decision (ADR-0060): collapse when the bar moved
/// down past half the keypad's height, or when the last samples show a
/// downward flick faster than 0.5 px/ms; an upward flick opens it; a
/// slow release springs back to wherever the majority of the keypad
/// already is. Pure so the threshold contract is testable off-wasm.
fn keypad_snap(current_h: f64, open_h: f64, velocity_px_per_ms: f64) -> bool {
    if velocity_px_per_ms >= 0.5 {
        return true;
    }
    if velocity_px_per_ms <= -0.5 {
        return false;
    }
    current_h * 2.0 < open_h
}

/// The automatic pane slide's duration (ADR-0035 amendment, 2026-12-29):
/// a quarter of a second. The instant jump it replaces read as a page
/// swap, two unrelated screens, where the strip is one surface holding
/// two neighbours; the slide shows the calculator and the result pane
/// moving past each other, so the user sees where the view went.
pub const AUTO_SLIDE_MS: f64 = 250.0;

/// The strip's scroll offset `elapsed_ms` into an automatic slide from
/// `from` to `to`: an ease-in-out over [`AUTO_SLIDE_MS`] (a gentle start,
/// a quick middle, a gentle landing), resting at the endpoints outside
/// the window. Pure so the pace is testable off-wasm.
pub fn auto_slide_offset(from: i32, to: i32, elapsed_ms: f64) -> i32 {
    let t = (elapsed_ms / AUTO_SLIDE_MS).clamp(0.0, 1.0);
    let eased = if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    };
    (f64::from(from) + f64::from(to - from) * eased).round() as i32
}

/// Which pane a point lies on while the strip is scrolled to
/// `scroll_left`: the panes sit side by side, each `width` wide, so a
/// point `x` into the strip's own viewport is on the pane that distance
/// along the strip (0 = the calculator, 1 = the result pane). A touch
/// during an automatic slide settles the strip on the pane it lands on
/// (ADR-0035 amendment). Pure.
pub fn pane_at(scroll_left: i32, width: i32, x: i32) -> usize {
    if width <= 0 {
        return 0;
    }
    (scroll_left.saturating_add(x).max(0) as usize) / width as usize
}

thread_local! {
    /// The running automatic slide's generation. A new slide, a touch on
    /// the strip, or a pane-switch button bumps it, and the frames of the
    /// superseded slide stop on their next tick without touching the strip
    /// again: the superseding move owns the strip and the snap points.
    static SLIDE: Cell<u64> = const { Cell::new(0) };
}

/// A running slide's animation frame. The closure re-arms itself while
/// the slide runs, so it holds its own handle in this cell and drops it
/// on its last tick, leaving nothing behind.
type SlideFrame = Rc<RefCell<Option<Closure<dyn Fn()>>>>;

/// Ends any running automatic slide and hands the strip its snap points
/// back: the `sliding` class lifts `scroll-snap-type` so the animation's
/// intermediate positions are not snapped back to a pane edge, and
/// whatever moves the strip next starts from a settled strip.
fn end_slide(panes: &HtmlElement) {
    SLIDE.with(|s| s.set(s.get().wrapping_add(1)));
    let _ = panes.class_list().remove_1("sliding");
}

/// The mobile pane strip (`#panes`): the scroll container the calculator
/// and the result pane sit side by side in.
fn strip() -> Option<HtmlElement> {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("panes"))
        .and_then(|p| p.dyn_into::<HtmlElement>().ok())
}

/// The scroll offset that puts the pane `id` at the strip's left edge.
fn pane_offset(panes: &HtmlElement, id: &str) -> Option<i32> {
    let pane = panes.owner_document()?.get_element_by_id(id)?;
    Some(
        pane.dyn_ref::<HtmlElement>()?
            .offset_left()
            .saturating_sub(panes.client_left()),
    )
}

/// The stored line widths (ADR-0035 amendment, ADR-0055 range): 2D and
/// 3D remember their values independently on every display; the 2D key
/// falls back to the legacy shared key and clamps into the 2D range
/// (0–4), the 3D key falls back to the same legacy key and clamps into
/// the 3D range of the layout in question (0–0.2 on the touch layout,
/// ADR-0035; 0–0.4 on the desktop, ADR-0055). The layout question
/// arrives as an argument so the clamp stays testable off-wasm. Each
/// kind's plot renders with its own value; the toolbar shows and edits
/// the kind in view.
fn stored_widths(store: &web_sys::Storage, mobile: bool) -> (Option<f64>, Option<f64>) {
    let read = |key: &str| {
        store
            .get_item(key)
            .ok()
            .flatten()
            .and_then(|v| v.parse::<f64>().ok())
    };
    let (w3d_max, _) = graph::three_d_width_range(mobile);
    let legacy = read("epher-line-width");
    let w2d = read("epher-line-width-2d")
        .or(legacy)
        .map(|w| w.clamp(0.0, 4.0));
    let w3d = read("epher-line-width-3d")
        .or(legacy)
        .map(|w| w.clamp(0.0, w3d_max));
    (w2d, w3d)
}

/// The boot Localizer for the web layer: a stored choice ranks above the
/// browser's reported languages, and anything undetectable or unsupported
/// lands on English (ADR-0008, issue #322). Negotiation lives in the i18n
/// crate, so the body is one call; the function exists as the web layer's
/// named contract so the precedence is testable without a browser.
pub fn boot_localizer(stored: Option<&str>, detected: &[String]) -> Localizer {
    Localizer::resolve(stored, detected)
}

// ===== the destructive-key guard (ADR-0094 amendment, issue #316) =====

/// The web's destructive gestures: the history clear (the trash beside
/// the list, the typed `clear history`) and the session reset (the
/// typed `reset`). ADR-0094 gave the TUI a two-step guard; the web's
/// gestures fired on one activation, and `reset` was worse: it
/// answered the success line without resetting anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DestructiveGesture {
    ClearHistory,
    Reset,
}

/// What one activation of a destructive gesture does, given the armed
/// action: arm on the first activation, perform when the same action
/// is activated again, and cancel without performing when the other
/// action is activated while one is armed (that activation is just
/// the interaction that disarms).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GuardOutcome {
    Arm,
    Perform,
    Disarm,
}

/// The guard's decision table (ADR-0094's shape, the web's wording).
pub fn guard_outcome(
    armed: Option<DestructiveGesture>,
    gesture: DestructiveGesture,
) -> GuardOutcome {
    match armed {
        None => GuardOutcome::Arm,
        Some(a) if a == gesture => GuardOutcome::Perform,
        Some(_) => GuardOutcome::Disarm,
    }
}

/// The destructive gesture a submitted line spells, if any: the typed
/// spellings of the guard's gestures. Any other line cancels a pending
/// arm through the submit path.
fn line_gesture(cmd: &epher_shell::Command) -> Option<DestructiveGesture> {
    if matches!(cmd, epher_shell::Command::ClearHistory) {
        Some(DestructiveGesture::ClearHistory)
    } else if matches!(cmd, epher_shell::Command::Reset) {
        Some(DestructiveGesture::Reset)
    } else {
        None
    }
}

/// Record the armed action and wake the render: the slot is the truth
/// the document-level disarmer reads from outside Yew's callbacks,
/// and the tick state exists only to make Yew re-render when the
/// listener changes the slot. The slot itself is the `Rc<RefCell>` a
/// `use_state` holds and never replaces: a render-local `Cell` would
/// be re-created on every render, so the arm would vanish before the
/// confirming activation arrived and nothing would ever perform (the
/// history delete looked dead on the web). The handle derefs to the
/// slot, so callers read it with `.borrow()` and never `.set()` it.
fn set_armed(
    armed: &yew::UseStateHandle<Rc<RefCell<Option<DestructiveGesture>>>>,
    tick: &yew::UseStateHandle<u32>,
    value: Option<DestructiveGesture>,
) {
    *armed.borrow_mut() = value;
    tick.set(tick.wrapping_add(1));
}

/// The languages the browser reports, best first (`navigator.languages`);
/// empty outside a browser or when it reports none. The thin detection
/// layer ADR-0008 assigns to this frontend.
fn detected_languages() -> Vec<String> {
    web_sys::window()
        .map(|w| {
            w.navigator()
                .languages()
                .iter()
                .filter_map(|v| v.as_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Whether the user asked for reduced motion (WCAG 2.3.3). The rotation
/// sliders' continuous spin is motion: under reduced motion they keep
/// their v0.4.19 static-offset meaning instead (ADR-0032).
fn prefers_reduced() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok())
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

/// The pose the 3D plot renders in (ADR-0031/0032): the orbit base plus
/// the spin phase and the static zoom offset. Under reduced motion no
/// phase accrues, so the rotation sliders keep their static-offset
/// meaning and the formula falls back to `with_offsets`.
fn effective_view(
    base: &epher_core::graph::View3D,
    h: f64,
    v: f64,
    z: f64,
    phase: (f64, f64),
) -> epher_core::graph::View3D {
    if prefers_reduced() {
        base.with_offsets(h, v, z)
    } else {
        base.with_spin_phase(phase.0, phase.1, z)
    }
}

// ===== zoom (ADR-0038) =====

/// The window a wheel notch or pinch produces: `factor` scales the span
/// around the anchor (a data x), keeping the anchor's pixel spot fixed.
/// The span stays within `[base × 1e-9, base × 1e9]` - deep enough that
/// float sampling, not the clamp, ends the journey.
pub fn anchored_window(cur: (f64, f64), anchor: f64, factor: f64, base_span: f64) -> (f64, f64) {
    let factor = factor.clamp(0.2, 5.0);
    let span = ((cur.1 - cur.0) * factor).clamp(base_span * 1e-9, base_span * 1e9);
    let lo = anchor - (anchor - cur.0) * (span / (cur.1 - cur.0));
    (lo, lo + span)
}

/// The zoom slider position (−1..1) representing the current window: the
/// span relative to the base window, log-scaled. −1 is 100× wider (every
/// object fits), +1 is 100× narrower (a single object fills the pane).
pub fn zoom_slider_value(window: Option<(f64, f64)>, base: (f64, f64)) -> f64 {
    let Some((lo, hi)) = window else {
        return 0.0;
    };
    let ratio = (hi - lo) / (base.1 - base.0).max(1e-12);
    (-ratio.log10() / 2.0).clamp(-1.0, 1.0)
}

/// The window a slider value picks: the base span scaled by 10^(−2z)
/// around the current center.
pub fn slider_window(z: f64, base: (f64, f64), center: f64) -> (f64, f64) {
    let span = (base.1 - base.0) * 10f64.powf(-2.0 * z.clamp(-1.0, 1.0));
    (center - span / 2.0, center + span / 2.0)
}

/// The base window the 2D zoom controls work against (ADR-0038): the
/// pane geometry's x range, which for curves is the domains' union and
/// never moves with a zoom. When the geometry is gone — every sample
/// of every curve dropped or non-finite, e.g. an animation sliding a
/// constant into a region the expression cannot evaluate — the domains
/// themselves take over: a `None` base would bail both `on_zoom2d` and
/// `on_set_zoom2d` before they touch the window and pin the slider at
/// 0, the zoom controls' dead state.
pub fn zoom_base(curves: &[SampledCurve]) -> Option<(f64, f64)> {
    if let Some(g) = graph::geometry(curves) {
        return Some((g.x_min, g.x_max));
    }
    curves
        .iter()
        .map(|c| c.domain)
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// Apple platforms (iOS, iPadOS, macOS) get the SF Symbols glyphs for
/// copy and share; everything else gets the squared Android/Windows
/// marks (ADR-0038). The share SHEET is always the OS's own -
/// `navigator.share` invokes it - the artwork just matches it.
fn is_apple_platform() -> bool {
    web_sys::window()
        .and_then(|w| w.navigator().user_agent().ok())
        .map(|ua| {
            let ua = ua.to_ascii_lowercase();
            ua.contains("mac") || ua.contains("iphone") || ua.contains("ipad")
        })
        .unwrap_or(false)
}

/// True inside the desktop app's Tauri shell, false in a browser. The shell
/// origin is `tauri://localhost` on macOS and `http://tauri.localhost` on
/// Windows; the injected IPC object covers builds that rewrite the origin.
fn is_desktop_shell() -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let shell_origin = win
        .location()
        .origin()
        .map(|origin| origin.starts_with("tauri:") || origin.contains("tauri.localhost"))
        .unwrap_or(false);
    shell_origin
        || js_sys::Reflect::has(
            win.as_ref(),
            &wasm_bindgen::JsValue::from_str("__TAURI_INTERNALS__"),
        )
        .unwrap_or(false)
}

/// True where a live region is silent and focus has to carry the news: the
/// macOS desktop shell, whose WKWebView receives no accessibility events
/// through wry (verified against wry 0.55.1, which has no macOS AX code at
/// all). Browsers announce live regions themselves - Safari and Chrome both
/// do - and the Windows shell is Chromium, so none of them take this path.
/// The divergence is recorded in the introducing change (ADR-0009
/// amendment, 2026-11-03).
fn live_region_is_silent() -> bool {
    is_desktop_shell() && is_apple_platform()
}

/// A 24×24 stroke icon in the menu-icon style.
fn platform_icon(class: &'static str, inner: &'static str) -> yew::Html {
    yew::Html::from_html_unchecked(
        format!(
            "<svg class=\"{class}\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\" focusable=\"false\">{inner}</svg>"
        )
        .into(),
    )
}

/// The standard copy icon for this device (ADR-0038): the points-of-
/// interests heading's copy button, and the graph pane's Copy SVG
/// button (ADR-0040, which turned the toolbar's text labels into
/// icons).
/// One autocomplete suggestion (ADR-0042): a builtin, a user-defined
/// function or constant, or a plain variable, with its localized hint
/// when one exists.
#[derive(Clone, PartialEq)]
struct Suggestion {
    name: String,
    kind: CatalogKind,
    hint: String,
}

/// The open state of the suggestion list: where the typed word starts in
/// the entry, the caret it grew to, the matches, and the highlighted one.
#[derive(Clone, PartialEq)]
struct AutocompleteState {
    word_start: usize,
    caret: usize,
    items: Vec<Suggestion>,
    selected: usize,
}

/// Convert a character index into a byte index for splicing Rust
/// strings (cursors and DOM selections count characters; slices index
/// bytes). The naive `&v[..i]` panicked whenever text before the caret
/// held a multi-byte letter like é (the ADR-0055 strings round).
fn char_byte(v: &str, chars: usize) -> usize {
    v.char_indices()
        .nth(chars.min(v.chars().count()))
        .map(|(b, _)| b)
        .unwrap_or(v.len())
}

/// The word being completed at `caret` in `value`: `Some((start, word))`
/// when the caret sits at the end of a name-shaped run. `caret` is a
/// character index; all slicing goes through [`char_byte`].
fn word_at(value: &str, caret: usize) -> Option<(usize, String)> {
    let caret = char_byte(value, caret);
    let head = &value[..caret];
    if !head
        .chars()
        .next_back()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
    {
        return None;
    }
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric() || *c == '_')
        .last()
        .map(|(i, _)| i)
        .unwrap_or(caret);
    Some((start, head[start..].to_string()))
}

/// Suggestions for the word ending at `caret`: prefix matches over the
/// session's own names (which shadow) plus the builtin catalog, capped at
/// eight and sorted. `None` when there is nothing to suggest.
fn suggestions_for(
    value: &str,
    caret: usize,
    session: &Session,
    localizer: &Localizer,
) -> Option<(usize, Vec<Suggestion>)> {
    let (start, word) = word_at(value, caret)?;
    let mut items: Vec<Suggestion> = Vec::new();
    let mut push = |name: &str, kind: CatalogKind| {
        if !name.starts_with(&word) || items.iter().any(|s| s.name == name) {
            return;
        }
        let hint_key = format!("key-hint-{name}");
        let hint = localizer.lookup(&hint_key);
        let hint = if hint == hint_key {
            String::new()
        } else {
            hint
        };
        items.push(Suggestion {
            name: name.to_string(),
            kind,
            hint,
        });
    };
    for name in session.def_sources().keys() {
        push(name, CatalogKind::Function);
    }
    for name in session.const_sources().keys() {
        push(name, CatalogKind::Constant);
    }
    for name in session.bindings().keys() {
        if name != "ans" {
            push(name, CatalogKind::Constant);
        }
    }
    for entry in epher_core::catalog() {
        push(entry.name, entry.kind);
    }
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items.truncate(8);
    if items.is_empty() {
        None
    } else {
        Some((start, items))
    }
}

/// Apply a suggestion: replace the typed prefix with the full name
/// (functions gain an open paren), and report the new value and caret.
fn apply_suggestion(value: &str, state: &AutocompleteState, item: &Suggestion) -> (String, usize) {
    let mut out = String::with_capacity(value.len() + item.name.len() + 1);
    out.push_str(&value[..char_byte(value, state.word_start)]);
    out.push_str(&item.name);
    let mut caret = state.word_start + item.name.len();
    if item.kind == CatalogKind::Function {
        out.push('(');
        caret += 1;
    }
    out.push_str(&value[char_byte(value, state.caret)..]);
    (out, caret)
}

/// Accept the suggestion at `selected`: splice it into the entry, put the
/// caret after it, and close the list.
fn accept_suggestion(
    state: &AutocompleteState,
    selected: usize,
    input: &UseStateHandle<String>,
    input_ref: &yew::NodeRef,
    autocomplete: &UseStateHandle<Option<AutocompleteState>>,
) {
    let Some(item) = state.items.get(selected) else {
        autocomplete.set(None);
        return;
    };
    let (new_value, caret) = apply_suggestion(input, state, item);
    input.set(new_value.clone());
    autocomplete.set(None);
    if let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() {
        ta.set_value(&new_value);
        ta.set_selection_start(Some(caret as u32)).ok();
        ta.set_selection_end(Some(caret as u32)).ok();
    }
}

/// ADR-0042 auto-ans: an operator typed into an empty entry means
/// "continue from the previous answer", so `ans` is inserted first
/// (the SpeedCrunch/NumWorks behavior). Digits, names, and `(` start
/// fresh expressions and never trigger it.
fn wants_auto_ans(token: &str) -> bool {
    matches!(
        token.chars().next(),
        Some('+' | '-' | '*' | '/' | '^' | '%' | '!')
    )
}

fn copy_icon() -> yew::Html {
    if is_apple_platform() {
        platform_icon(
            "icon-svg",
            "<rect x=\"9\" y=\"9\" width=\"11\" height=\"11\" rx=\"2.5\"/><path d=\"M5.5 14.5H5a2.5 2.5 0 0 1-2.5-2.5V5A2.5 2.5 0 0 1 5 2.5h7A2.5 2.5 0 0 1 14.5 5v.5\"/>",
        )
    } else {
        platform_icon(
            "icon-svg",
            "<rect x=\"8\" y=\"8\" width=\"13\" height=\"13\" rx=\"1\"/><path d=\"M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3\"/>",
        )
    }
}

/// The "copied" check (ADR-0057): the answer's copy button answers a
/// press with a check for a moment, then returns to the copy mark.
fn check_icon() -> yew::Html {
    platform_icon("icon-svg", "<path d=\"M4.5 12.5 10 18 19.5 6.5\"/>")
}

/// The Save PNG icon (ADR-0042): an arrow into a tray, the standard
/// download mark; the name stays available through the aria-label and
/// tooltip like the other icon buttons.
fn download_icon() -> yew::Html {
    platform_icon(
        "icon-svg",
        "<path d=\"M12 3v11\"/><path d=\"m7.5 9.5 4.5 4.5 4.5-4.5\"/><path d=\"M4.5 17.5V19a1.5 1.5 0 0 0 1.5 1.5h12a1.5 1.5 0 0 0 1.5-1.5v-1.5\"/>",
    )
}

/// The private separator between answers in the result state (ADR-0052,
/// ADR-0055 layout): the state joins a script's outputs with a unit
/// separator so the renderer can lay them out as separate items -
/// same line with `;` between them, never splitting one answer - while
/// messages and single outputs (which never contain the character)
/// render exactly as one item.
const ANSWER_SEP: char = '\u{1f}';

// The result pane's presentation contract (ADR-0078). The pane
// receives the transcript verbatim and re-renders it: setup echoes
// dim, the final labeled line carries the answer's weight, grids
// become grids, and wrap points fall between values. Copy paths —
// the transcript button and every per-line button — always send the
// original text; these views only decide what the pane *shows*.

/// Display-side significant digits for the short-numbers view
/// (ADR-0078 R7): what a value collapses to when the toggle is on.
const SHORT_DIGITS: usize = 6;

/// A long flat list shows this many elements before the "n more"
/// disclosure (ADR-0078 R3).
const LIST_ELSIDE: usize = 20;

/// One display span of a pane answer: text plus how to show it. `title`
/// carries a shortened number's full value for the hover; `nowrap`
/// keeps an ISO timestamp one token; `unit` dims a trailing measure.
#[derive(Debug, Clone)]
struct PaneSpanView {
    text: String,
    title: Option<String>,
    nowrap: bool,
    unit: bool,
}

impl PaneSpanView {
    fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            title: None,
            nowrap: false,
            unit: false,
        }
    }
}

/// One display line's shaped body: plain text with soft wrap points,
/// a matrix as a grid, or a long list for the elision path.
enum PaneBodyView {
    /// Segments joined with wrap points; each segment carries its own
    /// spans.
    Text { segments: Vec<Vec<PaneSpanView>> },
    /// The line's matrix: prefix text, right-aligned rows, suffix.
    Grid {
        prefix: Vec<PaneSpanView>,
        rows: Vec<Vec<Vec<PaneSpanView>>>,
        widths: Vec<usize>,
        suffix: String,
    },
    /// The line's long flat list, elements whole.
    LongList {
        prefix: Vec<PaneSpanView>,
        elements: Vec<Vec<PaneSpanView>>,
        suffix: String,
    },
}

/// One display line of the transcript, shaped for the pane.
struct PaneLineView {
    original: String,
    setup: bool,
    failure: bool,
    final_line: bool,
    verdict: Option<bool>,
    body: PaneBodyView,
}

/// The display spans of a text chunk (ADR-0078 R6/R7): ISO timestamps
/// stay one unbreakable token; numbers shorten at `Some(digits)` with
/// the full value on hover, and group when the Results settings ask;
/// `unit` dims as a trailing measure (`= 12 m`).
fn pane_spans(
    text: &str,
    short_digits: Option<usize>,
    group: bool,
    unit: Option<&str>,
) -> Vec<PaneSpanView> {
    let mut out: Vec<PaneSpanView> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let mut prose = String::new();
    let starts_timestamp = |c: &[char], i: usize| {
        // \d{4}-\d{2}-\d{2}T
        i + 10 < c.len()
            && c[i].is_ascii_digit()
            && c[i + 1].is_ascii_digit()
            && c[i + 2].is_ascii_digit()
            && c[i + 3].is_ascii_digit()
            && c[i + 4] == '-'
            && c[i + 5].is_ascii_digit()
            && c[i + 6].is_ascii_digit()
            && c[i + 7] == '-'
            && c[i + 8].is_ascii_digit()
            && c[i + 9].is_ascii_digit()
            && c[i + 10] == 'T'
    };
    let starts_number = |c: &[char], i: usize| {
        let d = |j: usize| c.get(j).map(|n| n.is_ascii_digit()).unwrap_or(false);
        d(i) || ((c[i] == '-' || c[i] == '+' || c[i] == '.') && d(i + 1))
    };
    let flush_prose = |prose: &mut String, out: &mut Vec<PaneSpanView>| {
        if !prose.is_empty() {
            out.push(PaneSpanView::plain(std::mem::take(prose)));
        }
    };
    while i < chars.len() {
        if starts_timestamp(&chars, i) {
            flush_prose(&mut prose, &mut out);
            // The instant and its optional seconds/fraction/zone.
            let mut j = i + 11;
            while j < chars.len()
                && (chars[j].is_ascii_digit() || matches!(chars[j], ':' | '.' | '+' | '-' | 'Z'))
            {
                j += 1;
            }
            let ts: String = chars[i..j].iter().collect();
            out.push(PaneSpanView {
                text: ts,
                title: None,
                nowrap: true,
                unit: false,
            });
            i = j;
        } else if starts_number(&chars, i) {
            flush_prose(&mut prose, &mut out);
            // [-+]?digits(.digits)?(e[+-]?digits)?
            let mut j = i;
            if matches!(chars[j], '-' | '+') {
                j += 1;
            }
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j < chars.len()
                && chars[j] == '.'
                && j + 1 < chars.len()
                && chars[j + 1].is_ascii_digit()
            {
                j += 1;
                while j < chars.len() && chars[j].is_ascii_digit() {
                    j += 1;
                }
            }
            if j < chars.len() && (chars[j] == 'e' || chars[j] == 'E') {
                let mut k = j + 1;
                if k < chars.len() && matches!(chars[k], '-' | '+') {
                    k += 1;
                }
                if k < chars.len() && chars[k].is_ascii_digit() {
                    j = k;
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        j += 1;
                    }
                }
            }
            let token: String = chars[i..j].iter().collect();
            if let Some(digits) = short_digits {
                if let Some(short) = epher_core::pane::shorten_number(&token, digits) {
                    out.push(PaneSpanView {
                        text: short,
                        title: Some(token),
                        nowrap: false,
                        unit: false,
                    });
                    i = j;
                    continue;
                }
            }
            let shown = if group {
                epher_core::pane::group_digits(&token)
            } else {
                token
            };
            out.push(PaneSpanView::plain(shown));
            i = j;
        } else {
            prose.push(chars[i]);
            i += 1;
        }
    }
    flush_prose(&mut prose, &mut out);
    // A trailing measure dims: the pane_spans caller stripped nothing;
    // split it off the final prose span here.
    if let Some(u) = unit {
        let suffix = format!(" {u}");
        if let Some(last) = out.last_mut() {
            if last.text.ends_with(&suffix) {
                let split_at = last.text.len() - suffix.len();
                let unit_span = PaneSpanView {
                    unit: true,
                    text: last.text.split_off(split_at),
                    ..PaneSpanView::plain("")
                };
                out.push(unit_span);
            }
        }
    }
    out
}

/// One display line's shaped body (ADR-0078 R3): a matrix becomes a
/// grid, a very long flat list becomes whole elements, and everything
/// else stays text with the wrap points the core contract offers.
fn pane_body(line: &str, short_digits: Option<usize>, group: bool) -> PaneBodyView {
    let unit = epher_core::pane::terminal_unit(line);
    let spans = |text: &str| pane_spans(text, short_digits, group, unit);
    if let Some((prefix, grid, suffix)) = epher_core::pane::matrix_grid(line) {
        let rows = grid
            .rows
            .iter()
            .map(|row| row.iter().map(|cell| spans(cell)).collect())
            .collect();
        PaneBodyView::Grid {
            prefix: spans(&prefix),
            rows,
            widths: grid.widths,
            suffix,
        }
    } else if let Some((prefix, elements, suffix)) = epher_core::pane::long_list(line, LIST_ELSIDE)
    {
        PaneBodyView::LongList {
            prefix: spans(&prefix),
            elements: elements.iter().map(|e| spans(e)).collect(),
            suffix,
        }
    } else {
        PaneBodyView::Text {
            segments: epher_core::pane::wrap_segments(line)
                .iter()
                .map(|seg| spans(seg))
                .collect(),
        }
    }
}

/// One pane answer line as HTML (ADR-0078): its tier class, verdict
/// glyph, shaped body, and per-line copy. Display only — the button
/// copies `original` verbatim.
#[allow(clippy::too_many_arguments)]
fn pane_answer_html(
    view: &PaneLineView,
    idx: usize,
    copied: Option<usize>,
    expanded: bool,
    localizer: &Localizer,
    copied_state: &UseStateHandle<Option<usize>>,
    expanded_state: &UseStateHandle<std::collections::HashSet<usize>>,
) -> Html {
    let mut classes = String::from("pane-answer");
    if view.setup {
        classes.push_str(" pane-answer-setup");
    }
    if view.failure {
        classes.push_str(" pane-answer-error");
    }
    if view.final_line {
        classes.push_str(" pane-answer-final");
    }
    let spans_html = |spans: &[PaneSpanView]| -> Html {
        html! {
            { for spans.iter().map(|s| {
                html! { <span
                    class={if s.nowrap {
                        "ts"
                    } else if s.unit {
                        "unit"
                    } else {
                        ""
                    }}
                    title={s.title.clone().unwrap_or_default()}
                >
                    { s.text.clone() }
                </span> }
            }) }
        }
    };
    let body_html: Html = match &view.body {
        PaneBodyView::Text { segments } => html! {
            <span class="answer-body">
                { for segments.iter().enumerate().map(|(si, seg)| html! {
                    <>
                        { if si > 0 { html! { <wbr/> } } else { html! {} } }
                        { spans_html(seg) }
                    </>
                }) }
            </span>
        },
        PaneBodyView::Grid {
            prefix,
            rows,
            widths,
            suffix,
        } => html! {
            <span class="answer-body">
                { spans_html(prefix) }
                <span class="matrix">
                    { for rows.iter().map(|row| html! {
                        <span class="matrix-row">
                            { for row.iter().enumerate().map(|(c, cell)| html! {
                                <span
                                    class="matrix-cell"
                                    style={format!(
                                        "width: {}ch",
                                        widths.get(c).copied().unwrap_or(0) + 2,
                                    )}
                                >
                                    { spans_html(cell) }
                                </span>
                            }) }
                        </span>
                    }) }
                </span>
                { suffix.clone() }
            </span>
        },
        PaneBodyView::LongList {
            prefix,
            elements,
            suffix,
        } => {
            let shown = if expanded {
                elements.len()
            } else {
                LIST_ELSIDE
            };
            let hidden = elements.len().saturating_sub(shown);
            html! {
                <span class="answer-body">
                    { spans_html(prefix) }
                    { "{" }
                    { for elements.iter().take(shown).enumerate().map(|(ei, el)| html! {
                        <>
                            { if ei > 0 {
                                html! { <><span class="list-comma">{ ", " }</span><wbr/></> }
                            } else {
                                html! {}
                            } }
                            { spans_html(el) }
                        </>
                    }) }
                    { if hidden > 0 {
                        let expanded_state = expanded_state.clone();
                        html! {
                            <button
                                type="button"
                                class="more-btn"
                                onclick={Callback::from(move |_| {
                                    let mut s = (*expanded_state).clone();
                                    s.insert(idx);
                                    expanded_state.set(s);
                                })}
                            >
                                { localizer.lookup_args("more-values", &[("n", &hidden.to_string())]) }
                            </button>
                        }
                    } else {
                        html! {}
                    } }
                    { "}" }
                    { suffix.clone() }
                </span>
            }
        }
    };
    html! {
        <div class={classes} tabindex="-1">
            { if let Some(ok) = view.verdict {
                html! {
                    <span
                        class={if ok { "v-glyph v-true" } else { "v-glyph v-false" }}
                        aria-hidden="true"
                    >
                        { if ok { "\u{2713}" } else { "\u{2717}" } }
                    </span>
                }
            } else {
                html! {}
            } }
            { body_html }
            <button
                type="button"
                class="icon-btn copy-line"
                title={ if copied == Some(idx) {
                    localizer.lookup("answer-copied")
                } else {
                    localizer.lookup("copy-line")
                } }
                aria-label={ if copied == Some(idx) {
                    localizer.lookup("answer-copied")
                } else {
                    localizer.lookup("copy-line")
                } }
                onclick={
                    let copied_state = copied_state.clone();
                    let original = view.original.clone();
                    Callback::from(move |_| {
                        copied_state.set(Some(idx));
                        if let Some(window) = web_sys::window() {
                            let copied_state = copied_state.clone();
                            let reset = Closure::once(move || copied_state.set(None));
                            let _ = window
                                .set_timeout_with_callback_and_timeout_and_arguments_0(
                                    reset.as_ref().unchecked_ref(),
                                    1600,
                                );
                            reset.forget();
                        }
                        let text = original.clone();
                        spawn_local(async move {
                            let _ = write_clipboard(&text, "").await;
                        });
                    })
                }
            >
                { if copied == Some(idx) { check_icon() } else { copy_icon() } }
            </button>
        </div>
    }
}

/// The whole transcript, shaped (ADR-0078): one view per display
/// line, tiered by the core contract's classification, with the last
/// labeled line marked as the answer.
fn pane_line_views(result: &str, sep: char, short_digits: bool, group: bool) -> Vec<PaneLineView> {
    let lines = epher_core::pane::display_lines(result, Some(sep));
    let final_idx = epher_core::pane::final_labeled_index(&lines);
    let short = short_digits.then_some(SHORT_DIGITS);
    lines
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let kind = epher_core::pane::line_kind(&line);
            PaneLineView {
                // Prose shows without the engine's `= ` voice (ADR-0078
                // amendment); `original` keeps the line verbatim for copy.
                body: pane_body(epher_core::pane::display_text(&line), short, group),
                verdict: epher_core::pane::verdict(&line),
                final_line: final_idx == Some(i),
                setup: kind == epher_core::pane::LineKind::Setup,
                failure: kind == epher_core::pane::LineKind::Error,
                original: line,
            }
        })
        .collect()
}

/// Hand the answer to the reader in the one way the macOS desktop shell
/// delivers: focus. Its WKWebView receives no live-region announcements
/// through wry, while focus changes are spoken reliably (verified over
/// VoiceOver), so the answer takes focus for one beat and then gives it
/// back, leaving the entry ready for the next expression. The give-back is
/// skipped when the reader has already moved somewhere else.
///
/// Runs one tick late: Yew fires the result effect before the pane it
/// describes is committed to the DOM.
fn announce_answer_in_shell() {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let empty = |el: &web_sys::Element| {
        el.text_content()
            .map(|text| text.trim().is_empty())
            .unwrap_or(true)
    };
    // A short answer lives in the calc pane's status region; a long one
    // moves to the result pane's emphasized line. Inside the status region
    // the text itself is the focus target: VoiceOver reads a focused
    // region's label ("Answer") but not its contents, while a focused text
    // run is spoken in full.
    let target = doc
        .query_selector("#epher-result .ans-inline, #epher-result .ans-block")
        .ok()
        .flatten()
        .or_else(|| doc.query_selector("#epher-result").ok().flatten())
        .filter(|el| !empty(el))
        .or_else(|| {
            doc.query_selector("#graph-pane .pane-answer-final")
                .ok()
                .flatten()
        })
        .or_else(|| {
            doc.query_selector("#graph-pane .pane-answer:not(.pane-answer-setup)")
                .ok()
                .flatten()
        });
    let Some(answer) = target else {
        return;
    };
    // The macOS desktop shell speaks through the OS screen-reader
    // channel (issue #345): focus changes inside the webview never
    // surface as AX events through wry, so the focus fallback below
    // cannot announce there. Only shells that expose the announce
    // command take this path; anything older keeps the focus fallback.
    // The shell's live region is switched off for the same reason, so
    // this is the one voice, not a second one.
    if Bridge::detect() == Bridge::Tauri {
        let text = answer
            .text_content()
            .map(|t| t.trim().to_string())
            .unwrap_or_default();
        if !text.is_empty() {
            Bridge::announce_shell(&text);
            return;
        }
    }
    // A span is only focusable with an explicit tab index; -1 keeps it out
    // of the Tab order.
    let _ = answer.set_attribute("tabindex", "-1");
    if let Some(html_el) = answer.dyn_ref::<web_sys::HtmlElement>() {
        // Benign if it fails: the pane may not be in the render tree
        // yet, and focus is a nicety here, not a guard.
        let _ = html_el.focus();
    }

    gloo_timers::callback::Timeout::new(2_000, move || {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(active) = doc.active_element() else {
            return;
        };
        let inside_answer = doc
            .query_selector("#epher-result")
            .ok()
            .flatten()
            .map(|region| region.contains(Some(&active)))
            .unwrap_or(false)
            || active.class_name().contains("pane-answer");
        if !inside_answer {
            return;
        }
        if let Some(entry) = doc.query_selector("textarea").ok().flatten() {
            if let Some(html_el) = entry.dyn_ref::<web_sys::HtmlElement>() {
                let _ = html_el.focus();
            }
        }
    })
    .forget();
}

/// True when the answer line keeps a result (ADR-0056): exactly one
/// answer, no line breaks, and short enough to read without scrolling.
/// Anything longer - a pasted script's transcript, a table, a long
/// number - renders in the result pane instead, one answer per line.
pub fn answer_fits(text: &str) -> bool {
    answer_fits_at(text, mobile_layout())
}

/// The routing rule with the layout question abstracted, so tests can
/// run without a window: `narrow` is the mobile-layout answer.
pub fn answer_fits_at(text: &str, narrow: bool) -> bool {
    if text.is_empty() || text.contains(ANSWER_SEP) || text.contains('\n') {
        return false;
    }
    // Conservative caps keep the answer on one calm line: about 44
    // monospace characters fit a desktop answer line without
    // scrolling, about 24 fit a phone's. A borderline answer moving to
    // the result pane is a smaller fault than one the answer line
    // clips (ADR-0035's everything-visible contract).
    let cap = if narrow { 24 } else { 44 };
    text.chars().count() <= cap
}

/// The export palette for the app's theme name (ADR-0057): an exported
/// plot wears the same colors the pane wears.
fn export_palette(theme: &str) -> graph::SvgPalette {
    match theme {
        "light" => graph::SvgPalette::Light,
        "night" => graph::SvgPalette::Night,
        _ => graph::SvgPalette::Dark,
    }
}

/// The theme choices the web app offers (ADR-0017 amendment, issue
/// #317): three token sets plus System, which follows
/// prefers-color-scheme. The shell's catalogue names only the three
/// explicit sets, so System is the web layer's own word.
pub const THEME_CHOICES: [&str; 4] = ["system", "light", "dark", "night"];

/// Whether `name` is one of the choices the theme menu offers.
pub fn is_theme_choice(name: &str) -> bool {
    THEME_CHOICES.contains(&name)
}

/// The stylesheet token set that renders for a menu choice: System
/// resolves to light or dark by the media query answer, and anything
/// unknown falls to dark, the app default (ADR-0017). The export takes
/// this too, so a System choice exports the palette it displays.
pub fn effective_theme(choice: &str, prefers_light: bool) -> &'static str {
    match choice {
        "light" => "light",
        "night" => "night",
        "system" if prefers_light => "light",
        _ => "dark",
    }
}

/// Whether the OS reports a light appearance (`prefers-color-scheme`);
/// false without a media-query answer, which keeps dark, the app
/// default.
fn system_prefers_light() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-color-scheme: light)").ok())
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

/// Write the token set the document renders with (ADR-0017): one
/// attribute swap, every custom property follows.
fn set_document_theme(resolved: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.document_element() {
            let _ = el.set_attribute("data-theme", resolved);
        }
    }
}

/// The solar scene with the legend's unchecked planets removed - the
/// core's one filter (ADR-0104), which keeps the pinned Sun whatever
/// the list says; exports go through it too so a hidden planet stays
/// hidden.
fn filter_solar_scene(
    scene: &epher_core::astro::SolarScene,
    hidden: &[i64],
) -> epher_core::astro::SolarScene {
    scene.shown(hidden)
}

/// Serialize a value to a JSON string for localStorage (ADR-0057).
/// serde_json, not serde_wasm_bindgen + JSON.stringify: the latter's
/// value carries a deserialization prototype that stringifies to an
/// empty object.
fn json_string<T: serde::Serialize>(v: &T) -> Option<String> {
    serde_json::to_string(v).ok()
}

/// The clipboard text for an answer (ADR-0057): the displayed answers
/// without the "= " voice, one per line, so a paste gives the values.
fn answer_clip(result: &str) -> String {
    clip_parts(result)
        .into_iter()
        .map(|(text, _table)| text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// One clipboard answer: its plain text and whether it is a table.
/// A table keeps its exact space-aligned form; every other answer drops
/// the "= " voice like it always has.
fn clip_parts(result: &str) -> Vec<(String, bool)> {
    result
        .split(ANSWER_SEP)
        .map(|p| {
            if table_cells(p).is_some() {
                // A table keeps its exact form, leading padding
                // included; the padding IS the alignment.
                (p.to_string(), true)
            } else {
                let t = p.trim();
                (t.strip_prefix("= ").unwrap_or(t).to_string(), false)
            }
        })
        .filter(|(p, _)| !p.is_empty())
        .collect()
}

/// Parse an answer block as a table (ADR-0014's `table` command): at
/// least two rows, every row at least two single-token cells, every
/// cell separated from its neighbor by a run of two or more spaces,
/// exactly the form `format_table` emits. Anything else (a transcript
/// like "= 5\n= 6", whose voice is single-spaced) is not a table.
fn table_cells(block: &str) -> Option<Vec<Vec<String>>> {
    let lines = block.lines().filter(|l| !l.trim().is_empty());
    let mut rows: Vec<Vec<String>> = Vec::new();
    for line in lines {
        // Right-aligned cells are padded with leading spaces, and a
        // column gap is a run of two or more spaces, so splitting on
        // two-space runs and dropping the empties leaves exactly the
        // cells. A cell itself never holds whitespace (numbers, 1/3,
        // the em dash); a piece that still does is not a table row.
        let cells: Vec<String> = line
            .split("  ")
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect();
        if cells.iter().any(|c| c.contains(' ')) {
            return None;
        }
        if cells.len() < 2 {
            return None;
        }
        if let Some(first) = rows.first() {
            if first.len() != cells.len() {
                return None;
            }
        }
        rows.push(cells);
    }
    if rows.len() < 2 {
        None
    } else {
        Some(rows)
    }
}

/// Write both clipboard flavors (ADR-0057 amendment): text/plain plus
/// text/html in one ClipboardItem when the browser supports the write,
/// plain text alone when it refuses or lacks the API. Plain text keeps
/// every paste target working; the HTML flavor is what makes a table
/// land in columns in documents and spreadsheets.
async fn write_clipboard(plain: &str, html: &str) -> bool {
    let Some(clipboard) = web_sys::window().map(|w| w.navigator().clipboard()) else {
        return false;
    };
    let both = (|| {
        let bag = |ty: &str| {
            let options = web_sys::BlobPropertyBag::new();
            options.set_type(ty);
            options
        };
        let parts = |text: &str| ::js_sys::Array::of1(&JsValue::from_str(text));
        let plain_blob =
            web_sys::Blob::new_with_str_sequence_and_options(&parts(plain), &bag("text/plain"))?;
        let html_blob =
            web_sys::Blob::new_with_str_sequence_and_options(&parts(html), &bag("text/html"))?;
        // ClipboardItem's record values are promises of blobs.
        let record = ::js_sys::Object::new();
        ::js_sys::Reflect::set(
            &record,
            &JsValue::from_str("text/plain"),
            &::js_sys::Promise::resolve::<::js_sys::Object>(&plain_blob.into()).into(),
        )?;
        ::js_sys::Reflect::set(
            &record,
            &JsValue::from_str("text/html"),
            &::js_sys::Promise::resolve::<::js_sys::Object>(&html_blob.into()).into(),
        )?;
        let item = web_sys::ClipboardItem::new_with_record_from_str_to_blob_promise(&record)?;
        Ok::<_, JsValue>(clipboard.write(&::js_sys::Array::of1(&item.into())))
    })();
    if let Ok(promise) = both {
        if JsFuture::from(promise).await.is_ok() {
            return true;
        }
    }
    // No ClipboardItem, or the browser refused a flavor: the aligned
    // plain text still pastes aligned in every monospace surface.
    JsFuture::from(clipboard.write_text(plain)).await.is_ok()
}

/// The clipboard's HTML flavor for an answer (ADR-0057 amendment): a
/// table pastes as a real table (cells land in Sheets/Docs columns);
/// any other block pastes as preformatted text. Plain-text targets
/// keep taking `answer_clip`'s space-aligned form, which aligns in
/// every monospace surface, terminals, editors, code blocks.
fn answer_clip_html(result: &str) -> String {
    let mut body = String::new();
    for (text, table) in clip_parts(result) {
        if table {
            // Inline attributes only: webmail strips <style> blocks.
            body.push_str("<table>\n");
            for row in table_cells(&text).unwrap_or_default() {
                body.push_str("<tr>");
                for cell in row {
                    body.push_str(&format!(
                        "<td align=\"right\" style=\"text-align:right;padding:0 8px\">{}</td>",
                        html_escape(&cell)
                    ));
                }
                body.push_str("</tr>\n");
            }
            body.push_str("</table>");
        } else if text.contains('\n') {
            body.push_str(&format!(
                "<pre style=\"margin:0\">{}</pre>",
                html_escape(&text)
            ));
        } else {
            body.push_str(&format!("<div>{}</div>", html_escape(&text)));
        }
    }
    format!("<div style=\"font-family:ui-monospace,Menlo,Consolas,monospace\">{body}</div>")
}

/// Escape a clipboard cell for the HTML flavor.
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Render the result text as answer items (ADR-0055): short answers flow
/// on one line separated by semicolons; an answer that carries its own
/// line breaks (a table, a matrix) or cannot fit on the line is never
/// split - it moves to its own line whole.
fn answer_items(text: &str) -> Vec<Html> {
    let parts: Vec<&str> = text.split(ANSWER_SEP).collect();
    let mut out: Vec<Html> = Vec::new();
    // A separator joins two answers that share a line: it appears before
    // an inline answer whose predecessor was also inline. A multiline
    // answer (a table, a matrix) is its own block on its own line - the
    // layout wraps there, so nothing joins across the break.
    let mut prev_inline = false;
    for part in parts {
        if part.is_empty() {
            continue;
        }
        let multiline = part.contains('\n');
        if prev_inline && !multiline {
            out.push(html! { <span class="ans-sep" aria-hidden="true">{ ";" }</span> });
        }
        if multiline {
            out.push(html! { <span class="ans-block">{ (*part).to_string() }</span> });
        } else {
            out.push(html! { <span class="ans-inline">{ (*part).to_string() }</span> });
        }
        prev_inline = !multiline;
    }
    out
}

/// The clear icon (ADR-0040): the graph pane's Clear button reads as a
/// trash can, not a labelled button - the name stays available to
/// assistive tech through the button's aria-label and as a tooltip.
fn trash_icon() -> yew::Html {
    platform_icon(
        "icon-svg",
        "<path d=\"M3.5 6h17\"/><path d=\"M18.5 6v13a2 2 0 0 1-2 2h-9a2 2 0 0 1-2-2V6\"/><path d=\"M8.5 6V4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v2\"/><path d=\"M10 10.5v6.5\"/><path d=\"M14 10.5v6.5\"/>",
    )
}

/// The tuning-strip icons (ADR-0041): each labels its slider in the
/// strip above the plot, with the tooltip carrying the words.
/// Line thickness: three strokes of increasing weight.
fn line_width_icon() -> yew::Html {
    platform_icon(
        "icon-svg",
        "<path stroke-width=\"1.2\" d=\"M3 6.5h18\"/><path stroke-width=\"2\" d=\"M3 12h18\"/><path stroke-width=\"3.2\" d=\"M3 17.5h18\"/>",
    )
}

/// Horizontal rotation: an arc with an arrowhead sweeping around the
/// vertical axis.
fn rot_h_icon() -> yew::Html {
    platform_icon(
        "icon-svg",
        "<polyline points=\"23 4 23 10 17 10\"/><path d=\"M20.49 15a9 9 0 1 1-2.12-9.36L23 10\"/>",
    )
}

/// Vertical rotation: the same arc turned a quarter-turn, sweeping
/// around the horizontal axis.
fn rot_v_icon() -> yew::Html {
    platform_icon(
        "icon-svg",
        "<g transform=\"rotate(90 12 12)\"><polyline points=\"23 4 23 10 17 10\"/><path d=\"M20.49 15a9 9 0 1 1-2.12-9.36L23 10\"/></g>",
    )
}

/// Zoom: a magnifier with a plus.
fn zoom_icon() -> yew::Html {
    platform_icon(
        "icon-svg",
        "<circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m21 21-4.3-4.3\"/><path d=\"M8 11h6\"/><path d=\"M11 8v6\"/>",
    )
}

/// The standard share icon for this device (ADR-0038): the arrow-out-of-
/// tray on Apple devices, the connected dots elsewhere.
fn share_icon() -> yew::Html {
    if is_apple_platform() {
        platform_icon(
            "icon-svg",
            "<path d=\"M12 15V3\"/><path d=\"m8 6.5 4-4 4 4\"/><path d=\"M5 11v8a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-8\"/>",
        )
    } else {
        platform_icon(
            "icon-svg",
            "<circle cx=\"18\" cy=\"5\" r=\"3\"/><circle cx=\"6\" cy=\"12\" r=\"3\"/><circle cx=\"18\" cy=\"19\" r=\"3\"/><path d=\"m8.6 13.5 6.8 4M15.4 6.5l-6.8 4\"/>",
        )
    }
}

/// Graph → Save PNG (ADR-0042): rasterize the exported SVG and save it
/// through the same channels a script save uses - the desktop dialog
/// over IPC, the browser's picker, else a plain download. Cancel stays
/// silent, like any native app.
fn save_png_with_dialog(
    bridge: Bridge,
    svg: String,
    default_name: &str,
    result: &UseStateHandle<String>,
    localizer: &UseStateHandle<Localizer>,
) {
    let default_name = default_name.to_string();
    let result = result.clone();
    let localizer = localizer.clone();
    spawn_local(async move {
        let bytes = match rasterize_svg(&svg).await {
            Ok(bytes) => bytes,
            Err(_) => {
                result.set(localizer.lookup("graph-png-failed"));
                return;
            }
        };
        if bridge == Bridge::Tauri {
            match bridge.save_png_dialog(&bytes, &default_name).await {
                Ok(Some(_)) => result.set(localizer.lookup("graph-png-saved")),
                Ok(None) => {}
                Err(_) => result.set(localizer.lookup("graph-png-failed")),
            }
        } else {
            match browser_save_png_dialog(&default_name, &bytes).await {
                Ok(Some(_)) => result.set(localizer.lookup("graph-png-saved")),
                Ok(None) => {}
                Err(_) => {
                    download_png_file(&default_name, &bytes);
                    result.set(localizer.lookup("graph-png-saved"));
                }
            }
        }
    });
}

/// Rasterize an SVG document to PNG bytes at twice its intrinsic size, so
/// curves stay crisp next to text. A transparent background exports as
/// transparency; a document that paints its own keeps it.
async fn rasterize_svg(svg: &str) -> Result<Vec<u8>, String> {
    let failed = || "png rasterization failed".to_string();
    let window = web_sys::window().ok_or_else(failed)?;
    let doc = window.document().ok_or_else(failed)?;
    let svg_bag = web_sys::BlobPropertyBag::new();
    svg_bag.set_type("image/svg+xml");
    let svg_blob = web_sys::Blob::new_with_str_sequence_and_options(
        &js_sys::Array::of1(&JsValue::from_str(svg)),
        &svg_bag,
    )
    .map_err(|_| failed())?;
    let url = web_sys::Url::create_object_url_with_blob(&svg_blob).map_err(|_| failed())?;
    let img = web_sys::HtmlImageElement::new().map_err(|_| failed())?;
    // the image's load event resolves the promise; an error rejects it
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let onload = Closure::once(move |_: JsValue| {
            let _ = resolve.call0(&JsValue::NULL);
        });
        let onerror = Closure::once(move |_: JsValue| {
            let _ = reject.call0(&JsValue::NULL);
        });
        img.set_onload(Some(onload.as_ref().unchecked_ref()));
        img.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        onload.forget();
        onerror.forget();
    });
    img.set_src(&url);
    if JsFuture::from(promise).await.is_err() {
        let _ = web_sys::Url::revoke_object_url(&url);
        return Err(failed());
    }
    let w = img.natural_width().max(1);
    let h = img.natural_height().max(1);
    let canvas = doc
        .create_element("canvas")
        .map_err(|_| failed())?
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .map_err(|_| failed())?;
    canvas.set_width(w * 2);
    canvas.set_height(h * 2);
    let ctx = canvas
        .get_context("2d")
        .map_err(|_| failed())?
        .ok_or_else(failed)?
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .map_err(|_| failed())?;
    ctx.draw_image_with_html_image_element_and_dw_and_dh(
        &img,
        0.0,
        0.0,
        (w * 2) as f64,
        (h * 2) as f64,
    )
    .map_err(|_| failed())?;
    let _ = web_sys::Url::revoke_object_url(&url);
    // to_blob is callback-based; wrap it in a promise
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let cb = Closure::once(move |blob: Option<web_sys::Blob>| match blob {
            Some(b) => {
                let _ = resolve.call1(&JsValue::NULL, &b);
            }
            None => {
                let _ = reject.call0(&JsValue::NULL);
            }
        });
        let _ = canvas.to_blob(cb.as_ref().unchecked_ref());
        cb.forget();
    });
    let blob: web_sys::Blob = JsFuture::from(promise)
        .await
        .map_err(|_| failed())?
        .dyn_into()
        .map_err(|_| failed())?;
    let buffer = JsFuture::from(blob.array_buffer())
        .await
        .map_err(|_| failed())?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}

/// The browser's own save picker for a PNG (File System Access API,
/// Chromium); mirrors [`browser_save_dialog`] for binary content.
/// `Ok(None)` = cancelled; `Err` = no picker (fall back to a download).
async fn browser_save_png_dialog(
    default_name: &str,
    bytes: &[u8],
) -> Result<Option<String>, String> {
    let window = web_sys::window().ok_or_else(|| "no window".to_string())?;
    let unavailable = || "save picker unavailable".to_string();
    let picker = js_sys::Reflect::get(&window, &JsValue::from_str("showSaveFilePicker"))
        .map_err(|_| unavailable())?;
    if !picker.is_function() {
        return Err(unavailable());
    }
    let picker_fn = picker
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?;

    let accept = js_sys::Object::new();
    let extensions = js_sys::Array::new();
    extensions.push(&JsValue::from_str(".png"));
    js_sys::Reflect::set(&accept, &JsValue::from_str("image/png"), &extensions)
        .map_err(|_| unavailable())?;
    let type_entry = js_sys::Object::new();
    js_sys::Reflect::set(
        &type_entry,
        &JsValue::from_str("description"),
        &JsValue::from_str("PNG"),
    )
    .map_err(|_| unavailable())?;
    js_sys::Reflect::set(&type_entry, &JsValue::from_str("accept"), &accept)
        .map_err(|_| unavailable())?;
    let types = js_sys::Array::new();
    types.push(&type_entry);
    let options = js_sys::Object::new();
    js_sys::Reflect::set(
        &options,
        &JsValue::from_str("suggestedName"),
        &JsValue::from_str(default_name),
    )
    .map_err(|_| unavailable())?;
    js_sys::Reflect::set(&options, &JsValue::from_str("types"), &types)
        .map_err(|_| unavailable())?;

    let window_js: JsValue = window.into();
    let promise = picker_fn
        .call1(&window_js, &options)
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    let handle = match JsFuture::from(promise).await {
        Ok(handle) => handle,
        Err(e) => {
            let cancelled = e
                .dyn_ref::<web_sys::DomException>()
                .map(|de| de.name() == "AbortError")
                .unwrap_or(false);
            return if cancelled {
                Ok(None)
            } else {
                Err(unavailable())
            };
        }
    };
    let name = js_sys::Reflect::get(&handle, &JsValue::from_str("name"))
        .map(|v| v.as_string().unwrap_or_default())
        .unwrap_or_default();
    let writable = js_sys::Reflect::get(&handle, &JsValue::from_str("createWritable"))
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?
        .call0(&handle)
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    let writable = JsFuture::from(writable).await.map_err(|_| unavailable())?;
    let write = js_sys::Reflect::get(&writable, &JsValue::from_str("write"))
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?;
    let payload = js_sys::Uint8Array::from(bytes);
    let write_promise = write
        .call1(&writable, &payload)
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    JsFuture::from(write_promise)
        .await
        .map_err(|_| unavailable())?;
    let close = js_sys::Reflect::get(&writable, &JsValue::from_str("close"))
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?;
    let close_promise = close
        .call0(&writable)
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    JsFuture::from(close_promise)
        .await
        .map_err(|_| unavailable())?;
    Ok(Some(name))
}

/// The plain-download fallback: a PNG blob handed to the browser's
/// downloader through an anchor click.
fn download_png_file(name: &str, bytes: &[u8]) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(blob) = web_sys::Blob::new_with_buffer_source_sequence(&js_sys::Array::of1(
        &js_sys::Uint8Array::from(bytes).into(),
    )) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(anchor) = doc.create_element("a") {
        let _ = anchor.set_attribute("href", &url);
        let _ = anchor.set_attribute("download", name);
        if let Some(body) = doc.body() {
            let _ = body.append_child(&anchor);
            if let Ok(a) = anchor.clone().dyn_into::<web_sys::HtmlAnchorElement>() {
                a.click();
            }
            let _ = body.remove_child(&anchor);
        }
    }
    // the browser has until the revoke timer below to start the download
    spawn_local(async move {
        gloo_timers::future::TimeoutFuture::new(10_000).await;
        let _ = web_sys::Url::revoke_object_url(&url);
    });
}

/// The share link for an expression (ADR-0038): this app's URL with the
/// expression in the `expr` parameter - the same contents a history
/// pick loads into the entry. Outside the web (the desktop shell's
/// `tauri://` origin) the link points at the PWA's home instead, so the
/// recipient's browser opens the app.
fn share_link(expr: &str) -> String {
    const PWA_URL: &str = "https://epher.org/pwa/";
    let base = web_sys::window().and_then(|w| {
        let origin = w.location().origin().ok()?;
        if origin.starts_with("http") {
            let path = w.location().pathname().ok()?;
            Some(format!("{origin}{path}"))
        } else {
            None
        }
    });
    let base = base.unwrap_or_else(|| PWA_URL.to_string());
    format!("{base}?expr={}", js_sys::encode_uri_component(expr))
}

// ===== guide search (ADR-0038) =====

/// One guide-search match: where to jump (the DOM order index among the
/// searched nodes) and the text around the match.
struct GuideHit {
    chapter: String,
    snippet: String,
    index: usize,
}

/// One locale's guide markdown (ADR-0053): fetched from the app's
/// static files the first time the guide opens, cached for the session;
/// the binary carries none of it.
enum GuideEntry {
    Loading,
    Ready(Rc<str>),
    Failed,
}

/// GET a same-origin text asset (the guide markdown, ADR-0053): the
/// response body on 200, None otherwise. The service worker
/// runtime-caches these files, so offline-after-first-view works.
async fn fetch_text(url: &str) -> Option<String> {
    let window = web_sys::window()?;
    let response = JsFuture::from(window.fetch_with_str(url))
        .await
        .ok()?
        .dyn_into::<web_sys::Response>()
        .ok()?;
    if !response.ok() {
        return None;
    }
    JsFuture::from(response.text().ok()?)
        .await
        .ok()?
        .as_string()
}

/// The guide overlay's body (ADR-0053): the fetched markdown rendered
/// as HTML, or the load state while it arrives / when it cannot be.
fn guide_body(localizer: &Localizer, cache: &HashMap<String, GuideEntry>) -> Html {
    match cache.get(localizer.locale()) {
        Some(GuideEntry::Ready(md)) => Html::from_html_unchecked(
            epher_guide::render_html(md, &localizer.lookup("guide-contents")).into(),
        ),
        Some(GuideEntry::Failed) => html! {
            <p class="guide-load-failed">
                { localizer.lookup("guide-unavailable") } { " " }
                <a href="https://epher.org/guide/" target="_blank" rel="noreferrer">
                    { "epher.org/guide" }
                </a>
            </p>
        },
        _ => html! {
            <p class="guide-loading" role="status">
                { localizer.lookup("guide-loading") }
            </p>
        },
    }
}

const GUIDE_SEARCH_NODES: &str = ".guide-body h2, .guide-body h3, .guide-body p, .guide-body li";

/// Search the rendered guide text (ADR-0038): a case-insensitive
/// substring scan over every heading, paragraph, and list entry, each hit
/// carrying its chapter's title and a snippet around the match.
fn guide_search(query: &str) -> Vec<GuideHit> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return Vec::new();
    };
    let Ok(nodes) = doc.query_selector_all(GUIDE_SEARCH_NODES) else {
        return Vec::new();
    };
    let mut hits = Vec::new();
    for i in 0..nodes.length() {
        let Some(el) = nodes
            .item(i)
            .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
        else {
            continue;
        };
        let text = el.text_content().unwrap_or_default();
        let lower = text.to_lowercase();
        if let Some(pos) = lower.find(&q) {
            // The chapter is the nearest preceding h2 in document order.
            let mut chapter = String::new();
            let mut j = i;
            while j > 0 {
                j -= 1;
                if let Some(prev) = nodes
                    .item(j)
                    .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
                {
                    if prev.tag_name() == "H2" {
                        chapter = prev.text_content().unwrap_or_default();
                        break;
                    }
                }
            }
            let start = pos.saturating_sub(24);
            let end = (start + 96).min(text.len());
            let mut snippet = text[start..end].trim().to_string();
            if start > 0 {
                snippet = format!("\u{2026}{snippet}");
            }
            if end < text.len() {
                snippet.push('\u{2026}');
            }
            hits.push(GuideHit {
                chapter,
                snippet,
                index: i as usize,
            });
            if hits.len() >= 20 {
                break;
            }
        }
    }
    hits
}

/// Jump to a search hit: scroll it into view inside the guide body and
/// flash it, so the match is findable again after the jump.
fn guide_jump_to(index: usize) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(nodes) = doc.query_selector_all(GUIDE_SEARCH_NODES) else {
        return;
    };
    if let Some(el) = nodes
        .item(index as u32)
        .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
    {
        el.scroll_into_view();
        let Ok(el) = el.dyn_into::<web_sys::HtmlElement>() else {
            return;
        };
        let _ = el.class_list().add_1("guide-hit");
        let el = el.clone();
        gloo_timers::callback::Timeout::new(1_600, move || {
            let _ = el.class_list().remove_1("guide-hit");
        })
        .forget();
    }
}

/// One top-level menu icon (ADR-0032): the menu bar is a vertical rail of
/// icon buttons, so the names live in each button's aria-label (and its
/// native tooltip) while the SVG is aria-hidden.
fn menu_icon(inner: &'static str) -> yew::Html {
    yew::Html::from_html_unchecked(
        format!(
            "<svg class=\"menu-icon\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\" focusable=\"false\">{inner}</svg>"
        )
        .into(),
    )
}

// The stroke paths for the four rail icons (lucide's file, pencil,
// settings, and circle-help glyphs, MIT-licensed).
const ICON_FILE: &str =
    "<path d=\"M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z\"/><polyline points=\"14 2 14 8 20 8\"/>";
const ICON_EDIT: &str = "<path d=\"M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z\"/>";
const ICON_SETTINGS: &str = "<path d=\"M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/>";
const ICON_HELP: &str = "<circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3\"/><path d=\"M12 17h.01\"/>";

/// The project site, the target of the brand link in every frontend.
const BRAND_URL: &str = "https://www.epher.org";

/// The epher mark: the rounded tile with the monogram "e" (the same
/// artwork as the site's icon.svg), colored with the theme tokens so it
/// reads on every theme; the tile and the counter take the text color
/// and the glyph the background color, the same flip the website's icon
/// variants make for the dark theme. The children carry classes
/// (`brand-tile`, `brand-glyph`, `brand-counter`) that the stylesheet
/// fills; `fill` stays a CSS property so the palette follows the theme.
fn brand_icon() -> yew::Html {
    yew::Html::from_html_unchecked(
        r#"<svg class="brand-icon" viewBox="0 0 512 512" aria-hidden="true" focusable="false">
  <rect class="brand-tile" width="512" height="512" rx="96"/>
  <g transform="translate(38.55 57.35) scale(4.85)">
    <path class="brand-glyph" d="M66 10C72.2882 25.3312 78.7226 54.8252 54 57L54 2C36.7894 2 19.7138 2.46282 8.63812 18C3.99588 24.5122 3.00299 32.2411 3 40C2.99172 61.4514 16.8873 82.2066 40 83.9097C56.9179 85.1564 74.8247 82.3137 84.892 67C92.498 55.4303 92.6651 37.173 89.9961 24C89.1789 19.9666 88.3893 13.4681 84.6065 11.0278C80.2558 8.2212 71.0315 10 66 10z"/>
    <path class="brand-counter" d="M38 57L38 27C33.573 27.193 28.8439 27.8014 25.3403 30.8032C13.3927 41.0398 26.0822 55.9516 38 57z"/>
  </g>
</svg>"#.into(),
    )
}

fn download_text_file(filename: &str, text: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(text));
    let Ok(blob) = web_sys::Blob::new_with_str_sequence(&parts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    // The anchor must live in the document for the download to start,
    // and the blob URL must outlive the click, revoke it later, not
    // synchronously.
    if let Some(doc) = win.document() {
        if let Some(a) = doc
            .create_element("a")
            .ok()
            .and_then(|el| el.dyn_into::<web_sys::HtmlAnchorElement>().ok())
        {
            a.set_href(&url);
            a.set_download(filename);
            if let Some(body) = doc.body() {
                let _ = body.append_child(&a);
                a.click();
                let _ = body.remove_child(&a);
            }
        }
    }
    let url_clone = url;
    spawn_local(async move {
        gloo_timers::future::TimeoutFuture::new(10_000).await;
        let _ = web_sys::Url::revoke_object_url(&url_clone);
    });
}

/// File → Save (ADR-0024): ask the operating system where the file
/// should live. The desktop shell shows its native save dialog over IPC;
/// the PWA uses the browser's own save picker (File System Access API)
/// where it exists and falls back to a download elsewhere. Cancel stays
/// silent, like any native app; a written file is reported with its
/// path (desktop) or its name (browser).
fn save_with_dialog(
    bridge: Bridge,
    default_name: &str,
    text: String,
    result: &UseStateHandle<String>,
    localizer: &UseStateHandle<Localizer>,
    menu_open: &UseStateHandle<Option<&'static str>>,
) {
    let default_name = default_name.to_string();
    let result = result.clone();
    let localizer = localizer.clone();
    let menu_open = menu_open.clone();
    spawn_local(async move {
        let report =
            |result: &UseStateHandle<String>, localizer: &UseStateHandle<Localizer>, name: &str| {
                result.set(localizer.lookup_args("saved-script", &[("name", name)]));
            };
        if bridge == Bridge::Tauri {
            match bridge.save_file_dialog(&text, &default_name).await {
                Ok(Some(path)) => report(&result, &localizer, &path),
                Ok(None) => {}
                Err(e) => result.set(format!("error: {e}")),
            }
        } else {
            match browser_save_dialog(&default_name, &text).await {
                Ok(Some(name)) => report(&result, &localizer, &name),
                Ok(None) => {}
                Err(_) => {
                    download_text_file(&default_name, &text);
                    result.set(localizer.lookup("menu-saved"));
                }
            }
        }
        menu_open.set(None);
    });
}

/// The browser's own save dialog (File System Access API, Chromium).
/// `Ok(None)` = the user cancelled; `Err` = this browser has no picker
/// (the caller falls back to a download).
async fn browser_save_dialog(default_name: &str, text: &str) -> Result<Option<String>, String> {
    let window = web_sys::window().ok_or_else(|| "no window".to_string())?;
    let unavailable = || "save picker unavailable".to_string();
    let picker = js_sys::Reflect::get(&window, &JsValue::from_str("showSaveFilePicker"))
        .map_err(|_| unavailable())?;
    if !picker.is_function() {
        return Err(unavailable());
    }
    let picker_fn = picker
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?;

    let accept = js_sys::Object::new();
    let extensions = js_sys::Array::new();
    extensions.push(&JsValue::from_str(".epher"));
    js_sys::Reflect::set(&accept, &JsValue::from_str("text/plain"), &extensions)
        .map_err(|_| unavailable())?;
    let type_entry = js_sys::Object::new();
    js_sys::Reflect::set(
        &type_entry,
        &JsValue::from_str("description"),
        &JsValue::from_str("epher"),
    )
    .map_err(|_| unavailable())?;
    js_sys::Reflect::set(&type_entry, &JsValue::from_str("accept"), &accept)
        .map_err(|_| unavailable())?;
    let types = js_sys::Array::new();
    types.push(&type_entry);
    let options = js_sys::Object::new();
    js_sys::Reflect::set(
        &options,
        &JsValue::from_str("suggestedName"),
        &JsValue::from_str(default_name),
    )
    .map_err(|_| unavailable())?;
    js_sys::Reflect::set(&options, &JsValue::from_str("types"), &types)
        .map_err(|_| unavailable())?;

    let window_js: JsValue = window.into();
    let promise = picker_fn
        .call1(&window_js, &options)
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    let handle = match JsFuture::from(promise).await {
        Ok(handle) => handle,
        Err(e) => {
            let cancelled = e
                .dyn_ref::<web_sys::DomException>()
                .map(|de| de.name() == "AbortError")
                .unwrap_or(false);
            return if cancelled {
                Ok(None)
            } else {
                Err(unavailable())
            };
        }
    };
    let name = js_sys::Reflect::get(&handle, &JsValue::from_str("name"))
        .map(|v| v.as_string().unwrap_or_default())
        .unwrap_or_default();
    let writable = js_sys::Reflect::get(&handle, &JsValue::from_str("createWritable"))
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?
        .call0(&handle)
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    let writable = JsFuture::from(writable).await.map_err(|_| unavailable())?;
    let write = js_sys::Reflect::get(&writable, &JsValue::from_str("write"))
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?;
    let write_promise = write
        .call1(&writable, &JsValue::from_str(text))
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    JsFuture::from(write_promise)
        .await
        .map_err(|_| unavailable())?;
    let close = js_sys::Reflect::get(&writable, &JsValue::from_str("close"))
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| unavailable())?;
    let close_promise = close
        .call0(&writable)
        .map_err(|_| unavailable())?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| unavailable())?;
    JsFuture::from(close_promise)
        .await
        .map_err(|_| unavailable())?;
    Ok(Some(name))
}

/// The browser's own open picker (File System Access API, Chromium),
/// the device's file explorer, or `None` when this browser has none
/// (the caller falls back to the hidden file input).
fn browser_open_picker() -> Option<js_sys::Function> {
    let window = web_sys::window()?;
    let picker = js_sys::Reflect::get(&window, &JsValue::from_str("showOpenFilePicker")).ok()?;
    picker.dyn_into::<js_sys::Function>().ok()
}

/// What `showOpenFilePicker` resolved to: a file, a user cancellation
/// (stay silent, like the save dialog, ADR-0024), or a failure the
/// caller falls back from.
enum OpenOutcome {
    File(web_sys::File),
    Cancelled,
    Failed,
}

/// Run the open picker. The file-type filter is deliberately empty
/// (ADR-0028): the user navigates their files freely.
async fn browser_open_dialog() -> OpenOutcome {
    let Some(picker) = browser_open_picker() else {
        return OpenOutcome::Failed;
    };
    let types = js_sys::Array::new();
    let opts = js_sys::Object::new();
    if js_sys::Reflect::set(&opts, &JsValue::from_str("types"), &types).is_err() {
        return OpenOutcome::Failed;
    }
    let Ok(promise) = picker.call1(&JsValue::UNDEFINED, &opts) else {
        return OpenOutcome::Failed;
    };
    match JsFuture::from(js_sys::Promise::from(promise)).await {
        Err(e) => {
            let cancelled = js_sys::Reflect::get(&e, &JsValue::from_str("name"))
                .ok()
                .and_then(|v| v.as_string())
                .as_deref()
                == Some("AbortError");
            if cancelled {
                OpenOutcome::Cancelled
            } else {
                OpenOutcome::Failed
            }
        }
        Ok(handles) => {
            let handles = js_sys::Array::from(&handles);
            let handle = handles.get(0);
            let Ok(get_file) = js_sys::Reflect::get(&handle, &JsValue::from_str("getFile")) else {
                return OpenOutcome::Failed;
            };
            let Ok(file_fn) = get_file.dyn_into::<js_sys::Function>() else {
                return OpenOutcome::Failed;
            };
            let Ok(file) = file_fn.call0(&handle) else {
                return OpenOutcome::Failed;
            };
            match JsFuture::from(js_sys::Promise::from(file)).await {
                Ok(v) => v
                    .dyn_into::<web_sys::File>()
                    .map(OpenOutcome::File)
                    .unwrap_or(OpenOutcome::Failed),
                Err(_) => OpenOutcome::Failed,
            }
        }
    }
}

/// Read an opened file's text.
async fn open_file_text(file: web_sys::File) -> Option<String> {
    JsFuture::from(file.text())
        .await
        .ok()
        .and_then(|v| v.as_string())
}

/// Load opened history text (ADR-0025): the current history clears,
/// then each non-empty line is recorded, nothing executes, and the
/// new history persists through the bridge. The answer names the count.
/// Multi-line entries travel as one line with `\n` escapes (ADR-0027
/// amendment): the two-character sequence becomes the entry's newline
/// on load.
#[function_component(EpherApp)]
fn epher_app() -> Html {
    let session = use_state(Session::new);
    // The live session cell (stale-deref rule): the store-changed apply
    // and the submit both read and write this Rc<RefCell<Session>> in
    // lockstep with the render state, so a callback never observes the
    // pre-set value of the Yew handle.
    let session_live = use_state(|| Rc::new(RefCell::new(Session::new())));
    let input = use_state(String::new);
    let form_ref = use_node_ref();
    let input_ref = use_node_ref();
    let result = use_state(String::new);
    // Flips true for a moment after the answer's copy button is pressed
    // (ADR-0057): the icon answers as a check and the label as
    // "Copied", then the timer resets both.
    let answer_copied = use_state(|| false);
    // The pane's presentation toggles (ADR-0078): short-numbers view
    // (values at six significant digits, full value on hover, copy
    // unchanged), which long lists sit unfolded, and which line just
    // answered a copy.
    let short_digits = use_state(|| false);
    let expanded_lines: UseStateHandle<std::collections::HashSet<usize>> =
        use_state(std::collections::HashSet::new);
    let line_copied = use_state(|| None::<usize>);
    // A long result opens on its answer, not on its setup echo: scroll
    // the pane to the emphasized line (the transcript's answer, ADR-0078
    // R4 as amended — the last line, or the labeled line above a trailing
    // check), falling back to the first non-setup line when a transcript
    // has no emphasis at all. Any unfoldings from the previous transcript
    // are dropped.
    {
        let result = result.clone();
        let expanded_lines = expanded_lines.clone();
        use_effect_with(result.clone(), move |r| {
            expanded_lines.set(std::collections::HashSet::new());
            if !r.is_empty() {
                // The macOS desktop shell never announces live regions, so
                // the answer row takes focus instead: focus changes are what
                // VoiceOver reliably speaks there. Deferred by one tick
                // because Yew runs this effect before the pane it must
                // focus is committed to the DOM. Browsers announce through
                // the live region and keep focus in the entry.
                if live_region_is_silent() {
                    gloo_timers::callback::Timeout::new(0, announce_answer_in_shell).forget();
                }
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    if !answer_fits(r) {
                        let answer = doc.query_selector("#graph-pane .pane-answer-final");
                        let target = match answer {
                            Ok(Some(el)) => Some(el),
                            _ => doc
                                .query_selector("#graph-pane .pane-answer:not(.pane-answer-setup)")
                                .ok()
                                .flatten(),
                        };
                        if let Some(el) = target {
                            el.scroll_into_view();
                        }
                    }
                }
            }
            || {}
        });
    }
    // The answer on screen is part of the PWA's recent activity
    // (ADR-0057). An effect keyed on the result state persists it with
    // the fresh value: a submit closure's handle still derefs to the
    // previous render's answer, the exact trap the session-live cell
    // exists to avoid.
    {
        let result = result.clone();
        use_effect_with(result.clone(), move |r| {
            // The empty mount value never writes: the init restore below
            // reads this same key, and a mount-time wipe would erase the
            // answer before the restore could see it.
            if !r.is_empty() {
                if let Some(store) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    let _ = store.set_item("epher-result", r);
                }
            }
            || {}
        });
    }
    let localizer = use_state(|| {
        // ADR-0008 (issue #322): the boot locale is the browser's own
        // report ranked under a stored choice, not a hard English default;
        // resolved once here at mount.
        let stored = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item("epher-language").ok().flatten());
        let detected = detected_languages();
        boot_localizer(stored.as_deref(), &detected)
    });
    {
        let session_live = session_live.clone();
        let localizer = localizer.clone();
        // Errors carry the UI language from the first submission
        // (ADR-0098); the startup loads and every language switch below
        // reinstall the renderer with the Localizer they resolve.
        use_effect_with((), move |_| {
            install_error_renderer(&mut session_live.borrow_mut(), &localizer);
        });
    }
    let graph = use_state(Vec::<SampledCurve>::new);
    let data = use_state(|| Option::<DataPlot>::None);
    let pois = use_state(Vec::<graph::Poi>::new);
    let trace = use_state(|| Option::<graph::TracePoint>::None);
    // Graph options (ADR-0019, on the pane itself since ADR-0020): whether
    // the pane lists the points of interest and marks them on the plot,
    // and the curve line width. Display-only; the analysis always runs,
    // so switching back is instant. Mobile remembers each graph kind's
    // width independently (ADR-0035): 3D starts at 0.1, thin lines for
    // the small screen (ADR-0031); 2D starts at the desktop default.
    // Desktop keeps one shared width for both kinds (ADR-0020).
    let poi_list = use_state(|| true);
    let poi_markers = use_state(|| true);
    let width_2d = use_state(|| graph::DEFAULT_STROKE_WIDTH);
    // The 3D wireframe width (ADR-0055 desktop, ADR-0035 mobile): the
    // desktop range is 0–0.4 step 0.05 with 0.2 the default; the touch
    // layout keeps ADR-0035's 0–0.2 step 0.01 with 0.1. The width is a
    // screen-px measure (vector-effect), so the defaults draw a 2 px
    // (desktop) or 1 px (mobile) line on any display and in the exports
    //, the two kinds own separate sliders, and a 3D surface keeps its
    // own default rather than inheriting the 2D curve's.
    let width_3d = use_state(|| graph::three_d_default_width(mobile_layout()));
    // Per-curve visibility (ADR-0015 amendment): each legend entry has a
    // checkbox, checked by default; unchecking hides that curve from the
    // plot, its points of interest, and the SVG export. Reset whenever a
    // new plot replaces the curve list.
    let hidden = use_state(Vec::<bool>::new);
    // 3D per-element visibility (ADR-0055): the surface and space-curve
    // legends carry the same checkboxes as the 2D curve legend. Hidden
    // indices keep their palette slots, so a hidden neighbour never
    // shifts the remaining elements' colours.
    let hidden_surfaces = use_state(Vec::<usize>::new);
    let hidden_curves3d = use_state(Vec::<usize>::new);
    // Which side of the 880px breakpoint the window is on (ADR-0016): the
    // width slider's range is a mobile/desktop decision (0–0.2 step 0.01
    // vs 0.1–4 step 0.1), and it tracks window resizes.
    let is_mobile = use_state(mobile_layout);
    let live = use_state(|| Rc::new(RefCell::new(GraphLive::default())));
    let surface = use_state(Vec::<epher_core::graph::Surface>::new);
    // The 3D parametric curves (`graph3d param ...`, ADR-0054): the
    // curve sibling of the surface set; the pane shows one kind at a
    // time.
    let curve3ds = use_state(Vec::<epher_core::graph::SpaceCurve>::new);
    // The solar system scene (`solar3d`, ADR-0037) plus the source of
    // its time expression, so playback can rebuild the scene per tick.
    let solar = use_state(|| Option::<epher_core::astro::SolarScene>::None);
    let solar_source = use_state(|| Option::<String>::None);
    let view = use_state(epher_core::graph::View3D::default);
    // The live cell behind `view`: orbit emissions mutate it in place, so
    // a burst of drag/keyboard events accumulates instead of each event
    // reading the same stale handle snapshot and overwriting the last
    // (the v0.4.13 "shivering", the render-snapshot rule, ADR-0026).
    let view_cell = use_state(|| Rc::new(RefCell::new(epher_core::graph::View3D::default())));
    // Whether a 3D surface is currently plotted, the live spelling of
    // `!surface.is_empty()` for the width-slider's range decision, which
    // must read the kind at emit time (ADR-0035), not a stale handle
    // snapshot.
    let surface3d_cell = use_state(|| Rc::new(RefCell::new(false)));
    // The 3D fine-control sliders (ADR-0031): horizontal rotation,
    // vertical rotation, and zoom offsets; each −1..1, step 0.1, with 0
    // the default. They ride on top of the orbit base view, applied via
    // View3D::with_offsets, and reset whenever a 3D graph is drawn into
    // an empty pane.
    // ADR-0032: the two rotation sliders SPIN while non-zero, horizontal
    // around the vertical axis, vertical around the horizontal axis,
    // roughly one revolution in six seconds at full deflection. The phase
    // accumulates in a live cell per frame; `spin_phase` mirrors it for
    // rendering. At zero the phase freezes where the spin stopped; only a
    // fresh 3D graph or Clear graph resets it.
    let view_h = use_state(|| 0.0_f64);
    let view_v = use_state(|| 0.0_f64);
    let view_z = use_state(|| 0.0_f64);
    let spin_phase = use_state(|| (0.0_f64, 0.0_f64));
    let spin_phase_cell = use_state(|| Rc::new(RefCell::new((0.0_f64, 0.0_f64))));
    // The 2D plot's zoom window (ADR-0038): wheel, pinch, and the zoom
    // slider set an explicit x window; `None` is the auto-fit around the
    // samples. The live cell feeds the mount-time plot listeners, the
    // state mirrors it for rendering - the render-snapshot rule
    // (ADR-0026).
    let view2d = use_state(|| Option::<(f64, f64)>::None);
    let view2d_cell = use_state(|| Rc::new(RefCell::new(Option::<(f64, f64)>::None)));
    // The solar legend (ADR-0038): the bodies whose orbit, trail, and dot
    // are unchecked. A fresh scene starts with everything visible.
    let solar_hidden = use_state(Vec::<i64>::new);
    // The sweep selector's band (#459, ADR-0107): what one knob window
    // and one play cycle cover. Defaults to All (ADR-0091's outermost
    // shown orbit) and resets with every fresh solar submission or
    // clear, like the legend's hidden set.
    let solar_band = use_state(|| epher_core::astro::SolarBand::All);
    // The anchored knob windows (#459, ADR-0109): per knob name, the
    // frozen (min, max) track set when the pane appeared or a structural
    // change landed (fresh pane, legend toggle, preset, sweep change,
    // start of play). While the user scrubs, the window does not follow
    // the live value; clearing the map re-anchors the next render on the
    // drawn instant. A live cell like `play_cell` because the row
    // builder reads and seeds it during render.
    let solar_anchors = use_state(|| Rc::new(RefCell::new(HashMap::<String, (f64, f64)>::new())));
    // Live mirrors of the rotation slider values for the spin loop.
    let view_h_cell = use_state(|| Rc::new(RefCell::new(0.0_f64)));
    let view_v_cell = use_state(|| Rc::new(RefCell::new(0.0_f64)));
    // The zoom's live cell (ADR-0057): a pinch delivers a burst of
    // pointer moves within one render, and the state handle's deref
    // trails the render - the cell keeps every step composing on the
    // true value.
    let view_z_cell = use_state(|| Rc::new(RefCell::new(0.0_f64)));
    let play = use_state(|| Option::<PlaySpec>::None);
    // The playback analysis throttle: a persistent counter shared by the
    // per-render on_tick closures (each render rebuilds the closure for
    // the live_apply cell, so a captured Cell would reset every tick).
    let tick_no = use_state(|| Rc::new(std::cell::RefCell::new(0u32)));
    // The live cell behind `play`: the animation loop reads and advances
    // it across ticks; Yew handles captured at spawn read stale snapshots.
    let play_cell = use_state(|| Rc::new(RefCell::new(Option::<PlaySpec>::None)));
    // The 3D viewBox from the latest render; play start freezes it.
    let rendered_box = use_state(|| Rc::new(RefCell::new(None::<String>)));
    let show_install_cli = use_state(|| false);
    // Keypad tab + which pane faces the user on mobile (ADR-0016).
    let key_tab = use_state(|| "digits".to_string());
    // Keypad key hints (ADR-0039): the bar text while a key rests under
    // the pointer or holds focus (empty shows the idle prompt), and the
    // toggle that captions every key for touch screens, where hover and
    // focus do not exist.
    let key_hint_bar = use_state(String::new);
    let show_key_hints = use_state(|| false);
    // The keypad drawer (ADR-0060): false docks the keypad away, the
    // history list grows into its place, and the grab bar stays for the
    // drag that brings the keypad back to its spot.
    let keypad_open = use_state(|| true);
    let keypad_drawer_ref = use_node_ref();
    // The pending snap animation's timer: a new gesture (or toggle)
    // cancels it, or its cleanup would clear the height a live drag just
    // froze.
    let keypad_anim =
        use_state(|| Rc::new(RefCell::new(Option::<gloo_timers::callback::Timeout>::None)));
    let keypad_drag = use_state(|| Rc::new(RefCell::new(Option::<KeypadDrag>::None)));
    // The drawer's helper (ADR-0060): animate to a final state from
    // wherever the drawer is now, frozen inline height, one forced
    // reflow, target height with the transition on, then the inline
    // height clears so the resting class rule takes over. `dur_ms`
    // sets the snap's pace: a drag release is timed to its own flick.
    let keypad_animate = {
        let keypad_drawer_ref = keypad_drawer_ref.clone();
        let keypad_open = keypad_open.clone();
        let keypad_anim = keypad_anim.clone();
        move |open: bool, dur_ms: i32| {
            let Some(drawer) = keypad_drawer_ref.cast::<Element>() else {
                return;
            };
            let _ = drawer.class_list().remove_1("dragging");
            let Some(clip) = drawer
                .last_element_child()
                .and_then(|c| c.dyn_into::<HtmlElement>().ok())
            else {
                return;
            };
            let Some(body) = clip
                .first_element_child()
                .and_then(|b| b.dyn_into::<HtmlElement>().ok())
            else {
                return;
            };
            let open_h = body.offset_height() as f64;
            let start = clip.get_bounding_client_rect().height();
            let _ = clip.style().set_property("height", &format!("{start}px"));
            // The read forces the layout flush so the transition runs
            // from the frozen height, not from the rule it just left.
            let _ = clip.offset_height();
            let _ = clip
                .style()
                .set_property("height", &format!("{}", if open { open_h } else { 0.0 }));
            // The snap's own pace, matched to the flick. The shorthand
            // (not just the duration) goes inline so the closing
            // direction's visibility delay follows the same speed; the
            // stylesheet's prefers-reduced-motion rule keeps control
            // when no inline transition is set.
            let timeout_ms = if prefers_reduced() {
                300
            } else {
                let _ = clip.style().set_property(
                    "transition",
                    &format!(
                        "height {dur_ms}ms cubic-bezier(0.2, 0.8, 0.2, 1), visibility 0s {dur_ms}ms"
                    ),
                );
                dur_ms as u32 + 80
            };
            keypad_open.set(open);
            if let Some(t) = keypad_anim.borrow_mut().take() {
                t.cancel();
            }
            let clip = clip.clone();
            // The cell owns the timer: it stays alive until it fires (or
            // until the next gesture takes and cancels it, gloo's
            // Timeout cancels on drop). The fired timer sitting in the
            // cell is harmless; dropping it cancels nothing that runs.
            // It clears the inline height AND transition, so the next
            // drag's `transition: none` class rule applies again.
            *keypad_anim.borrow_mut() =
                Some(gloo_timers::callback::Timeout::new(timeout_ms, move || {
                    let _ = clip.style().remove_property("height");
                    let _ = clip.style().remove_property("transition");
                }));
        }
    };
    let on_grab_down = {
        let keypad_drawer_ref = keypad_drawer_ref.clone();
        let keypad_drag = keypad_drag.clone();
        let keypad_anim = keypad_anim.clone();
        Callback::from(move |e: web_sys::PointerEvent| {
            // A second pointer never steals the gesture.
            if keypad_drag.borrow().is_some() {
                return;
            }
            if let Some(t) = keypad_anim.borrow_mut().take() {
                t.cancel();
            }
            let Some(drawer) = keypad_drawer_ref.cast::<Element>() else {
                return;
            };
            let Some(clip) = drawer
                .last_element_child()
                .and_then(|c| c.dyn_into::<HtmlElement>().ok())
            else {
                return;
            };
            let Some(body) = clip
                .first_element_child()
                .and_then(|b| b.dyn_into::<HtmlElement>().ok())
            else {
                return;
            };
            let _ = drawer.class_list().add_1("dragging");
            // Capture on the pressed element: moves keep arriving even
            // when the finger or cursor leaves the 24px strip.
            if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) {
                let _ = el.set_pointer_capture(e.pointer_id());
            }
            let y = e.client_y() as f64;
            *keypad_drag.borrow_mut() = Some(KeypadDrag {
                pointer_id: e.pointer_id(),
                y0: y,
                start_h: clip.get_bounding_client_rect().height(),
                open_h: body.offset_height() as f64,
                last_y: y,
                last_t: js_sys::Date::now(),
                pending_y: None,
                frame_armed: false,
                frame_handle: 0,
                vel: 0.0,
            });
            e.prevent_default();
        })
    };
    let on_grab_move = {
        let keypad_drawer_ref = keypad_drawer_ref.clone();
        let keypad_drag = keypad_drag.clone();
        Callback::from(move |e: web_sys::PointerEvent| {
            let mut drag = keypad_drag.borrow_mut();
            let Some(d) = drag.as_mut() else {
                return;
            };
            if d.pointer_id != e.pointer_id() {
                return;
            }
            let y = e.client_y() as f64;
            // The keypad follows the pointer one write per display
            // frame: the sample lands in the cell, and an armed
            // animation frame applies it. A 1000 Hz mouse then costs
            // one style write a frame, not one per event, and the
            // drag stays glued to the pointer without layout storms.
            d.pending_y = Some(y);
            if !d.frame_armed {
                let drawer = keypad_drawer_ref.clone();
                let drag_cell = keypad_drag.clone();
                let frame = Closure::wrap(Box::new(move || {
                    let mut drag = drag_cell.borrow_mut();
                    let Some(d) = drag.as_mut() else {
                        return;
                    };
                    d.frame_armed = false;
                    let Some(y) = d.pending_y.take() else {
                        return;
                    };
                    // Frame-to-frame velocity (EMA-smoothed), the
                    // release flick's read on how fast the drawer
                    // was really moving.
                    let t = js_sys::Date::now();
                    let dt = t - d.last_t;
                    if dt > 0.0 {
                        d.vel = 0.7 * ((y - d.last_y) / dt) + 0.3 * d.vel;
                    }
                    d.last_y = y;
                    d.last_t = t;
                    // Dragging down shrinks the drawer; the history
                    // list grows into the freed space live.
                    let h = (d.start_h - (y - d.y0)).clamp(0.0, d.open_h);
                    if let Some(drawer) = drawer.cast::<Element>() {
                        if let Some(clip) = drawer
                            .last_element_child()
                            .and_then(|c| c.dyn_into::<HtmlElement>().ok())
                        {
                            let _ = clip.style().set_property("height", &format!("{h}px"));
                        }
                    }
                }) as Box<dyn Fn()>);
                if let Some(w) = web_sys::window() {
                    if let Ok(handle) = w.request_animation_frame(frame.as_ref().unchecked_ref()) {
                        let d = drag.as_mut().unwrap();
                        d.frame_armed = true;
                        d.frame_handle = handle;
                        std::mem::forget(frame); // fired once; the flags above govern it
                    }
                }
            }
        })
    };
    let on_grab_end = {
        let keypad_drawer_ref = keypad_drawer_ref.clone();
        let keypad_drag = keypad_drag.clone();
        let keypad_animate = keypad_animate.clone();
        Callback::from(move |e: web_sys::PointerEvent| {
            let Some(d) = keypad_drag.borrow_mut().take() else {
                return;
            };
            if d.pointer_id != e.pointer_id() {
                return;
            }
            // A still-armed frame has nothing to apply (the cell went
            // with the take), cancel it so it cannot write after the
            // snap started.
            if d.frame_armed {
                if let Some(w) = web_sys::window() {
                    let _ = w.cancel_animation_frame(d.frame_handle);
                }
            }
            let _ = keypad_drawer_ref
                .cast::<Element>()
                .map(|drawer| drawer.class_list().remove_1("dragging"));
            // The snap matches the flick: a fast fling crosses its
            // distance quickly (tens of ms), a slow release eases
            // over the full pace. The result lands between a floor
            // (below which the animation cannot register) and the
            // stylesheet's resting pace. keypad_snap answers
            // "collapse?": open is its negation, as at every call
            // site.
            let current = keypad_drawer_ref
                .cast::<Element>()
                .and_then(|drawer| drawer.last_element_child())
                .and_then(|c| c.dyn_into::<HtmlElement>().ok())
                .map(|clip| clip.get_bounding_client_rect().height())
                .unwrap_or(0.0);
            let collapse = keypad_snap(current, d.open_h, d.vel);
            let open = !collapse;
            let target = if open { d.open_h } else { 0.0 };
            let speed = d.vel.abs().max(0.4);
            let dur = (((target - current).abs() / speed) as i32).clamp(110, 240);
            keypad_animate(open, dur);
        })
    };
    let active_pane = use_state(|| "calc".to_string());
    // The entry's selection, mirrored while it owns focus and refreshed
    // at each keypad mousedown (ADR-0035): keypad presses read it, because
    // the button's mousedown default action blurs the entry, and the blur
    // that closes the mobile keyboard also zeroes the DOM selection in
    // Chromium. The tuple carries ranges, so replacing a selection works.
    let cursor_cell = use_state(|| Rc::new(RefCell::new((0usize, 0usize))));
    // The UI theme (ADR-0017): dark is the default; light and night are
    // set from the Settings menu or the `theme` command. The open menu
    // bar item (File/Edit/Settings) drives the dropdown (ADR-0017).
    let theme = use_state(|| {
        // The stored choice applies at mount, the way the boot language
        // does (issue #322): the startup effect no longer re-reads it.
        // Unknown values fall to dark, the app default (ADR-0017).
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item("epher-theme").ok().flatten())
            .filter(|t| is_theme_choice(t))
            .unwrap_or_else(|| "dark".to_string())
    });
    // Result rendering (ADR-0043): exact fractions (default on), the
    // notation, and thousands separators, from the Settings menu.
    let display_prefs = use_state(DisplayPrefs::default);
    let menu_open = use_state(|| Option::<&'static str>::None);
    // A live mirror of `menu_open` for long-lived closures (Yew handles
    // are render snapshots; the Rc cell updates every render).
    let menu_open_cell = use_state(|| Rc::new(RefCell::new(Option::<&'static str>::None)));
    *menu_open_cell.borrow_mut() = *menu_open;
    let hamburger_open = use_state(|| false);
    let guide_open = use_state(|| false);
    // The guide's per-locale markdown cache (ADR-0053): the overlay
    // reads it each render; the effect below starts the fetch. The tick
    // bumps when a fetch lands so the open overlay re-renders.
    let guide_cache: Rc<RefCell<HashMap<String, GuideEntry>>> = use_mut_ref(HashMap::new);
    let guide_tick = use_state(|| 0u32);
    {
        let guide_open = guide_open.clone();
        let guide_cache = guide_cache.clone();
        let guide_tick = guide_tick.clone();
        let locale = (*localizer).locale().to_string();
        use_effect_with((guide_open, locale), move |(open, locale)| {
            if **open {
                let known = guide_cache.borrow().contains_key(locale.as_str());
                if !known {
                    guide_cache
                        .borrow_mut()
                        .insert(locale.clone(), GuideEntry::Loading);
                    let guide_cache = guide_cache.clone();
                    let locale = locale.clone();
                    let file = epher_guide::file_name(&locale);
                    spawn_local(async move {
                        let md = fetch_text(&format!("guide/{file}")).await;
                        guide_cache.borrow_mut().insert(
                            locale,
                            match md {
                                Some(text) => GuideEntry::Ready(Rc::from(text.as_str())),
                                None => GuideEntry::Failed,
                            },
                        );
                        guide_tick.set((*guide_tick).wrapping_add(1));
                    });
                }
            }
            move || {}
        });
    }
    // The constants browser (ADR-0045): Help menu -> Constants, the
    // grouped builtin list that inserts a name into the entry field.
    let constants_open = use_state(|| false);
    let constants_query = use_state(String::new);
    let constants_close_ref = use_node_ref();
    {
        // Focus the close button whenever the browser opens, like the
        // guide dialog, so Escape works from the first keypress.
        let constants_open = constants_open.clone();
        let constants_close_ref = constants_close_ref.clone();
        use_effect_with(constants_open, move |open| {
            if **open {
                if let Some(el) = constants_close_ref.cast::<web_sys::HtmlElement>() {
                    let _ = el.focus();
                }
            }
            || {}
        });
    }
    let on_close_constants = {
        let constants_open = constants_open.clone();
        Callback::from(move |_: web_sys::MouseEvent| constants_open.set(false))
    };
    // The examples browser (ADR-0077): File menu -> Example scripts, the
    // bundled catalog in a searchable dialog; picking one loads the
    // script into the entry field.
    let examples_shown = use_state(|| false);
    let examples_query = use_state(String::new);
    let examples_close_ref = use_node_ref();
    {
        // Focus the close button whenever the browser opens, like the
        // constants browser, so Escape works from the first keypress.
        let examples_shown = examples_shown.clone();
        let examples_close_ref = examples_close_ref.clone();
        use_effect_with(examples_shown, move |shown| {
            if **shown {
                if let Some(el) = examples_close_ref.cast::<web_sys::HtmlElement>() {
                    let _ = el.focus();
                }
            }
            || {}
        });
    }
    let on_close_examples = {
        let examples_shown = examples_shown.clone();
        Callback::from(move |_: web_sys::MouseEvent| examples_shown.set(false))
    };
    // Load an example: the script's text stages into the entry field
    // (the Load-script semantics, ADR-0059 paste rules included), the
    // status line says so, and the browser closes.
    let on_pick_example = {
        let input = input.clone();
        let cursor_cell = cursor_cell.clone();
        let input_ref = input_ref.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        let examples_shown = examples_shown.clone();
        Callback::from(move |path: &'static str| {
            if let Some(entry) = epher_scripts_catalog::ENTRIES
                .iter()
                .find(|e| e.path == path)
            {
                stage_in_entry(&input, &cursor_cell, &input_ref, entry.content.to_string());
                result.set(localizer.lookup("menu-loaded"));
            }
            examples_shown.set(false);
        })
    };
    // Insert a constant name at the entry's cursor; the same splice a
    // keypad press does (ADR-0045): selection-replacing, cursor after
    // the name, and the browser stays open for the next pick.
    let insert_constant = {
        let input = input.clone();
        let input_ref = input_ref.clone();
        let cursor_cell = cursor_cell.clone();
        Callback::from(move |name: String| {
            let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() else {
                return;
            };
            let mut v = (*input).clone();
            let (s, e) = *cursor_cell.borrow();
            let (s, e) = (s.min(v.chars().count()), e.min(v.chars().count()));
            v.replace_range(char_byte(&v, s)..char_byte(&v, e), &name);
            input.set(v.clone());
            ta.set_value(&v);
            let pos = s + name.chars().count();
            ta.set_selection_start(Some(pos as u32)).ok();
            ta.set_selection_end(Some(pos as u32)).ok();
            *cursor_cell.borrow_mut() = (pos, pos);
        })
    };
    // The in-app guide's search box (ADR-0038): the query drives a scan
    // over the rendered guide text; hits jump to their match.
    let guide_query = use_state(String::new);
    let guide_hits = use_state(Vec::<GuideHit>::new);
    let guide_close_ref = use_node_ref();
    {
        // Focus the close button whenever the guide opens so Escape works
        // from the first keypress (autofocus only fires on first insert).
        let guide_open = guide_open.clone();
        let guide_close_ref = guide_close_ref.clone();
        use_effect_with(guide_open, move |open| {
            if **open {
                if let Some(el) = guide_close_ref.cast::<web_sys::HtmlElement>() {
                    let _ = el.focus();
                }
            }
            || {}
        });
    }
    let file_ref = use_node_ref();
    // The history list's section - the `history` command (ADR-0038) and
    // keyboard cycling focus it.
    let history_box_ref = use_node_ref();
    let bridge = Bridge::detect();

    // The history walk (ADR-0093): on an empty entry, Down recalls the
    // newest history line and the arrows then walk the list (Down older,
    // Up newer, the way the list renders, newest on top), the list
    // highlighting the recalled row. The walk is `(displayed row, text)`
    // and stays active only while the entry still shows that text (see
    // [`recalled_row`]); the submit, the clear-history, and the store-changed
    // apply paths drop it because the list itself changes.
    let recall = use_state(|| None::<(usize, String)>);
    // Keep the recalled row in view: the history box scrolls by the least
    // amount that shows it, under its sticky heading. Touch layouts skip
    // it: the entry is where the eyes are, and the box may sit below the
    // fold, so scrolling to it would push the entry out of view.
    {
        let recall = recall.clone();
        let input = input.clone();
        let history_box_ref = history_box_ref.clone();
        use_effect_with(recall.clone(), move |recall| {
            let Some(row) = recalled_row(recall, &input) else {
                return;
            };
            if mobile_layout() {
                return;
            }
            let Some(section) = history_box_ref.cast::<HtmlElement>() else {
                return;
            };
            let Ok(Some(li)) =
                section.query_selector(&format!(".history-row:nth-child({})", row + 1))
            else {
                return;
            };
            let Ok(li) = li.dyn_into::<HtmlElement>() else {
                return;
            };
            let head = section
                .query_selector(".history-head")
                .ok()
                .flatten()
                .and_then(|h| h.dyn_into::<HtmlElement>().ok())
                .map(|h| h.offset_height() as f64)
                .unwrap_or(0.0);
            let box_rect = section.get_bounding_client_rect();
            let row_rect = li.get_bounding_client_rect();
            let top = box_rect.top() + head;
            if row_rect.top() < top {
                section.set_scroll_top(section.scroll_top() - (top - row_rect.top()).ceil() as i32);
            } else if row_rect.bottom() > box_rect.bottom() {
                section.set_scroll_top(
                    section.scroll_top() + (row_rect.bottom() - box_rect.bottom()).ceil() as i32,
                );
            }
        });
    }

    // Clear history (the button next to the list): empty the session's
    // history, persist the cleared state in the desktop shell, and leave
    // definitions, constants, and plotted curves untouched.
    // ===== the destructive guard (ADR-0094 amendment, issue #316) =====
    //
    // The armed action lives in a render-stable `Rc<RefCell>` slot the
    // document-level disarmer reads from outside Yew's callbacks; the
    // tick exists only to make Yew re-render when the listener changes
    // the slot. The slot is created once and never `.set()`, so every
    // handle and closure clone shares it; a plain render-local `Cell`
    // would be re-created on every render and the arm would not survive
    // to the confirming activation (the live_apply cell at the session
    // loop learned the same lesson).
    let armed_destructive = use_state(|| Rc::new(RefCell::new(None::<DestructiveGesture>)));
    let armed_tick = use_state(|| 0u32);
    // The cleared history's one slot (ADR-0094): the activation right
    // after a confirmed clear brings the entries back, however the
    // clear was spelled.
    let cleared_history = use_state(|| None::<Vec<epher_core::HistoryEntry>>);

    // Any interaction that is not itself an activation of the armed
    // gesture cancels it: one capture-phase pair sees clicks and keys
    // before the app's own handlers, so no handler has to remember to
    // disarm. The trash is exempt because its click is the pointer
    // confirmation and its callback decides. Keys in the entry are the
    // composition of the typed confirmation, not a cancelling
    // interaction - exempting only Enter left no reachable typed
    // confirm, because the command's own letters cancelled the arm
    // before the Enter could carry it - so composition stays exempt and
    // the submit path decides; Escape anywhere is an explicit cancel.
    {
        let armed = armed_destructive.clone();
        let armed_tick = armed_tick.clone();
        use_effect_with((), move |_| {
            let armed_click = armed.clone();
            let tick_click = armed_tick.clone();
            let on_click = Closure::wrap(Box::new(move |e: web_sys::MouseEvent| {
                let exempt = e
                    .target()
                    .and_then(|t| t.dyn_ref::<Element>().cloned())
                    .and_then(|el| el.closest("button.clear-history").ok().flatten())
                    .is_some();
                if !exempt && armed_click.borrow().is_some() {
                    set_armed(&armed_click, &tick_click, None);
                }
            }) as Box<dyn FnMut(web_sys::MouseEvent)>);
            let armed_key = armed.clone();
            let tick_key = armed_tick.clone();
            let on_key = Closure::wrap(Box::new(move |e: web_sys::KeyboardEvent| {
                let in_entry = e
                    .target()
                    .and_then(|t| t.dyn_ref::<HtmlTextAreaElement>().cloned())
                    .is_some();
                let exempt = in_entry && e.key() != "Escape";
                if !exempt && armed_key.borrow().is_some() {
                    set_armed(&armed_key, &tick_key, None);
                }
            }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                let _ = doc.add_event_listener_with_callback_and_bool(
                    "click",
                    on_click.as_ref().unchecked_ref(),
                    true,
                );
                let _ = doc.add_event_listener_with_callback_and_bool(
                    "keydown",
                    on_key.as_ref().unchecked_ref(),
                    true,
                );
            }
            // App-lifetime listeners: the guard lives as long as the app.
            on_click.forget();
            on_key.forget();
            || {}
        });
    }

    // One guarded clear, shared by the trash click and the typed
    // `clear history`: the restore outranks the guard (ADR-0094), the
    // first activation arms, the same action performs, the other
    // gesture cancels without performing.
    let guard_clear_history: Rc<dyn Fn()> = {
        let session = session.clone();
        let session_live = session_live.clone();
        let result = result.clone();
        let recall = recall.clone();
        let cleared_history = cleared_history.clone();
        let localizer = localizer.clone();
        let armed = armed_destructive.clone();
        let armed_tick = armed_tick.clone();
        Rc::new(move || {
            if let Some(entries) = (*cleared_history).clone() {
                cleared_history.set(None);
                set_armed(&armed, &armed_tick, None);
                let mut s = (*session).clone();
                s.restore_history(entries);
                let json = json_string(&s.history());
                let restored = s.history().to_vec();
                // Both slots publish: the render reads the state, the
                // next submit starts from the live cell. A state
                // handle derefs to the LAST RENDER's value inside a
                // callback, so the live cell copies `s` itself.
                session.set(s.clone());
                *session_live.borrow_mut() = s;
                bridge.save_history(&restored);
                if let Some(store) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    if let Some(json) = json {
                        let _ = store.set_item("epher-history", &json);
                    }
                }
                result.set(localizer.lookup("web-history-restored"));
                recall.set(None);
                return;
            }
            // The borrowed option is bound before the match: an
            // edition-2021 match holds scrutinee temporaries through the
            // arms, and the arms call `set_armed`'s `borrow_mut`.
            let armed_now = *armed.borrow();
            match guard_outcome(armed_now, DestructiveGesture::ClearHistory) {
                GuardOutcome::Arm => {
                    set_armed(&armed, &armed_tick, Some(DestructiveGesture::ClearHistory))
                }
                GuardOutcome::Disarm => set_armed(&armed, &armed_tick, None),
                GuardOutcome::Perform => {
                    set_armed(&armed, &armed_tick, None);
                    let mut s = (*session).clone();
                    cleared_history.set(Some(s.history().to_vec()));
                    s.clear_history();
                    session.set(s.clone());
                    *session_live.borrow_mut() = s;
                    bridge.save_history(&[]);
                    if let Some(store) =
                        web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                    {
                        let _ = store.set_item("epher-history", "[]");
                        let _ = store.remove_item("epher-result");
                    }
                    result.set(localizer.lookup("web-history-cleared"));
                    recall.set(None);
                }
            }
        })
    };

    let on_clear_history = {
        let guard = guard_clear_history.clone();
        Callback::from(move |_| guard())
    };

    // Inside the desktop shell: rebuild the session from the native store,
    // history plus saved functions and scripts replayed quietly, the exact
    // load_session recipe, and honor the stored language preference.
    // The same apply path serves the live store-changed broadcasts
    // (ADR-0010 amendment): another frontend's write arrives as a fresh
    // InitState and this applies it in place, so the open app always
    // mirrors the shared store.
    let apply_store_state = {
        let session = session.clone();
        let session_live = session_live.clone();
        let localizer = localizer.clone();
        let theme = theme.clone();
        let display_prefs = display_prefs.clone();
        let recall = recall.clone();
        move |state: InitState| {
            let mut s = Session::with_history(state.history);
            for line in &state.replay {
                s.submit_quiet(line);
            }
            // Keep the definitions the user created in THIS session but
            // has not `save`d yet: a store write from another frontend
            // (or our own echo) must not erase live work. The store's
            // bindings win over anything the replay re-applied. The
            // sources come from the live cell, never from the Yew state
            // handle: a deref of the handle can still hold the pre-set
            // value when this callback runs right after a submit, which
            // silently dropped freshly typed constants on reload
            // (v0.4.34: `const a = 1` then `graph3d …a…` errored with
            // "unknown name: a" on the desktop app).
            {
                let live = session_live.borrow();
                for source in live.def_sources().values() {
                    s.submit_quiet(source);
                }
                for source in live.const_sources().values() {
                    s.submit_quiet(source);
                }
            }
            // The shared session snapshot (ADR-0010 amendment): bindings
            // saved by whichever CLI/REPL/TUI/desktop frontend ran last,
            // `ans` and every user assignment carry over.
            s.restore_bindings(&state.session);
            // The display preferences (ADR-0043) come resolved from the
            // store, subscribed like the language and the theme (ADR-0010
            // amendment, 2026-11-28): the store's settings, not the state
            // handle's, shape this session, at startup and on every
            // broadcast.
            let display = state.display;
            s.set_display(display);
            session.set(s.clone());
            *session_live.borrow_mut() = s;
            // The list was replaced (ADR-0025 opened history, or another
            // frontend's write): a walk's row no longer names a line.
            recall.set(None);
            if let Some(code) = state.language {
                localizer.set(Localizer::resolve(Some(&code), &[]));
            }
            // A store apply rebuilds the session, so the error renderer
            // must ride on the replacement whatever the language did
            // (ADR-0098): the freshly built session renders Display.
            install_error_renderer(&mut session_live.borrow_mut(), &localizer);
            if let Some(name) = state.theme {
                theme.set(name);
            }
            // The settings menu reads this handle. Set it on every apply,
            // like the theme: a handle is a per-render snapshot, and this
            // closure's still holds the mount render's defaults, so "only
            // when different" would skip the very defaults. Applying never
            // publishes (the user's settings actions do): no loop.
            display_prefs.set(display);
            // The state parsed into this app's types: open the shell's
            // save gate (ADR-0010 amendment, 2026-11-27). Runs for the
            // startup init and for every store-changed broadcast, so
            // every applied state re-arms the saves.
            bridge.confirm_init();
        }
    };
    {
        let result = result.clone();
        let theme = theme.clone();
        let poi_list = poi_list.clone();
        let poi_markers = poi_markers.clone();
        let width_2d = width_2d.clone();
        let width_3d = width_3d.clone();
        let input = input.clone();
        let input_ref = input_ref.clone();
        let cursor_cell = cursor_cell.clone();
        let display_prefs = display_prefs.clone();
        let session_live = session_live.clone();
        let session = session.clone();
        use_effect_with((), move |_| {
            if bridge == Bridge::Tauri {
                let apply = apply_store_state.clone();
                spawn_local(async move {
                    match bridge.init().await {
                        Ok(state) => {
                            apply(state);
                            // Graph pane options live in the webview's
                            // localStorage on desktop too (ADR-0020); the
                            // native store carries only what must exist
                            // before mount.
                            if let Some(store) =
                                web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                            {
                                if let Ok(Some(v)) = store.get_item("epher-poi-list") {
                                    if v == "0" {
                                        poi_list.set(false);
                                    }
                                }
                                if let Ok(Some(v)) = store.get_item("epher-poi-markers") {
                                    if v == "0" {
                                        poi_markers.set(false);
                                    }
                                }
                                let (w2d, w3d) = stored_widths(&store, mobile_layout());
                                if let Some(w) = w2d {
                                    width_2d.set(w);
                                }
                                if let Some(w) = w3d {
                                    width_3d.set(w);
                                }
                            }
                        }
                        Err(e) => {
                            result.set(format!(
                                "warning: could not load saved data ({e}); starting fresh"
                            ));
                        }
                    }
                });
                // Live sync: every store write; this window's own or the
                // TUI's, the REPL's, a one-shot CLI run's, reapplies the
                // shared state immediately (ADR-0010 amendment).
                Bridge::listen_store_changed(apply_store_state.clone());
                // A `.epher` file opened while the app runs (macOS
                // document-open) stages in the entry like a history pick
                // (ADR-0069).
                {
                    let input = input.clone();
                    let cursor_cell = cursor_cell.clone();
                    let input_ref = input_ref.clone();
                    Bridge::listen_open_script(move |text| {
                        stage_in_entry(&input, &cursor_cell, &input_ref, text);
                    });
                }
                // The launch-time open (double-click association, the
                // desktop entry's `gui %f`): the shell kept the file until
                // the webview was ready; ask for it once (ADR-0069).
                {
                    let input = input.clone();
                    let cursor_cell = cursor_cell.clone();
                    let input_ref = input_ref.clone();
                    spawn_local(async move {
                        if let Some(file) = bridge.take_open_file().await {
                            stage_in_entry(&input, &cursor_cell, &input_ref, file.content);
                        }
                    });
                }
            } else {
                // The web app persists its theme and language overrides in
                // localStorage (no native store here, ADR-0010).
                let win = web_sys::window();
                if let Some(store) = win.as_ref().and_then(|w| w.local_storage().ok().flatten()) {
                    if let Ok(Some(t)) = store.get_item("epher-theme") {
                        if is_theme_choice(&t) {
                            theme.set(t);
                        }
                    }
                    if let Ok(Some(v)) = store.get_item("epher-poi-list") {
                        if v == "0" {
                            poi_list.set(false);
                        }
                    }
                    if let Ok(Some(v)) = store.get_item("epher-poi-markers") {
                        if v == "0" {
                            poi_markers.set(false);
                        }
                    }
                    // Result rendering (ADR-0043): the stored display
                    // preferences; defaults are exact fractions on, Auto
                    // notation, no separators. Read into one value and set
                    // once: a state handle is a per-render snapshot, so
                    // spreading `..*display_prefs` across three `set` calls
                    // would rebuild each from the mount's defaults, keep
                    // only the last, and start the session on defaults.
                    let mut prefs = DisplayPrefs::default();
                    if let Ok(Some(v)) = store.get_item("epher-exact") {
                        prefs.exact_fractions = v != "0";
                    }
                    if let Ok(Some(v)) = store.get_item("epher-format") {
                        prefs.notation = Notation::from_setting(&v);
                    }
                    if let Ok(Some(v)) = store.get_item("epher-separators") {
                        prefs.separators = v == "1";
                    }
                    display_prefs.set(prefs);
                    let (w2d, w3d) = stored_widths(&store, mobile_layout());
                    if let Some(w) = w2d {
                        width_2d.set(w);
                    }
                    if let Some(w) = w3d {
                        width_3d.set(w);
                    }
                    // The PWA's recent activity (ADR-0057): history, the
                    // session bindings (`ans` and every assignment), and the
                    // answer on screen, reopening shows where the user left
                    // off instead of a blank slate. A list written before
                    // ADR-0097 (plain strings) reads too: each is parsed
                    // once here, at the load door.
                    let mut restored: Option<Session> = None;
                    if let Ok(Some(json)) = store.get_item("epher-history") {
                        if let Ok(hist) = serde_json::from_str::<Vec<HistoryEntry>>(&json) {
                            let mut s = Session::with_history(hist);
                            if let Ok(Some(json)) = store.get_item("epher-bindings") {
                                if let Ok(bindings) = serde_json::from_str::<
                                    std::collections::HashMap<String, epher_core::Value>,
                                >(&json)
                                {
                                    s.restore_bindings(&bindings);
                                }
                            }
                            s.set_display(prefs);
                            restored = Some(s);
                        }
                    }
                    if let Some(s) = restored {
                        session.set(s.clone());
                        *session_live.borrow_mut() = s;
                    } else {
                        // The loaded display preferences (ADR-0043) shape the
                        // live session from the first submit on.
                        session_live.borrow_mut().set_display(prefs);
                    }
                    if let Ok(Some(text)) = store.get_item("epher-result") {
                        if !text.is_empty() {
                            result.set(text);
                        }
                    }
                }
                // The site's Examples page hands an example over via
                // localStorage on touch devices (ADR-0035 amendment):
                // tapping an example there copies it and opens the app
                // with it staged under `epher-example`. Consume it into
                // the entry with the cursor at its end; on mobile the
                // keypad composes from it without summoning the device
                // keyboard (the same rule as guide code loads).
                if let Some(store) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    if let Ok(Some(text)) = store.get_item("epher-example") {
                        let _ = store.remove_item("epher-example");
                        input.set(text.clone());
                        *cursor_cell.borrow_mut() = (text.chars().count(), text.chars().count());
                        if !mobile_layout() {
                            if let Some(ta) = input_ref.cast::<web_sys::HtmlTextAreaElement>() {
                                let _ = ta.focus();
                            }
                        }
                    }
                }
            }
            // A shared link (ADR-0038): `?expr=...` stages the expression
            // in the entry - the same contents a history pick loads. The
            // parameter is consumed so a reload starts clean.
            if let Some(window) = web_sys::window() {
                if let Ok(search) = window.location().search() {
                    if !search.is_empty() {
                        if let Ok(Some(expr)) = web_sys::UrlSearchParams::new_with_str(&search)
                            .map(|params| params.get("expr"))
                        {
                            if !expr.is_empty() {
                                input.set(expr.clone());
                                *cursor_cell.borrow_mut() =
                                    (expr.chars().count(), expr.chars().count());
                                if !mobile_layout() {
                                    if let Some(ta) =
                                        input_ref.cast::<web_sys::HtmlTextAreaElement>()
                                    {
                                        let _ = ta.focus();
                                    }
                                }
                            }
                        }
                        if let Ok(history) = window.history() {
                            let path = window.location().pathname().unwrap_or_default();
                            let url = format!(
                                "{}{}",
                                window.location().origin().unwrap_or_default(),
                                path
                            );
                            let _ = history.replace_state_with_url(
                                &wasm_bindgen::JsValue::NULL,
                                "",
                                Some(&url),
                            );
                        }
                    }
                }
            }
            || {}
        });
    }

    // Apply the theme token set (ADR-0017): the attribute swaps every
    // CSS custom property in one move, curves included. System is a
    // choice, not a token set: it resolves to light or dark by the
    // media query and re-resolves live when the OS switches sides
    // (issue #317).
    {
        let theme = theme.clone();
        use_effect_with((*theme).clone(), move |choice| {
            let cleanup: Box<dyn FnOnce()> = if *choice != "system" {
                set_document_theme(choice);
                Box::new(|| {})
            } else {
                set_document_theme(effective_theme(choice, system_prefers_light()));
                let listener = Closure::wrap(Box::new(move || {
                    set_document_theme(effective_theme("system", system_prefers_light()));
                }) as Box<dyn Fn()>);
                let mq = web_sys::window()
                    .and_then(|w| w.match_media("(prefers-color-scheme: light)").ok())
                    .flatten();
                if let Some(mq) = &mq {
                    mq.set_onchange(Some(listener.as_ref().unchecked_ref()));
                }
                Box::new(move || {
                    if let Some(mq) = &mq {
                        mq.set_onchange(None);
                    }
                    drop(listener);
                })
            };
            cleanup
        });
    }

    // The document language tracks the UI locale, and the layout flips to
    // RTL for Arabic (ADR-0008; ADR-0009 criterion 3.1.1): screen readers
    // pick voice and pronunciation from `lang`, and `dir` mirrors the
    // whole layout. Keyed on the locale so it follows the stored
    // preference at boot as well as a runtime switch.
    {
        let locale = localizer.locale().to_string();
        use_effect_with(locale, move |locale| {
            let doc = web_sys::window().and_then(|w| w.document());
            if let Some(el) = doc.as_ref().and_then(|d| d.document_element()) {
                let _ = el.set_attribute("lang", locale.as_str());
                let _ = el.set_attribute("dir", if locale == "ar" { "rtl" } else { "ltr" });
            }
            || {}
        });
    }

    // macOS desktop builds offer to install the `epher` terminal command
    // (ADR-0011): a one-click symlink into /usr/local/bin. The offer is
    // genuinely conditional: hidden whenever a working command already
    // exists, no matter which installer put it there — the script's
    // ~/.local/bin link, Homebrew's /opt/homebrew/bin link (the cask's
    // `binary` stanza or the formula), or this button's own
    // /usr/local/bin link.
    {
        let show_install_cli = show_install_cli.clone();
        use_effect_with((), move |_| {
            if bridge == Bridge::Tauri {
                spawn_local(async move {
                    if let Ok(true) = bridge.cli_install_supported().await {
                        let installed = bridge.cli_command_installed().await.unwrap_or(false);
                        if !installed {
                            show_install_cli.set(true);
                        }
                    }
                });
            }
            || {}
        });
    }

    let on_install_cli = {
        let result = result.clone();
        let localizer = localizer.clone();
        let show_install_cli = show_install_cli.clone();
        Callback::from(move |_| {
            let result = result.clone();
            let localizer = localizer.clone();
            let show_install_cli = show_install_cli.clone();
            spawn_local(async move {
                let outcome = bridge.install_cli().await;
                let message = match outcome {
                    Ok(key) => {
                        // The command exists now (or already did): the
                        // offer has done its job and goes away.
                        show_install_cli.set(false);
                        localizer.lookup(&key)
                    }
                    Err(detail) => {
                        format!("{} {detail}", localizer.lookup("install-cli-failed"))
                    }
                };
                result.set(message);
            });
        })
    };

    // ---- menu actions (ADR-0017) ------------------------------------
    // Set the theme everywhere it lives: the render (state + attribute
    // effect above) and the persistence layer, the native store in the
    // desktop shell, localStorage in the browser.
    let on_set_theme = {
        let theme = theme.clone();
        Callback::from(move |name: String| {
            if is_theme_choice(&name) {
                if let Some(store) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    let _ = store.set_item("epher-theme", &name);
                }
                bridge.save_theme(&name);
                theme.set(name);
            }
        })
    };

    // Result rendering (ADR-0043): exact fractions, the notation, and
    // thousands separators. Applied to the live session so every later
    // submit formats accordingly, and persisted like the theme.
    let on_set_display = {
        let display_prefs = display_prefs.clone();
        let session_live = session_live.clone();
        Callback::from(move |prefs: DisplayPrefs| {
            display_prefs.set(prefs);
            session_live.borrow_mut().set_display(prefs);
            if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                let _ =
                    store.set_item("epher-exact", if prefs.exact_fractions { "1" } else { "0" });
                let _ = store.set_item("epher-format", prefs.notation.setting_name());
                let _ =
                    store.set_item("epher-separators", if prefs.separators { "1" } else { "0" });
            }
            bridge.save_exact(prefs.exact_fractions);
            bridge.save_format(prefs.notation.setting_name());
            bridge.save_separators(prefs.separators);
        })
    };

    // Set the UI language: re-resolve the localizer and persist it.
    let on_set_language = {
        let localizer = localizer.clone();
        let session_live = session_live.clone();
        Callback::from(move |code: String| {
            if epher_i18n::SUPPORTED_LOCALES.contains(&code.as_str()) {
                localizer.set(Localizer::resolve(Some(&code), &[]));
                // The renderer mirrors the Localizer, so later errors
                // speak the new language without a reload (ADR-0098).
                install_error_renderer(&mut session_live.borrow_mut(), &localizer);
                if let Some(store) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    let _ = store.set_item("epher-language", &code);
                }
                bridge.save_language(&code);
            }
        })
    };

    // Graph pane options (ADR-0019 → ADR-0020): the points-of-interest
    // list, the highlighted points on the plot, and the curve line width,
    // persisted like the theme.
    let on_set_poi_list = {
        let poi_list = poi_list.clone();
        Callback::from(move |on: bool| {
            if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                let _ = store.set_item("epher-poi-list", if on { "1" } else { "0" });
            }
            poi_list.set(on);
        })
    };
    let on_set_poi_markers = {
        let poi_markers = poi_markers.clone();
        Callback::from(move |on: bool| {
            if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                let _ = store.set_item("epher-poi-markers", if on { "1" } else { "0" });
            }
            poi_markers.set(on);
        })
    };
    // The line-width sliders (ADR-0020, ADR-0035 amendment, ADR-0055):
    // one slider per graph kind, 2D 0–4 step 0.1, 3D 0–0.4 step 0.05
    // (default 0.2), and only the kind in view is shown, so the range
    // always matches the plot the user is adjusting. Each kind remembers
    // its own width under its own key (the legacy shared key still seeds
    // both), and each kind's plot renders with its own value. Persisted
    // like the POI toggles, clamped to the slider's range so a stale
    // stored value cannot re-enter.
    let on_set_line_width = {
        let width_2d = width_2d.clone();
        let width_3d = width_3d.clone();
        let surface3d_cell = surface3d_cell.clone();
        Callback::from(move |w: f64| {
            let persist = |key: &str, v: f64| {
                if let Some(store) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    let _ = store.set_item(key, &format!("{v}"));
                }
            };
            if *surface3d_cell.borrow() {
                let w = w.clamp(0.0, 0.4);
                persist("epher-line-width-3d", w);
                width_3d.set(w);
            } else {
                let w = w.clamp(0.0, 4.0);
                persist("epher-line-width-2d", w);
                width_2d.set(w);
            }
        })
    };

    // Crossing the 880px breakpoint re-clamps the width to the new
    // slider range (ADR-0031): the slider element's value is always
    // current, and the setter clamps to whatever layout the window is
    // in now. The `is_mobile` state flips the slider's placement.
    {
        let is_mobile = is_mobile.clone();
        let on_set_line_width = on_set_line_width.clone();
        use_effect(move || {
            let window = web_sys::window().expect("window");
            let listener = gloo_events::EventListener::new(&window, "resize", move |_| {
                is_mobile.set(mobile_layout());
                if let Some(el) = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.query_selector(".graph-width-slider").ok().flatten())
                    .and_then(|el| el.dyn_into::<web_sys::HtmlInputElement>().ok())
                {
                    // The flip may have changed the kind's range (ADR-0035
                    // mobile 0-0.2 vs ADR-0055 desktop 0-0.4); keep the
                    // remembered value inside the slider now in view.
                    if let Ok(w) = el.value().parse::<f64>() {
                        if let (Ok(lo), Ok(hi)) = (el.min().parse::<f64>(), el.max().parse::<f64>())
                        {
                            on_set_line_width.emit(w.clamp(lo, hi));
                        }
                    }
                }
            });
            move || drop(listener)
        });
    }

    // File → Open script (ADR-0025, ADR-0031): on the PWA the browser's
    // own open picker (File System Access API) runs when available, the
    // device's file explorer, straight from the menu tap. Browsers
    // without it, and the desktop shell, fall back to the hidden input's
    // picker, and a picker failure falls back the same way.
    let on_open_script = {
        let file_ref = file_ref.clone();
        let input = input.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        Callback::from(move |_| {
            if !matches!(bridge, Bridge::Tauri) && browser_open_picker().is_some() {
                let file_ref = file_ref.clone();
                let input = input.clone();
                let result = result.clone();
                let localizer = localizer.clone();
                spawn_local(async move {
                    match browser_open_dialog().await {
                        OpenOutcome::File(file) => {
                            if let Some(text) = open_file_text(file).await {
                                input.set(text);
                                result.set(localizer.lookup("menu-loaded"));
                            }
                        }
                        OpenOutcome::Cancelled => {}
                        OpenOutcome::Failed => {
                            if let Some(el) = file_ref.cast::<web_sys::HtmlInputElement>() {
                                el.click();
                            }
                        }
                    }
                });
            } else if let Some(el) = file_ref.cast::<web_sys::HtmlInputElement>() {
                el.click();
            }
        })
    };
    let on_script_chosen = {
        let input = input.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        Callback::from(move |e: Event| {
            let target = e.target_unchecked_into::<web_sys::HtmlInputElement>();
            let Some(files) = target.files() else {
                return;
            };
            let Some(file) = files.item(0) else {
                return;
            };
            let input = input.clone();
            let result = result.clone();
            let localizer = localizer.clone();
            spawn_local(async move {
                if let Ok(text) = wasm_bindgen_futures::JsFuture::from(file.text())
                    .await
                    .and_then(|v| {
                        v.as_string()
                            .ok_or(())
                            .map_err(|()| wasm_bindgen::JsValue::NULL)
                    })
                {
                    input.set(text);
                    result.set(localizer.lookup("menu-loaded"));
                }
            });
            // Allow picking the same file twice in a row.
            target.set_value("");
        })
    };

    // File → Open history (ADR-0025): the hidden input's picker; the
    // chosen file's lines REPLACE the history section, the current
    // history clears first, then each non-empty line is recorded, and
    // the new history persists through the same store save every submit
    // uses. Nothing executes: the lines display exactly as saved.

    // File → Save script: a Blob download of the entry field's script,
    // the thing a user may want on disk.
    let on_save_script = {
        let input = input.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            let text = (*input).clone();
            if !text.trim().is_empty() {
                save_with_dialog(
                    bridge,
                    "epher-script.epher",
                    text,
                    &result,
                    &localizer,
                    &menu_open,
                );
            } else {
                result.set(localizer.lookup("save-empty"));
                menu_open.set(None);
            }
        })
    };

    // Edit → Cut/Copy/Paste: the platform clipboard. Copy takes the last
    // result (or the entry when nothing ran yet); Cut moves the entry to
    // the clipboard; Paste reads the clipboard into the entry at the
    // cursor. When the browser withholds read access, say so, Ctrl+V
    // still works directly in the field.
    let on_copy = {
        let result = result.clone();
        let input = input.clone();
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            let text = if (*result).is_empty() {
                (*input).clone()
            } else {
                (*result).clone()
            };
            if let Some(clipboard) = web_sys::window().map(|w| w.navigator().clipboard()) {
                spawn_local(async move {
                    let _ = wasm_bindgen_futures::JsFuture::from(clipboard.write_text(&text)).await;
                });
            }
            menu_open.set(None);
        })
    };

    let on_cut = {
        let result = result.clone();
        let input = input.clone();
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            let text = (*input).clone();
            if !text.is_empty() {
                if let Some(clipboard) = web_sys::window().map(|w| w.navigator().clipboard()) {
                    let text_for_clip = text.clone();
                    spawn_local(async move {
                        let _ = wasm_bindgen_futures::JsFuture::from(
                            clipboard.write_text(&text_for_clip),
                        )
                        .await;
                    });
                }
                input.set(String::new());
            }
            let _ = result; // cut stays quiet: the emptied field is the feedback
            menu_open.set(None);
        })
    };

    let on_paste = {
        let input = input.clone();
        let input_ref = input_ref.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            let Some(clipboard) = web_sys::window().map(|w| w.navigator().clipboard()) else {
                return;
            };
            let input = input.clone();
            let input_ref = input_ref.clone();
            let result = result.clone();
            let localizer = localizer.clone();
            let menu_open = menu_open.clone();
            spawn_local(async move {
                match wasm_bindgen_futures::JsFuture::from(clipboard.read_text()).await {
                    Ok(v) => {
                        if let Some(text) = v.as_string() {
                            // Insert at the cursor, exactly like a keypad
                            // token: replace the selection if there is one.
                            if let Some(ta) = input_ref.cast::<web_sys::HtmlTextAreaElement>() {
                                let start = ta.selection_start().unwrap_or_default().unwrap_or(0);
                                let end = ta.selection_end().unwrap_or_default().unwrap_or(0);
                                let value = ta.value();
                                let start = (start as usize).min(value.len());
                                let end = (end as usize).max(start).min(value.len());
                                let mut spliced = String::with_capacity(value.len() + text.len());
                                spliced.push_str(&value[..start]);
                                spliced.push_str(&text);
                                spliced.push_str(&value[end..]);
                                ta.set_value(&spliced);
                                let _ = ta.focus();
                                input.set(spliced);
                            } else {
                                input.set(format!("{}{text}", *input));
                            }
                        }
                    }
                    Err(_) => result.set(localizer.lookup("paste-blocked")),
                }
                menu_open.set(None);
            });
        })
    };

    // The open suggestion list (ADR-0042), kept in step with the entry by
    // on_input and driven from on_keydown.
    let autocomplete = use_state(|| None::<AutocompleteState>);

    let on_input = {
        let input = input.clone();
        let autocomplete = autocomplete.clone();
        let session_live = session_live.clone();
        let localizer = localizer.clone();
        let recall = recall.clone();
        Callback::from(move |e: InputEvent| {
            let target = e.target_unchecked_into::<HtmlTextAreaElement>();
            let value = target.value();
            input.set(value.clone());
            // Any typed change ends the history walk (ADR-0093), so the
            // arrows are the caret's again and the list's highlight goes.
            recall.set(None);
            let caret = target.selection_start().ok().flatten().unwrap_or(0) as usize;
            let next = {
                let session = session_live.borrow();
                suggestions_for(&value, caret, &session, &localizer)
            }
            .map(|(word_start, items)| AutocompleteState {
                word_start,
                caret,
                items,
                selected: 0,
            });
            autocomplete.set(next);
        })
    };

    // Enter submits (the textarea's own Enter would insert a newline);
    // Shift+Enter inserts a newline so multi-line scripts can be composed
    // by hand. Submitting goes through the form so the `=` button and the
    // keyboard share one path. When the suggestion list is open (ADR-0042)
    // the arrows and Tab navigate/accept it first, and Enter accepts the
    // highlighted suggestion instead of submitting. F1 shows the function
    // help for the word under the cursor in the hint bar, and an operator
    // typed into an empty entry auto-inserts `ans` (ADR-0042). The history
    // walk (ADR-0093) takes Up/Down on an empty entry: Down recalls the
    // newest line, the arrows then walk the list.
    let on_keydown = {
        let form_ref = form_ref.clone();
        let input = input.clone();
        let input_ref = input_ref.clone();
        let autocomplete = autocomplete.clone();
        let key_hint_bar = key_hint_bar.clone();
        let localizer = localizer.clone();
        let session_live = session_live.clone();
        let recall = recall.clone();
        let cursor_cell = cursor_cell.clone();
        Callback::from(move |e: web_sys::KeyboardEvent| {
            let key = e.key();
            if key == "F1" && !e.ctrl_key() && !e.alt_key() && !e.meta_key() {
                e.prevent_default();
                let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() else {
                    return;
                };
                let value = ta.value();
                let caret =
                    (ta.selection_start().ok().flatten().unwrap_or(0) as usize).min(value.len());
                match word_at(&value, caret) {
                    Some((_, word)) => {
                        let hint_key = format!("key-hint-{word}");
                        let hint = localizer.lookup(&hint_key);
                        if hint == hint_key {
                            key_hint_bar.set(localizer.lookup("help-no-description"));
                        } else {
                            key_hint_bar.set(format!("{word}: {hint}"));
                        }
                    }
                    None => key_hint_bar.set(localizer.lookup("help-no-description")),
                }
                return;
            }
            let value = (*input).clone();
            // auto-ans (ADR-0042): an operator typed into an empty entry
            // continues from the previous answer.
            if value.is_empty()
                && key.chars().count() == 1
                && wants_auto_ans(&key)
                && !e.ctrl_key()
                && !e.alt_key()
                && !e.meta_key()
            {
                e.prevent_default();
                let spliced = format!("ans{key}");
                input.set(spliced.clone());
                if let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() {
                    ta.set_value(&spliced);
                    ta.set_selection_start(Some(4)).ok();
                    ta.set_selection_end(Some(4)).ok();
                }
                return;
            }
            // the suggestion list steers the keys while it is open
            let mut fall_through_to_submit = false;
            if let Some(ac) = (*autocomplete).clone() {
                match key.as_str() {
                    "ArrowDown" if !e.shift_key() => {
                        e.prevent_default();
                        let n = ac.items.len().max(1);
                        autocomplete.set(Some(AutocompleteState {
                            selected: (ac.selected + 1) % n,
                            ..ac.clone()
                        }));
                    }
                    "ArrowUp" if !e.shift_key() => {
                        e.prevent_default();
                        let n = ac.items.len().max(1);
                        autocomplete.set(Some(AutocompleteState {
                            selected: (ac.selected + n - 1) % n,
                            ..ac.clone()
                        }));
                    }
                    "Tab" if !e.shift_key() => {
                        e.prevent_default();
                        // A unit word (ADR-0046) never completes: `5 m`
                        // is five metres, not a prefix of `m_P(`.
                        let word = &value[ac.word_start.min(value.len())..];
                        if epher_core::is_unit_token(word) {
                            autocomplete.set(None);
                        } else {
                            accept_suggestion(&ac, ac.selected, &input, &input_ref, &autocomplete);
                        }
                    }
                    "Enter" if !e.shift_key() && !e.is_composing() => {
                        // Enter accepts the highlighted suggestion when that
                        // changes the entry (functions gain their paren); a
                        // fully typed constant accepts as a no-op, so Enter
                        // falls through and evaluates - typing `pi` and
                        // pressing Enter must not feel like a dead key.
                        // A unit word evaluates instead of completing
                        // (ADR-0046): `5 m + 3 m` stays `5 m + 3 m`.
                        let word = &value[ac.word_start.min(value.len())..];
                        if epher_core::is_unit_token(word) {
                            autocomplete.set(None);
                            fall_through_to_submit = true;
                            e.prevent_default();
                        } else {
                            let changes = ac
                                .items
                                .get(ac.selected)
                                .map(|item| apply_suggestion(&value, &ac, item).0 != value)
                                .unwrap_or(false);
                            e.prevent_default();
                            if changes {
                                accept_suggestion(
                                    &ac,
                                    ac.selected,
                                    &input,
                                    &input_ref,
                                    &autocomplete,
                                );
                            } else {
                                autocomplete.set(None);
                                fall_through_to_submit = true;
                            }
                        }
                    }
                    "Escape" => {
                        autocomplete.set(None);
                    }
                    _ => {}
                }
                if matches!(
                    key.as_str(),
                    "Tab" | "Enter" | "ArrowDown" | "ArrowUp" | "Escape"
                ) && !fall_through_to_submit
                {
                    return;
                }
            }
            // The history walk (ADR-0093): on an empty entry, Down recalls
            // the newest line and the arrows then walk the list, Down older
            // and Up newer, the way the list renders (newest on top). The
            // walk outlives the first recall: while the entry still shows
            // the recalled text, Up/Down keep walking and the list keeps
            // its highlight; any edit ends it (the text no longer matches).
            // Shift+arrows keep the textarea's selection, and an IME's own
            // arrow use (candidate lists) is left alone. While the walk is
            // active the arrows are the list's even when there is nothing
            // to step to, so the caret never slips a line inside a recalled
            // multi-line script.
            if matches!(key.as_str(), "ArrowDown" | "ArrowUp")
                && !e.shift_key()
                && !e.ctrl_key()
                && !e.alt_key()
                && !e.meta_key()
                && !e.is_composing()
                && (value.is_empty() || recalled_row(&recall, &value).is_some())
            {
                let walking = recalled_row(&recall, &value).is_some();
                let dir = if key == "ArrowDown" { 1isize } else { -1 };
                let (step, text) = {
                    let session = session_live.borrow();
                    let history = session.history();
                    match epher_shell::history_step(
                        history.len(),
                        recalled_row(&recall, &value),
                        dir,
                    ) {
                        epher_shell::HistoryStep::Row(row) => {
                            let entry = &history[history.len() - 1 - row];
                            (epher_shell::HistoryStep::Row(row), Some(entry.expr.clone()))
                        }
                        epher_shell::HistoryStep::Leave => {
                            (epher_shell::HistoryStep::Leave, Some(String::new()))
                        }
                        epher_shell::HistoryStep::Stay => (epher_shell::HistoryStep::Stay, None),
                    }
                };
                match (step, text) {
                    (epher_shell::HistoryStep::Stay, _) if !walking => {}
                    (epher_shell::HistoryStep::Stay, _) => e.prevent_default(),
                    (_, Some(text)) => {
                        e.prevent_default();
                        let n = text.chars().count();
                        input.set(text.clone());
                        *cursor_cell.borrow_mut() = (n, n);
                        if let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() {
                            ta.set_value(&text);
                            ta.set_selection_start(Some(n as u32)).ok();
                            ta.set_selection_end(Some(n as u32)).ok();
                        }
                        recall.set(match step {
                            epher_shell::HistoryStep::Row(row) => Some((row, text)),
                            _ => None,
                        });
                    }
                    (_, None) => {}
                }
                return;
            }
            if key == "Enter" && !e.shift_key() && !e.is_composing() {
                e.prevent_default();
                if let Some(form) = form_ref.cast::<web_sys::HtmlFormElement>() {
                    let _ = form.request_submit();
                }
            }
        })
    };

    // Pane switching (ADR-0016): mobile swipes horizontally between the
    // calculator and the graph; these buttons are the non-swipe spelling.
    // A button press is the user's own move, named and asked for, so it
    // stays the instant jump it always was (also the reduced-motion
    // spelling, WCAG 2.3.3). Defined before on_submit so the submit path
    // can move the view to a freshly drawn graph.
    let scroll_pane = Callback::from(|id: &'static str| {
        let Some(panes) = strip() else {
            return;
        };
        let Some(target) = pane_offset(&panes, id) else {
            return;
        };
        end_slide(&panes);
        panes.set_scroll_left(target);
    });
    // The automatic slide (ADR-0029, ADR-0035): the app itself moves the
    // view, to a plot it just drew, to a long answer, back to the
    // calculator after a clear. The user did not ask for a pane by name,
    // so the move has to show what happened: the strip slides for a
    // quarter of a second (ADR-0035 amendment), one pane visibly moving
    // aside for its neighbour, where the instant jump read as a page
    // swap. Under reduced motion it stays the instant jump (WCAG 2.3.3).
    let slide_pane = Callback::from(|id: &'static str| {
        let Some(panes) = strip() else {
            return;
        };
        let Some(target) = pane_offset(&panes, id) else {
            return;
        };
        let from = panes.scroll_left();
        // Supersede a running slide first: none of its frames may move
        // the strip after this one.
        end_slide(&panes);
        if from == target || prefers_reduced() {
            panes.set_scroll_left(target);
            return;
        }
        let _ = panes.class_list().add_1("sliding");
        let generation = SLIDE.with(|s| s.get());
        let start = js_sys::Date::now();
        // The frame closure re-arms itself while the slide runs, so it
        // holds its own handle in this cell and drops it when the slide
        // is over (or superseded), leaving nothing behind.
        let frame: SlideFrame = Rc::new(RefCell::new(None));
        {
            let cell = frame.clone();
            *frame.borrow_mut() = Some(Closure::wrap(Box::new(move || {
                let elapsed = js_sys::Date::now() - start;
                // Superseded (a newer slide, a touch, a button press) or
                // finished: either way this is the frame's last tick.
                let over = SLIDE.with(|s| s.get()) != generation;
                if over {
                    cell.borrow_mut().take();
                    return;
                }
                if elapsed >= AUTO_SLIDE_MS {
                    panes.set_scroll_left(target);
                    end_slide(&panes);
                    cell.borrow_mut().take();
                    return;
                }
                panes.set_scroll_left(auto_slide_offset(from, target, elapsed));
                if let Some(w) = web_sys::window() {
                    if let Some(f) = cell.borrow().as_ref() {
                        let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
                    }
                }
            }) as Box<dyn Fn()>));
        }
        if let Some(w) = web_sys::window() {
            if let Some(f) = frame.borrow().as_ref() {
                let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
            }
        }
    });
    let on_submit = {
        let session = session.clone();
        let session_live = session_live.clone();
        let input = input.clone();
        let recall = recall.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        let theme = theme.clone();
        let graph = graph.clone();
        let pois = pois.clone();
        let trace = trace.clone();
        let hidden = hidden.clone();
        let hidden_surfaces = hidden_surfaces.clone();
        let hidden_curves3d = hidden_curves3d.clone();
        let live = live.clone();
        let surface = surface.clone();
        let curve3ds = curve3ds.clone();
        let solar_handle = solar.clone();
        let solar_source_handle = solar_source.clone();
        let view = view.clone();
        let surface3d_cell = surface3d_cell.clone();
        let slide_pane = slide_pane.clone();
        let input_ref = input_ref.clone();
        let view_h = view_h.clone();
        let view_v = view_v.clone();
        let view_h_cell = view_h_cell.clone();
        let view_v_cell = view_v_cell.clone();
        let view_z_cell = view_z_cell.clone();
        let view_z = view_z.clone();
        let spin_phase = spin_phase.clone();
        let spin_phase_cell = spin_phase_cell.clone();
        let view2d = view2d.clone();
        let view2d_cell = view2d_cell.clone();
        let solar_hidden = solar_hidden.clone();
        let solar_band = solar_band.clone();
        let solar_anchors = solar_anchors.clone();
        let data = data.clone();
        let view_cell = view_cell.clone();
        let history_box_ref = history_box_ref.clone();
        let slide_pane_for_submit = slide_pane.clone();
        let armed = armed_destructive.clone();
        let armed_tick = armed_tick.clone();
        let guard_clear_history = guard_clear_history.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            // A submitted entry may be several lines (pasted from the
            // guide, or composed with Shift+Enter). Each line runs in
            // order against one session snapshot, script semantics, like
            // the REPL and piped mode. Yew state handles do not expose
            // writes made earlier in the same callback, so the loop works
            // on locals and the states are published once, after the loop.
            let mut s = session_live.borrow().clone();
            let mut curves = (*graph).clone();
            let mut surfaces = (*surface).clone();
            let mut curve3ds_local = (*curve3ds).clone();
            let mut solar = (*solar_handle).clone();
            let mut solar_source = (*solar_source_handle).clone();
            let mut data_local = (*data).clone();
            // Mobile: a submit that empties the graph pane slides the
            // view back to the calculator (ADR-0035), the mirror of the
            // draw slide. Tracked before the loop so only a pane that
            // HAD content moves.
            let had_graph = !curves.is_empty()
                || !surfaces.is_empty()
                || !curve3ds_local.is_empty()
                || solar.is_some()
                || data.is_some();
            // Statements join with newlines or `;`, the same separator
            // (ADR-0001). Each piece dispatches in order, exactly as if
            // typed one by one, but the history keeps the script the way
            // the user entered it: a single-line submission is one entry
            // per line (semicolons intact, last answer appended), and a
            // multi-line submission is ONE entry carrying the whole
            // script verbatim (ADR-0027 amendment); the pieces below
            // must not record their own lines then.
            let raw = (*input).clone();
            let multiline = raw
                .split('\n')
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .count()
                > 1;
            let script_verbatim = raw
                .split('\n')
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            // Every answer the submitted script produced, in order, one
            // per line (ADR-0052): the result area shows the whole
            // transcript, not only the final value. Plots and commands
            // set their own message and are not evaluations.
            let mut script_outputs: Vec<String> = Vec::new();
            let mut last_was_eval = false;
            // The environment a plot in this submit was drawn in (set by
            // the graph/graph3d/solar arms below): stored on the pane so
            // re-samples survive the script scope closing.
            let mut drew_env: Option<Env> = None;
            // `;` and newlines separate statements only where the
            // tokenizer sees them: inside a string literal or a comment
            // they are text, and inside a block comment a newline is
            // comment text. The whole submission splits at once, so a
            // pasted script parses exactly like a script file: the
            // spanning block-comment banner is one comment, not a
            // screenful of phantom parse errors (the per-line split this
            // replaces also bit on semicolons in strings; epher-shell
            // split_statements mirrors the tokenizer).
            let pieces = epher_shell::split_statements(&raw);
            let single = pieces.len() == 1;
            let line = raw.trim().to_string();
            // The output of the last evaluation, for the combined
            // history entry of a multi-statement script.
            let mut last_eval_output: Option<String> = None;
            // A guard line (typed `clear history` / `reset`) publishes
            // its own session state and persistence (ADR-0094
            // amendment); the epilogue must not republish the pre-loop
            // snapshot over it.
            let mut guard_published = false;
            // A multi-piece submission is a script scope (ADR-0012
            // amendment): its definitions are its own, so re-running a
            // guide example never collides with what earlier scripts
            // left behind; only `ans` and `share`d names cross back.
            if !single || multiline {
                s.begin_script();
            }
            for piece in &pieces {
                let piece = piece.trim();
                last_eval_output = None;
                last_was_eval = false;

                // A submitted piece that is not the armed gesture is the
                // interaction that cancels it (ADR-0094 amendment): the
                // armed gesture's own command reaches its branch below
                // with the arm intact and guard_outcome decides; every
                // other piece - an evaluation or another command - just
                // disarms. Composition stays exempt (the keydown rule),
                // so the confirming submit arrives armed.
                let armed_gesture = *armed.borrow();
                let submitting = classify(piece).as_ref().and_then(line_gesture);
                if armed_gesture.is_some() && submitting != armed_gesture {
                    set_armed(&armed, &armed_tick, None);
                }

                // The keypad's command keys (ADR-0038): `clear` empties
                // the plot like the Clear graph button; `history`
                // focuses the history list. Both previously fell
                // through to the evaluator and errored as unknown
                // names.
                if piece == "clear" {
                    curves.clear();
                    pois.set(Vec::new());
                    surfaces.clear();
                    curve3ds_local.clear();
                    solar = None;
                    solar_source = None;
                    solar_hidden.set(Vec::new());
                    solar_band.set(epher_core::astro::SolarBand::All);
                    (*solar_anchors).borrow_mut().clear();
                    hidden_surfaces.set(Vec::new());
                    hidden_curves3d.set(Vec::new());
                    view_h.set(0.0);
                    view_v.set(0.0);
                    *view_z_cell.borrow_mut() = 0.0;
                    view_z.set(0.0);
                    spin_phase.set((0.0, 0.0));
                    *spin_phase_cell.borrow_mut() = (0.0, 0.0);
                    *view2d_cell.borrow_mut() = None;
                    view2d.set(None);
                    result.set(String::new());
                    continue;
                }
                if piece == "history" {
                    if let Some(el) = history_box_ref.cast::<web_sys::HtmlElement>() {
                        let _ = el.focus();
                    }
                    if mobile_layout() {
                        slide_pane_for_submit.emit("calc-pane");
                    }
                    continue;
                }

                // Graphing (ADR-0006/0014: the core samples, the frontend renders).
                // Each `graph` line overlays one more curve; the command
                // itself joins the history list like every submitted line.
                if let Some(source) = piece.strip_prefix("graph ") {
                    let source = source.trim();
                    if single && !multiline {
                        s.record(piece);
                    }
                    if source == "clear" {
                        curves.clear();
                        data_local = None;
                        pois.set(Vec::new());
                        *view2d_cell.borrow_mut() = None;
                        view2d.set(None);
                        continue;
                    }
                    // Data plots (ADR-0044): a scatter, histogram, or
                    // boxplot owns the pane like a solar scene does.
                    if epher_core::graph::is_data_plot_source(source) {
                        match sample_data_plot(source, s.env()) {
                            Ok(plot) => {
                                curves.clear();
                                pois.set(Vec::new());
                                surfaces.clear();
                                curve3ds_local.clear();
                                solar = None;
                                solar_source = None;
                                solar_hidden.set(Vec::new());
                                solar_band.set(epher_core::astro::SolarBand::All);
                                (*solar_anchors).borrow_mut().clear();
                                *view2d_cell.borrow_mut() = None;
                                view2d.set(None);
                                data_local = Some(plot);
                                result.set(String::new());
                                if mobile_layout() {
                                    slide_pane.emit("graph-pane");
                                }
                            }
                            Err(e) => result.set(error_line(&e, &localizer)),
                        }
                        continue;
                    }
                    match parse_graph_source(source).and_then(|spec| {
                        sample_spec(&spec, 120, s.env()).map(|samples| (spec, samples))
                    }) {
                        Ok((spec, samples)) => {
                            // The pane shows one kind at a time (ADR-0015
                            // amendment): drawing a curve clears any 3D
                            // surfaces and any solar scene, so the two
                            // never share the pane and each plot keeps its
                            // full size.
                            surfaces.clear();
                            curve3ds_local.clear();
                            data_local = None;
                            solar = None;
                            solar_source = None;
                            solar_hidden.set(Vec::new());
                            solar_band.set(epher_core::astro::SolarBand::All);
                            (*solar_anchors).borrow_mut().clear();
                            // A fresh plot re-fits the zoom window (ADR-0038).
                            *view2d_cell.borrow_mut() = None;
                            view2d.set(None);
                            curves.push(SampledCurve {
                                source: source.to_string(),
                                kind: spec.kind,
                                domain: spec.domain,
                                samples,
                                fill: spec.fill,
                            });
                            // The environment this curve was sampled in:
                            // the script scope closes before the session
                            // is published, and re-samples (zoom, reset,
                            // sliders, ticks) must still see its defs.
                            drew_env = Some(s.env().clone());
                            // Graphing prints nothing to the answer area
                            // (ADR-0027): the command joins the history
                            // list, and the plot itself is the result.
                            result.set(String::new());
                            // Mobile convenience: the graph pane is one
                            // horizontal slide away in the stacked-pane
                            // layout, a drawn plot slides the view
                            // across so the curve is visible immediately.
                            if mobile_layout() {
                                slide_pane.emit("graph-pane");
                                // Mobile keyboards stay open while the
                                // entry keeps focus; a drawn plot wants
                                // the screen. Drop the focus so the
                                // keyboard closes and the pane is ready
                                // for touch rotation.
                                if let Some(ta) = input_ref.cast::<web_sys::HtmlTextAreaElement>() {
                                    let _ = ta.blur();
                                }
                            }
                        }
                        Err(e) => result.set(error_line(&e, &localizer)),
                    }
                    continue;
                }

                // 3D surfaces (ADR-0015): z = f(x, y) over a square
                // domain, overlaid like curves. The command joins the
                // history list like every submitted line.
                if let Some(source) = piece.strip_prefix("graph3d ") {
                    let source = source.trim();
                    if single && !multiline {
                        s.record(piece);
                    }
                    if source == "clear" {
                        surfaces.clear();
                        curve3ds_local.clear();
                        hidden_surfaces.set(Vec::new());
                        hidden_curves3d.set(Vec::new());
                        view_h.set(0.0);
                        view_v.set(0.0);
                        *view_z_cell.borrow_mut() = 0.0;
                        view_z.set(0.0);
                        // The spin loop reads the live cells (not the
                        // states): stale non-zero cells here kept a
                        // fresh graph spinning with the sliders at 0
                        // (the ADR-0038 amendment's animation fix).
                        *view_h_cell.borrow_mut() = 0.0;
                        *view_v_cell.borrow_mut() = 0.0;
                        spin_phase.set((0.0, 0.0));
                        *spin_phase_cell.borrow_mut() = (0.0, 0.0);
                        continue;
                    }
                    // A `param` body is a space curve (ADR-0054);
                    // anything else is a surface.
                    if source.starts_with("param ") {
                        match epher_core::graph::sample_space_curve(source, 240, s.env()) {
                            Ok(fresh) => {
                                // The newest command owns the pane.
                                curves.clear();
                                surfaces.clear();
                                data_local = None;
                                solar = None;
                                solar_source = None;
                                solar_hidden.set(Vec::new());
                                solar_band.set(epher_core::astro::SolarBand::All);
                                (*solar_anchors).borrow_mut().clear();
                                *view2d_cell.borrow_mut() = None;
                                view2d.set(None);
                                if curve3ds_local.is_empty() {
                                    view_h.set(0.0);
                                    view_v.set(0.0);
                                    *view_z_cell.borrow_mut() = 0.0;
                                    view_z.set(0.0);
                                    spin_phase.set((0.0, 0.0));
                                    *spin_phase_cell.borrow_mut() = (0.0, 0.0);
                                }
                                curve3ds_local.push(fresh);
                                drew_env = Some(s.env().clone());
                                result.set(String::new());
                                if mobile_layout() {
                                    slide_pane.emit("graph-pane");
                                    if let Some(ta) =
                                        input_ref.cast::<web_sys::HtmlTextAreaElement>()
                                    {
                                        let _ = ta.blur();
                                    }
                                }
                            }
                            Err(e) => result.set(error_line(&e, &localizer)),
                        }
                        continue;
                    }
                    match epher_core::graph::sample_surface(source, 30, s.env()) {
                        Ok(fresh) => {
                            // The pane shows one kind at a time (ADR-0015
                            // amendment): drawing a surface clears any 2D
                            // curves, their points of interest, and any
                            // solar scene, the newest command owns the pane.
                            curves.clear();
                            curve3ds_local.clear();
                            data_local = None;
                            solar = None;
                            solar_source = None;
                            solar_hidden.set(Vec::new());
                            solar_band.set(epher_core::astro::SolarBand::All);
                            (*solar_anchors).borrow_mut().clear();
                            *view2d_cell.borrow_mut() = None;
                            view2d.set(None);
                            // A 3D graph drawn into an empty pane brings
                            // fresh fine-control sliders at their default
                            // 0 (ADR-0031); overlays keep the current pose.
                            if surfaces.is_empty() {
                                view_h.set(0.0);
                                view_v.set(0.0);
                                *view_z_cell.borrow_mut() = 0.0;
                                view_z.set(0.0);
                                spin_phase.set((0.0, 0.0));
                                *spin_phase_cell.borrow_mut() = (0.0, 0.0);
                            }
                            surfaces.push(fresh);
                            drew_env = Some(s.env().clone());
                            // Same as 2D: no answer echo, the surface is
                            // the result (ADR-0027).
                            result.set(String::new());
                            // Mobile convenience, as for 2D graphs: slide
                            // the view across to the freshly drawn pane.
                            if mobile_layout() {
                                slide_pane.emit("graph-pane");
                                if let Some(ta) = input_ref.cast::<web_sys::HtmlTextAreaElement>() {
                                    let _ = ta.blur();
                                }
                            }
                        }
                        Err(e) => result.set(error_line(&e, &localizer)),
                    }
                    continue;
                }

                // The solar system (ADR-0037): one scene at the
                // evaluated time expression, rendered as orbit
                // curves, trails, and positioned dots (the ADR-0015
                // amendment). The command joins the history list.
                if let Some(source) = piece.strip_prefix("solar3d ") {
                    let source = source.trim();
                    if single && !multiline {
                        s.record(piece);
                    }
                    if source == "clear" {
                        solar = None;
                        solar_source = None;
                        solar_hidden.set(Vec::new());
                        solar_band.set(epher_core::astro::SolarBand::All);
                        (*solar_anchors).borrow_mut().clear();
                        view_h.set(0.0);
                        view_v.set(0.0);
                        *view_z_cell.borrow_mut() = 0.0;
                        view_z.set(0.0);
                        // The spin loop reads the live cells (not the
                        // states): stale non-zero cells here kept a
                        // fresh graph spinning with the sliders at 0
                        // (the ADR-0038 amendment's animation fix).
                        *view_h_cell.borrow_mut() = 0.0;
                        *view_v_cell.borrow_mut() = 0.0;
                        spin_phase.set((0.0, 0.0));
                        *spin_phase_cell.borrow_mut() = (0.0, 0.0);
                        continue;
                    }
                    let jd = match epher_core::astro::eval_jd(source, s.env()) {
                        Ok(jd) => jd,
                        Err(e) => {
                            result.set(error_line(&e, &localizer));
                            continue;
                        }
                    };
                    match epher_core::astro::solar_scene(jd) {
                        Ok(scene) => {
                            // A fresh scene brings the fine controls
                            // to their defaults, like a fresh 3D graph:
                            // the camera starts above the ecliptic.
                            let home = scene.default_view();
                            // The pane shows one kind at a time.
                            curves.clear();
                            data_local = None;
                            surfaces.clear();
                            solar = Some(scene);
                            drew_env = Some(s.env().clone());
                            solar_source = Some(source.to_string());
                            solar_hidden.set(Vec::new());
                            solar_band.set(epher_core::astro::SolarBand::All);
                            (*solar_anchors).borrow_mut().clear();
                            view.set(home);
                            // The orbit cell follows the fresh pose,
                            // or the first drag would start from the
                            // stale default instead of this view.
                            *view_cell.borrow_mut() = home;
                            view_h.set(0.0);
                            view_v.set(0.0);
                            *view_z_cell.borrow_mut() = 0.0;
                            view_z.set(0.0);
                            // The spin loop reads the live cells: stale
                            // non-zero cells kept a fresh graph spinning
                            // with the sliders at 0 (ADR-0038 amendment).
                            *view_h_cell.borrow_mut() = 0.0;
                            *view_v_cell.borrow_mut() = 0.0;
                            spin_phase.set((0.0, 0.0));
                            *spin_phase_cell.borrow_mut() = (0.0, 0.0);
                            result.set(String::new());
                            if mobile_layout() {
                                slide_pane.emit("graph-pane");
                                if let Some(ta) = input_ref.cast::<web_sys::HtmlTextAreaElement>() {
                                    let _ = ta.blur();
                                }
                            }
                        }
                        Err(e) => result.set(error_line(&e, &localizer)),
                    }
                    continue;
                }

                // Shell commands (epher-shell policy): persist through the
                // bridge in the desktop shell; explain the web app's limits
                // otherwise.
                if let Some(cmd) = classify(&line) {
                    // A table is a computation: the command joins the
                    // history list like every submitted line (the graph
                    // precedent, ADR-0027), picking it loads the
                    // command, and re-running it regenerates the table.
                    // A multi-statement line records once at the tail,
                    // so only a single statement records here.
                    if matches!(cmd, epher_shell::Command::Table { .. }) && single && !multiline {
                        s.record(piece);
                    }
                    // `clear history` (ADR-0096), the typed spelling of the
                    // clear button: the same session mutation and the same
                    // persistence, handle for handle. The branch publishes
                    // the cleared state itself, the way `on_clear_history`
                    // does, and marks the submission guard-published so
                    // the epilogue below cannot republish the pre-loop
                    // snapshot over it; definitions, constants, and
                    // plotted curves stay untouched.
                    if matches!(cmd, epher_shell::Command::ClearHistory) {
                        guard_clear_history();
                        input.set(String::new());
                        recall.set(None);
                        guard_published = true;
                        continue;
                    }
                    // `reset` (ADR-0094 amendment): the same two-step
                    // guard. Until now the web never reset at all:
                    // prepare answers the success line and the session
                    // kept every definition. The perform arm is the
                    // session mutation and nothing else (ADR-0012
                    // amendment: not a store write).
                    if matches!(cmd, epher_shell::Command::Reset) {
                        let armed_now = *armed.borrow();
                        match guard_outcome(armed_now, DestructiveGesture::Reset) {
                            GuardOutcome::Arm => {
                                set_armed(&armed, &armed_tick, Some(DestructiveGesture::Reset))
                            }
                            GuardOutcome::Disarm => set_armed(&armed, &armed_tick, None),
                            GuardOutcome::Perform => {
                                set_armed(&armed, &armed_tick, None);
                                let mut s = (*session).clone();
                                s.reset();
                                // Both slots publish (see the clear's
                                // note): the state for the render, the
                                // live cell for the next submit.
                                session.set(s.clone());
                                *session_live.borrow_mut() = s;
                                result.set(localizer.lookup("reset-ok"));
                            }
                        }
                        input.set(String::new());
                        recall.set(None);
                        guard_published = true;
                        continue;
                    }
                    // `theme system` (issue #317): the shell's catalogue
                    // speaks light, dark and night only, so System never
                    // reaches prepare; the web layer owns it with the
                    // same apply-and-persist split the other themes use.
                    if matches!(&cmd, epher_shell::Command::Theme { name } if name == "system") {
                        bridge.save_theme("system");
                        theme.set("system".to_string());
                        if matches!(bridge, Bridge::Tauri) {
                            if let Some(store) =
                                web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                            {
                                let _ = store.set_item("epher-theme", "system");
                            }
                        }
                        result.set(localizer.lookup_args("theme-set", &[("name", "system")]));
                        input.set(String::new());
                        recall.set(None);
                        continue;
                    }
                    match bridge {
                        Bridge::Tauri => match prepare(&cmd, &s, &localizer) {
                            Ok(prepared) => {
                                match &prepared {
                                    epher_shell::Prepared::SaveFunction { name, source } => {
                                        bridge.save_function(name, source);
                                    }
                                    epher_shell::Prepared::SaveConstant { name, source } => {
                                        bridge.save_constant(name, source);
                                    }
                                    epher_shell::Prepared::SaveScript { name, source } => {
                                        bridge.save_script(name, source);
                                    }
                                    epher_shell::Prepared::Language { code } => {
                                        bridge.save_language(code);
                                        localizer.set(Localizer::resolve(Some(code), &[]));
                                        // The renderer mirrors the Localizer
                                        // on the session this submit is about
                                        // to publish (ADR-0098).
                                        install_error_renderer(&mut s, &localizer);
                                        if let Some(store) = web_sys::window()
                                            .and_then(|w| w.local_storage().ok().flatten())
                                        {
                                            let _ = store.set_item("epher-language", code);
                                        }
                                    }
                                    epher_shell::Prepared::Theme { name } => {
                                        bridge.save_theme(name);
                                        theme.set(name.clone());
                                        if let Some(store) = web_sys::window()
                                            .and_then(|w| w.local_storage().ok().flatten())
                                        {
                                            let _ = store.set_item("epher-theme", name);
                                        }
                                    }
                                    epher_shell::Prepared::Table { .. } => {}
                                }
                                result.set(message(&prepared, &localizer));
                            }
                            Err(msg) => result.set(msg),
                        },
                        Bridge::None => {
                            // Tables are pure computation; they work in the
                            // browser session just like an evaluation.
                            match &cmd {
                                epher_shell::Command::Table { .. } => {
                                    match prepare(&cmd, &s, &localizer) {
                                        Ok(prepared) => result.set(message(&prepared, &localizer)),
                                        Err(msg) => result.set(msg),
                                    }
                                }
                                // Themes apply for the session in the
                                // browser; the menu persists them properly.
                                epher_shell::Command::Theme { name } => {
                                    match prepare(&cmd, &s, &localizer) {
                                        Ok(prepared) => {
                                            result.set(message(&prepared, &localizer));
                                            theme.set(name.clone());
                                        }
                                        Err(msg) => result.set(msg),
                                    }
                                }
                                _ => result.set(localizer.lookup("web-session-only")),
                            }
                        }
                    }
                    // A table's result is a multi-line pane answer
                    // (ADR-0056): on mobile the result pane slides into
                    // view exactly like a long transcript, and the entry
                    // drops the focus so the keyboard closes (ADR-0035's
                    // slide contract).
                    if matches!(cmd, epher_shell::Command::Table { .. }) && mobile_layout() {
                        slide_pane_for_submit.emit("graph-pane");
                        if let Some(ta) = input_ref.cast::<web_sys::HtmlTextAreaElement>() {
                            let _ = ta.blur();
                        }
                    }
                    continue;
                }

                let out = if single && !multiline {
                    s.submit(piece)
                } else {
                    s.submit_quiet(piece)
                };
                last_was_eval = true;
                if !out.is_empty() {
                    script_outputs.push(out.clone());
                }
                last_eval_output = Some(out);
            }
            if !multiline && !single {
                // One history entry for the whole script: the line as
                // typed, semicolons intact, with the last answer
                // appended exactly as single statements record theirs
                // (`record_with_output` owns the spelling).
                match &last_eval_output {
                    Some(out) => s.record_with_output(&line, out),
                    None => s.record(&line),
                }
                // `save script` persists the whole script the user
                // entered, not just its last statement.
                s.set_last_line(&line);
            }
            if multiline {
                // One history entry for the whole multi-line script:
                // the script verbatim, no answer suffix (the lines above
                // recorded nothing), and `save script` persists the
                // script, not its last statement.
                s.record(&script_verbatim);
                s.set_last_line(&script_verbatim);
            }
            // The result area: every answer the script produced, in
            // order, joined with the private separator the renderer
            // turns into the same-line semicolon layout. A plot or
            // command finishing the script keeps its own message
            // (graphs print nothing, ADR-0027).
            if last_was_eval {
                let joined = script_outputs.join(&ANSWER_SEP.to_string());
                // A long result renders in the result pane (ADR-0056):
                // on mobile it slides into view, and the entry drops the
                // focus so the keyboard closes for it (ADR-0035's slide
                // contract, now for transcripts as well as plots).
                let to_pane = !answer_fits(&joined);
                result.set(joined);
                if to_pane && mobile_layout() {
                    slide_pane_for_submit.emit("graph-pane");
                    if let Some(ta) = input_ref.cast::<web_sys::HtmlTextAreaElement>() {
                        let _ = ta.blur();
                    }
                }
            }
            // Publish the loop's outcomes once: points of interest and the
            // slider set follow from the final curves and session.
            let found = analyze(&curves, s.env());
            let labels = poi_labels(&found, &localizer);
            // The scope closes before the session is published: what
            // crossed back is what the next submission (and the store
            // snapshot below) should carry.
            if !single || multiline {
                s.end_script();
            }
            {
                let mut l = (*live).borrow_mut();
                l.curves = curves.clone();
                l.trace = None;
                // Newest scope shadows earlier stored ones: this
                // submit's env keeps its defs, absorbs the stored ones
                // it lacks; a redefinition lands, stale extras linger
                // harmlessly (insert-only, nothing overwrites).
                if let Some(env) = drew_env {
                    l.draw_env = match l.draw_env.take() {
                        Some(stored) => {
                            let mut env = env;
                            env.absorb_defs(&stored);
                            Some(env)
                        }
                        None => Some(env),
                    };
                }
            }
            // Mobile (ADR-0035): once the graph pane has been cleared,
            // slide back to the calculator; there is nothing left to
            // look at over there. Computed before the moves below.
            let cleared = mobile_layout()
                && had_graph
                && curves.is_empty()
                && surfaces.is_empty()
                && curve3ds_local.is_empty()
                && solar.is_none();
            // A fresh plot: every legend checkbox returns to checked.
            hidden.set(vec![false; curves.len()]);
            hidden_surfaces.set(Vec::new());
            hidden_curves3d.set(Vec::new());
            graph.set(curves);
            data.set(data_local);
            surface.set(surfaces.clone());
            curve3ds.set(curve3ds_local.clone());
            solar_handle.set(solar);
            solar_source_handle.set(solar_source);
            *surface3d_cell.borrow_mut() =
                !surfaces.is_empty() || !curve3ds_local.is_empty() || solar_handle.is_some();
            pois.set(labels);
            trace.set(None);
            // A guard line published its own session state and live
            // cell (ADR-0094 amendment): republishing the pre-loop
            // snapshot here would resurrect exactly what the guard
            // removed.
            if !guard_published {
                session.set(s.clone());
                *session_live.borrow_mut() = s.clone();
                input.set(String::new());
                // The list grew: the walk, if any, is over.
                recall.set(None);
                if cleared {
                    slide_pane.emit("calc-pane");
                }
                // Desktop apps are killed, not exited: persist per line (ADR-0010).
                if bridge == Bridge::Tauri {
                    bridge.save_history(s.history());
                    // The shared session snapshot travels with it: `ans` and
                    // user assignments survive into the next frontend.
                    bridge.save_session_state(s.bindings());
                } else if let Some(store) =
                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                {
                    // The PWA's recent activity (ADR-0057): history, bindings,
                    // and the answer on screen, saved per line like the
                    // desktop store.
                    if let Some(json) = json_string(&s.history()) {
                        let _ = store.set_item("epher-history", &json);
                    }
                    if let Some(json) = json_string(&s.bindings()) {
                        let _ = store.set_item("epher-bindings", &json);
                    }
                }
            }
        })
    };

    // Sliders: adjusting a constant re-samples every curve against the new
    // environment and re-runs the analysis (ADR-0014).
    let on_slider = {
        let session = session.clone();
        let session_live = session_live.clone();
        let graph = graph.clone();
        let pois = pois.clone();
        let localizer = localizer.clone();
        let surface = surface.clone();
        let curve3ds = curve3ds.clone();
        let solar_handle = solar.clone();
        let solar_source_handle = solar_source.clone();
        let surface3d_cell = surface3d_cell.clone();
        let hidden = hidden.clone();
        let live = live.clone();
        Callback::from(move |(name, value): (String, f64)| {
            let mut s = session_live.borrow().clone();
            // Sliders re-sample against the pane's draw-time defs too: a
            // script-scoped function must not vanish on the first drag.
            let draw_env = (*live).borrow().draw_env.clone();
            let solar_source_now = (*solar_source_handle).clone();
            // The anonymous solar time knob (ADR-0109, #458) defines no
            // constant: it rebuilds the scene at the chosen instant
            // directly and leaves the session and history untouched.
            if apply_synthetic_solar_knob(
                &name,
                value,
                &s,
                draw_env.as_ref(),
                solar_source_now.as_deref(),
                &solar_handle,
            ) {
                return;
            }
            s.set_constant(
                name.clone(),
                Value::float(value),
                format!("const {name} = {value}"),
            );
            let env = sampling_env(&s, draw_env.as_ref());
            let mut curves = (*graph).clone();
            resample(&mut curves, &env);
            let mut surfaces = (*surface).clone();
            resample_surfaces(&mut surfaces, &env);
            let mut curve3ds_local = (*curve3ds).clone();
            resample_space_curves(&mut curve3ds_local, &env);
            let mut solar = (*solar_handle).clone();
            resample_solar(&mut solar, &solar_source_handle, &env);
            let found = analyze(&curves, s.env());
            session.set(s.clone());
            *session_live.borrow_mut() = s;
            hidden.set(vec![false; curves.len()]);
            graph.set(curves);
            surface.set(surfaces.clone());
            curve3ds.set(curve3ds_local.clone());
            solar_handle.set(solar);
            *surface3d_cell.borrow_mut() =
                !surfaces.is_empty() || !curve3ds_local.is_empty() || solar_handle.is_some();
            pois.set(poi_labels(&found, &localizer));
        })
    };

    // The playback tick: what the animation loop applies every step. It
    // is deliberately lighter than a slider drag; the loop runs at a
    // fixed cadence and must not fall behind on weak devices:
    //   - only curves/surfaces that reference the animated constant are
    //     re-sampled (the rest keep their samples),
    //   - the points-of-interest analysis runs at 2 Hz (every 4th tick),
    //     not per tick, the markers track the moving curve, but the
    //     bisection/golden-section work does not gate every frame,
    //   - the visibility checkboxes are never rewritten mid-playback.
    // No storage is touched: the shared store only sees user actions
    // (submit, play/pause, slider drags commit on release via submit;
    // the animation itself never persists).
    let on_tick = {
        let session = session.clone();
        let session_live = session_live.clone();
        let graph = graph.clone();
        let pois = pois.clone();
        let localizer = localizer.clone();
        let surface = surface.clone();
        let curve3ds = curve3ds.clone();
        let solar_handle = solar.clone();
        let solar_source_handle = solar_source.clone();
        let surface3d_cell = surface3d_cell.clone();
        let hidden = hidden.clone();
        let tick_no = tick_no.clone();
        let live = live.clone();
        Callback::from(move |(name, value): (String, f64)| {
            // Two steps: a borrow_mut must never be alive while the
            // increment reads (that panics and kills the loop task).
            let n = tick_no.borrow().wrapping_add(1);
            *tick_no.borrow_mut() = n;
            let mut s = session_live.borrow().clone();
            let draw_env = (*live).borrow().draw_env.clone();
            let solar_source_now = (*solar_source_handle).clone();
            // The anonymous solar time knob (ADR-0109, #458) replays
            // through the same loop and live_apply cell as the constant
            // knobs, but rebuilds the scene directly instead of
            // defining a constant: the session and history stay put.
            if apply_synthetic_solar_knob(
                &name,
                value,
                &s,
                draw_env.as_ref(),
                solar_source_now.as_deref(),
                &solar_handle,
            ) {
                return;
            }
            s.set_constant(
                name.clone(),
                Value::float(value),
                format!("const {name} = {value}"),
            );
            let env = sampling_env(&s, draw_env.as_ref());
            let mut curves = (*graph).clone();
            for c in curves.iter_mut() {
                if curve_references(c, &name) {
                    if let Ok(samples) = sample_spec(&curve_spec(c), 120, &env) {
                        // A re-sample that loses every point never wipes
                        // drawn samples (the same rule as the sliders).
                        if !samples.is_empty() || c.samples.is_empty() {
                            c.samples = samples;
                        }
                    }
                }
            }
            let mut surfaces = (*surface).clone();
            for sf in surfaces.iter_mut() {
                if surface_references(sf, &name) {
                    if let Ok(fresh) = epher_core::graph::sample_surface(&sf.source, 30, &env) {
                        *sf = fresh;
                    }
                }
            }
            // A space curve replays through the same constant animation.
            let mut curve3ds_local = (*curve3ds).clone();
            for c in curve3ds_local.iter_mut() {
                if space_curve_references(c, &name) {
                    if let Ok(fresh) = epher_core::graph::sample_space_curve(&c.source, 240, &env) {
                        *c = fresh;
                    }
                }
            }
            // The solar system replays through the same transport: the
            // scene rebuilds only when its time expression references the
            // animated constant (ADR-0037).
            let mut solar = (*solar_handle).clone();
            resample_solar(&mut solar, &solar_source_handle, &env);
            if n % 4 == 0 {
                let found = analyze(&curves, &env);
                pois.set(poi_labels(&found, &localizer));
            }
            session.set(s.clone());
            *session_live.borrow_mut() = s;
            if (*hidden).len() != curves.len() {
                hidden.set(vec![false; curves.len()]);
            }
            {
                let mut l = (*live).borrow_mut();
                l.curves = curves.clone();
            }
            graph.set(curves);
            surface.set(surfaces.clone());
            curve3ds.set(curve3ds_local.clone());
            solar_handle.set(solar);
            *surface3d_cell.borrow_mut() =
                !surfaces.is_empty() || !curve3ds_local.is_empty() || solar_handle.is_some();
        })
    };

    // The same playback logic, shared with the animation loop through a
    // live cell (Yew handles captured by the loop would go stale). The
    // cell is refreshed after every render.
    let live_apply = use_state(|| Rc::new(RefCell::new(None::<Rc<dyn Fn(String, f64)>>)));
    {
        let live_apply = live_apply.clone();
        let on_tick = on_tick.clone();
        use_effect(move || {
            let apply: Rc<dyn Fn(String, f64)> = Rc::new(move |name: String, value: f64| {
                on_tick.emit((name, value));
            });
            *live_apply.borrow_mut() = Some(apply);
            || {}
        });
    }

    let on_set_view = {
        let view_h = view_h.clone();
        let view_v = view_v.clone();
        let view_h_cell = view_h_cell.clone();
        let view_v_cell = view_v_cell.clone();
        let view_z_cell = view_z_cell.clone();
        let view_z = view_z.clone();
        Callback::from(move |(axis, v): (&'static str, f64)| {
            let v = v.clamp(-1.0, 1.0);
            match axis {
                "h" => {
                    *view_h_cell.borrow_mut() = v;
                    view_h.set(v);
                }
                "v" => {
                    *view_v_cell.borrow_mut() = v;
                    view_v.set(v);
                }
                _ => {
                    *view_z_cell.borrow_mut() = v;
                    view_z.set(v);
                }
            }
        })
    };

    // 3D orbit: drag or arrow keys rotate the view (ADR-0015). Each event
    // mutates the live cell first, so consecutive events accumulate on top
    // of each other; the state write only mirrors it for rendering.
    let on_orbit = {
        let view = view.clone();
        let view_cell = view_cell.clone();
        Callback::from(move |(dyaw, dpitch): (f64, f64)| {
            let v = *view_cell.borrow();
            let next = epher_core::graph::View3D {
                yaw: v.yaw + dyaw,
                pitch: (v.pitch + dpitch).clamp(-1.4, 1.4),
                camera: v.camera,
            };
            *view_cell.borrow_mut() = next;
            view.set(next);
        })
    };

    // Parameter animation (ADR-0015): the play button on a slider starts a
    // loop that steps the constant within the slider's bounds and re-runs
    // the same resample path as a drag. The loop talks to the live cell so
    // it never reads stale state; `play` mirrors it for rendering.
    {
        let play_cell = play_cell.clone();
        let live_apply = live_apply.clone();
        // The loop must be spawned once, not per render: use_effect (no
        // deps) re-runs after every render, so a bare use_effect here
        // would add a new loop on every tick, each tick re-rendering and
        // spawning another, playback would accelerate to a crash.
        use_effect_with((), move |_| {
            spawn_local(async move {
                // One step per 120 ms: a fresh constant's slider spans
                // ±10 (200 steps), so one full cycle takes 24 s, the
                // vendor norm for playback speed.
                // wasm32 has no std clock: the deadlines ride on
                // js_sys::Date::now() (like the spin loop below).
                let step = 120.0; // ms
                let mut next = js_sys::Date::now() + step;
                loop {
                    if (*play_cell).borrow().is_none() {
                        gloo_timers::future::sleep(std::time::Duration::from_millis(100)).await;
                        next = js_sys::Date::now() + step;
                        continue;
                    }
                    let Some(spec) = (*play_cell).borrow().clone() else {
                        continue;
                    };
                    let stepped = spec.ticked();
                    *play_cell.borrow_mut() = Some(stepped.clone());
                    if let Some(apply) = (*live_apply).borrow().as_ref() {
                        apply(stepped.name.clone(), stepped.value);
                    }
                    // Work first, then rest until the deadline: the
                    // period stays 120 ms whenever the tick fits inside
                    // it, and an overrunning tick never compounds (the
                    // next deadline is still one step away).
                    let now = js_sys::Date::now();
                    if now < next {
                        gloo_timers::future::sleep(std::time::Duration::from_millis(
                            (next - now) as u64,
                        ))
                        .await;
                    }
                    next += step;
                }
            });
            || {}
        });
    }
    // The spin loop (ADR-0032): one spawned task advances the phase while
    // either rotation slider is non-zero. Under reduced motion it skips
    // entirely; the sliders then keep their static-offset meaning.
    {
        let spin_phase = spin_phase.clone();
        let spin_phase_cell = spin_phase_cell.clone();
        let view_h_cell = view_h_cell.clone();
        let view_v_cell = view_v_cell.clone();
        use_effect_with((), move |_| {
            let reduce = prefers_reduced();
            spawn_local(async move {
                let mut last: Option<f64> = None;
                loop {
                    gloo_timers::future::sleep(std::time::Duration::from_millis(33)).await;
                    let h = *view_h_cell.borrow();
                    let v = *view_v_cell.borrow();
                    if reduce || (h == 0.0 && v == 0.0) {
                        last = None;
                        continue;
                    }
                    let now = js_sys::Date::now();
                    let dt = match last {
                        Some(t) => ((now - t) / 1000.0).min(0.1),
                        None => 0.033,
                    };
                    last = Some(now);
                    let mut phase = *spin_phase_cell.borrow();
                    phase.0 += h * dt * 1.05;
                    phase.1 += v * dt * 1.05;
                    *spin_phase_cell.borrow_mut() = phase;
                    spin_phase.set(phase);
                }
            });
            || {}
        });
    }
    let start_play = {
        let play = play.clone();
        let play_cell = play_cell.clone();
        let rendered_box = rendered_box.clone();
        let live_apply = live_apply.clone();
        let solar = solar.clone();
        let solar_hidden = solar_hidden.clone();
        let solar_band = solar_band.clone();
        let solar_anchors = solar_anchors.clone();
        Callback::from(move |(name, value): (String, f64)| {
            // The solar pane's time knob spans the sweep band's orbit
            // (ADR-0107): one pane kind owns the pane at a time, so a
            // solar scene on the pane means the knob the button belongs
            // to is the time knob.
            let solar_pane = solar.is_some();
            let reduce = web_sys::window()
                .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok())
                .flatten()
                .map(|m| m.matches())
                .unwrap_or(false);
            let (lo, hi) = if solar_pane {
                match solar.as_ref() {
                    Some(scene) => {
                        // Starting play is a structural change (#459,
                        // ADR-0109): the anchored knob window re-draws
                        // around the pressed instant, then freezes as
                        // this play's span. The sweep band picks the width.
                        (*solar_anchors).borrow_mut().clear();
                        solar_band_span(value, *solar_band, scene, &solar_hidden)
                    }
                    None => solar_slider_span(value),
                }
            } else {
                slider_span(value)
            };
            if reduce {
                // No looping playback under reduced motion: each press
                // steps the parameter once (WCAG 2.3.3). The step is a
                // twentieth of the span, not a bare 0.1 — over a
                // Julian Date, 0.1 is 2.4 hours and the planets do not
                // visibly move, so the press would look dead (ADR-0090).
                let mut next = value + (hi - lo) / 20.0;
                if next > hi {
                    next = lo;
                }
                if let Some(apply) = (*live_apply).borrow().as_ref() {
                    apply(name.clone(), next);
                }
                return;
            }
            let spec = PlaySpec {
                name,
                lo,
                hi,
                step: play_step(lo, hi),
                value,
                freeze: (*rendered_box).borrow().clone(),
            };
            play.set(Some(spec.clone()));
            *play_cell.borrow_mut() = Some(spec);
        })
    };
    let stop_play = {
        let play = play.clone();
        let play_cell = play_cell.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
            play.set(None);
            *play_cell.borrow_mut() = None;
        })
    };

    // Trace: pointer moves/taps find the nearest sampled point; arrow keys
    // step along the traced curve (up/down switch curves). These callbacks
    // are bound to the SVG once at mount, so they read the live cell.
    let on_trace = {
        let live = live.clone();
        let trace = trace.clone();
        let view2d_cell = view2d_cell.clone();
        Callback::from(move |(px, py): (f64, f64)| {
            let found = {
                let l = (*live).borrow();
                let geom = match *view2d_cell.borrow() {
                    Some((lo, hi)) => graph::geometry_in(&l.curves, lo, hi),
                    None => graph::geometry(&l.curves),
                };
                geom.and_then(|geom| graph::trace_nearest(&l.curves, &geom, px, py))
            };
            (*live).borrow_mut().trace = found;
            trace.set(found);
        })
    };
    let on_trace_leave = {
        let live = live.clone();
        let trace = trace.clone();
        Callback::from(move |()| {
            (*live).borrow_mut().trace = None;
            trace.set(None);
        })
    };
    let on_trace_key = {
        let live = live.clone();
        let trace = trace.clone();
        Callback::from(move |e: web_sys::KeyboardEvent| {
            let Some(current) = (*live).borrow().trace else {
                return;
            };
            let data = (*live).borrow().curves.clone();
            let Some(curve) = curve_at(&data, current.curve) else {
                return;
            };
            let last = curve.samples.len().saturating_sub(1);
            match e.key().as_str() {
                "ArrowRight" => {
                    if current.index < last {
                        let s = &curve.samples[current.index + 1];
                        let next = Some(graph::TracePoint {
                            index: current.index + 1,
                            x: s.x,
                            y: s.y,
                            ..current
                        });
                        (*live).borrow_mut().trace = next;
                        trace.set(next);
                    }
                    e.prevent_default();
                }
                "ArrowLeft" => {
                    if current.index > 0 {
                        let s = &curve.samples[current.index - 1];
                        let next = Some(graph::TracePoint {
                            index: current.index - 1,
                            x: s.x,
                            y: s.y,
                            ..current
                        });
                        (*live).borrow_mut().trace = next;
                        trace.set(next);
                    }
                    e.prevent_default();
                }
                "ArrowDown" if !data.is_empty() => {
                    let ci = (current.curve + 1) % data.len();
                    let c = &data[ci];
                    if let Some(s) = c.samples.get(current.index.min(last)) {
                        let next = Some(graph::TracePoint {
                            curve: ci,
                            index: current.index.min(last),
                            x: s.x,
                            y: s.y,
                        });
                        (*live).borrow_mut().trace = next;
                        trace.set(next);
                    }
                    e.prevent_default();
                }
                "ArrowUp" if !data.is_empty() => {
                    let ci = (current.curve + data.len() - 1) % data.len();
                    let c = &data[ci];
                    if let Some(s) = c.samples.get(current.index.min(last)) {
                        let next = Some(graph::TracePoint {
                            curve: ci,
                            index: current.index.min(last),
                            x: s.x,
                            y: s.y,
                        });
                        (*live).borrow_mut().trace = next;
                        trace.set(next);
                    }
                    e.prevent_default();
                }
                _ => {}
            }
        })
    };

    // Copy the plot as standalone SVG (the same string renderer the tests
    // exercise), with a localized outcome message. When the pane shows 2D
    // curves they win; a surface-only pane exports the 3D document at the
    // current orbit pose (ADR-0025: the pane controls serve both kinds of
    // graph).
    let on_copy_svg = {
        let curves = graph.clone();
        let data = data.clone();
        let pois = pois.clone();
        let hidden = hidden.clone();
        let hidden_surfaces = hidden_surfaces.clone();
        let hidden_curves3d = hidden_curves3d.clone();
        let trace = trace.clone();
        let poi_markers = poi_markers.clone();
        let width_2d = width_2d.clone();
        let width_3d = width_3d.clone();
        let surface = surface.clone();
        let curve3ds = curve3ds.clone();
        let solar = solar.clone();
        let view = view.clone();
        let view_h = view_h.clone();
        let view_v = view_v.clone();
        let view_z = view_z.clone();
        let spin_phase = spin_phase.clone();
        let view2d = view2d.clone();
        let solar_hidden = solar_hidden.clone();
        let theme = theme.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        Callback::from(move |_| {
            // The export shows what the pane shows (ADR-0015 amendment):
            // curves hidden by their legend checkboxes stay out of the
            // SVG, and so do their points of interest.
            let visible: Vec<(usize, epher_core::graph::SampledCurve)> = (*curves)
                .iter()
                .enumerate()
                .filter(|(i, _)| !(*hidden).get(*i).copied().unwrap_or(false))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let pois_visible: Vec<graph::Poi> = (*pois)
                .iter()
                .filter(|p| !(*hidden).get(p.curve).copied().unwrap_or(false))
                .cloned()
                .collect();
            // 3D scene elements hidden through their legends stay out of
            // the export too, each keeping its palette index (ADR-0055).
            let visible_curves3d: Vec<(usize, epher_core::graph::SpaceCurve)> = (*curve3ds)
                .iter()
                .enumerate()
                .filter(|(i, _)| !(*hidden_curves3d).contains(i))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let visible_surfaces3d: Vec<(usize, epher_core::graph::Surface)> = (*surface)
                .iter()
                .enumerate()
                .filter(|(i, _)| !(*hidden_surfaces).contains(i))
                .map(|(i, s)| (i, s.clone()))
                .collect();
            // The export wears the app theme's palette and carries the
            // pane's legend entries (ADR-0057): the picture answers to the
            // same colors, widths, zoom, and captions the pane shows.
            let palette = export_palette(effective_theme(&theme, system_prefers_light()));
            let view3d = effective_view(&view, *view_h, *view_v, *view_z, *spin_phase);
            let svg = if let Some(data) = (*data).as_ref() {
                // The data plot's zoom window clips the export, exactly
                // as the pane shows it (ADR-0055).
                let mut legend = vec![graph::LegendEntry {
                    color: graph::palette_curve(palette, 0).to_string(),
                    caption: data.source.trim().to_string(),
                }];
                if let Some(f) = data.fit {
                    legend[0].caption.push(' ');
                    legend[0].caption.push_str(&graph::fit_legend(&f));
                }
                graph::data_svg_styled(data, *view2d, *width_2d, palette, &legend)
            } else if !visible.is_empty() {
                let legend: Vec<graph::LegendEntry> = visible
                    .iter()
                    .map(|(i, c)| graph::LegendEntry {
                        color: graph::palette_curve(palette, *i).to_string(),
                        caption: graph::curve_caption(c),
                    })
                    .collect();
                graph::graph_svg_styled(
                    &visible,
                    &pois_visible,
                    *trace,
                    *poi_markers,
                    *width_2d,
                    palette,
                    &legend,
                )
            } else if let Some(scene) = (*solar).as_ref() {
                // The legend's unchecked bodies stay out of the export too,
                // through the same filtered scene the pane renders.
                let shown = filter_solar_scene(scene, &solar_hidden);
                let legend: Vec<graph::LegendEntry> = shown
                    .dots
                    .iter()
                    .map(|d| graph::LegendEntry {
                        color: epher_core::graph_svg::solar_color(d.body).to_string(),
                        caption: epher_core::astro::body_name(d.body).to_string(),
                    })
                    .collect();
                graph::solar3d_styled_in(&shown, scene, &view3d, *width_3d, palette, &legend)
                    .unwrap_or_default()
            } else if !visible_curves3d.is_empty() {
                let legend: Vec<graph::LegendEntry> = visible_curves3d
                    .iter()
                    .map(|(i, c)| graph::LegendEntry {
                        color: graph::palette_curve(palette, *i).to_string(),
                        caption: format!("param {}", c.source.trim()),
                    })
                    .collect();
                graph::graph3d_curve_svg_styled(
                    &visible_curves3d,
                    &view3d,
                    *width_3d,
                    palette,
                    &legend,
                )
                .unwrap_or_default()
            } else {
                let legend: Vec<graph::LegendEntry> = visible_surfaces3d
                    .iter()
                    .map(|(i, s)| graph::LegendEntry {
                        color: graph::palette_curve(palette, *i).to_string(),
                        caption: format!("z = {}", s.source.trim()),
                    })
                    .collect();
                graph::graph3d_svg_styled(&visible_surfaces3d, &view3d, *width_3d, palette, &legend)
                    .unwrap_or_default()
            };
            if svg.is_empty() {
                return;
            }
            let result = result.clone();
            let localizer = localizer.clone();
            spawn_local(async move {
                if let Some(clipboard) = web_sys::window().map(|w| w.navigator().clipboard()) {
                    match clipboard.write_text(&svg).await {
                        Ok(_) => result.set(localizer.lookup("graph-copied")),
                        Err(_) => result.set(localizer.lookup("graph-copy-failed")),
                    }
                } else {
                    result.set(localizer.lookup("graph-copy-failed"));
                }
            });
        })
    };

    // Save PNG (ADR-0042): the same document Copy SVG produces, rasterized
    // at twice its size so curves stay crisp, and saved through the same
    // flow a script save uses - the desktop dialog over IPC, the browser's
    // picker, else a plain download.
    let on_save_png = {
        let curves = graph.clone();
        let data = data.clone();
        let pois = pois.clone();
        let hidden = hidden.clone();
        let hidden_surfaces = hidden_surfaces.clone();
        let hidden_curves3d = hidden_curves3d.clone();
        let trace = trace.clone();
        let poi_markers = poi_markers.clone();
        let width_2d = width_2d.clone();
        let width_3d = width_3d.clone();
        let surface = surface.clone();
        let curve3ds = curve3ds.clone();
        let solar = solar.clone();
        let view = view.clone();
        let view_h = view_h.clone();
        let view_v = view_v.clone();
        let view_z = view_z.clone();
        let spin_phase = spin_phase.clone();
        let view2d = view2d.clone();
        let solar_hidden = solar_hidden.clone();
        let theme = theme.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        Callback::from(move |_| {
            // Exactly the Copy SVG export (ADR-0015 amendment): what the
            // pane shows is what saves.
            let visible: Vec<(usize, epher_core::graph::SampledCurve)> = (*curves)
                .iter()
                .enumerate()
                .filter(|(i, _)| !(*hidden).get(*i).copied().unwrap_or(false))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let pois_visible: Vec<graph::Poi> = (*pois)
                .iter()
                .filter(|p| !(*hidden).get(p.curve).copied().unwrap_or(false))
                .cloned()
                .collect();
            // 3D scene elements hidden through their legends stay out of
            // the export too, each keeping its palette index (ADR-0055).
            let visible_curves3d: Vec<(usize, epher_core::graph::SpaceCurve)> = (*curve3ds)
                .iter()
                .enumerate()
                .filter(|(i, _)| !(*hidden_curves3d).contains(i))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let visible_surfaces3d: Vec<(usize, epher_core::graph::Surface)> = (*surface)
                .iter()
                .enumerate()
                .filter(|(i, _)| !(*hidden_surfaces).contains(i))
                .map(|(i, s)| (i, s.clone()))
                .collect();
            // The export wears the app theme's palette and carries the
            // pane's legend entries (ADR-0057): the picture answers to the
            // same colors, widths, zoom, and captions the pane shows.
            let palette = export_palette(effective_theme(&theme, system_prefers_light()));
            let view3d = effective_view(&view, *view_h, *view_v, *view_z, *spin_phase);
            let svg = if let Some(data) = (*data).as_ref() {
                // The data plot's zoom window clips the export, exactly
                // as the pane shows it (ADR-0055).
                let mut legend = vec![graph::LegendEntry {
                    color: graph::palette_curve(palette, 0).to_string(),
                    caption: data.source.trim().to_string(),
                }];
                if let Some(f) = data.fit {
                    legend[0].caption.push(' ');
                    legend[0].caption.push_str(&graph::fit_legend(&f));
                }
                graph::data_svg_styled(data, *view2d, *width_2d, palette, &legend)
            } else if !visible.is_empty() {
                let legend: Vec<graph::LegendEntry> = visible
                    .iter()
                    .map(|(i, c)| graph::LegendEntry {
                        color: graph::palette_curve(palette, *i).to_string(),
                        caption: graph::curve_caption(c),
                    })
                    .collect();
                graph::graph_svg_styled(
                    &visible,
                    &pois_visible,
                    *trace,
                    *poi_markers,
                    *width_2d,
                    palette,
                    &legend,
                )
            } else if let Some(scene) = (*solar).as_ref() {
                // The legend's unchecked bodies stay out of the export too,
                // through the same filtered scene the pane renders.
                let shown = filter_solar_scene(scene, &solar_hidden);
                let legend: Vec<graph::LegendEntry> = shown
                    .dots
                    .iter()
                    .map(|d| graph::LegendEntry {
                        color: epher_core::graph_svg::solar_color(d.body).to_string(),
                        caption: epher_core::astro::body_name(d.body).to_string(),
                    })
                    .collect();
                graph::solar3d_styled_in(&shown, scene, &view3d, *width_3d, palette, &legend)
                    .unwrap_or_default()
            } else if !visible_curves3d.is_empty() {
                let legend: Vec<graph::LegendEntry> = visible_curves3d
                    .iter()
                    .map(|(i, c)| graph::LegendEntry {
                        color: graph::palette_curve(palette, *i).to_string(),
                        caption: format!("param {}", c.source.trim()),
                    })
                    .collect();
                graph::graph3d_curve_svg_styled(
                    &visible_curves3d,
                    &view3d,
                    *width_3d,
                    palette,
                    &legend,
                )
                .unwrap_or_default()
            } else {
                let legend: Vec<graph::LegendEntry> = visible_surfaces3d
                    .iter()
                    .map(|(i, s)| graph::LegendEntry {
                        color: graph::palette_curve(palette, *i).to_string(),
                        caption: format!("z = {}", s.source.trim()),
                    })
                    .collect();
                graph::graph3d_svg_styled(&visible_surfaces3d, &view3d, *width_3d, palette, &legend)
                    .unwrap_or_default()
            };
            if svg.is_empty() {
                return;
            }
            save_png_with_dialog(bridge, svg, "epher-plot.png", &result, &localizer);
        })
    };

    // Zoom the 2D plot (ADR-0038): a wheel notch, a pinch, or the zoom
    // slider lands here. Cartesian curves re-sample over the new window
    // (param and polar keep their parameter samples - the view clips
    // them), the trace clears, and the window cell leads so the
    // mount-time listeners read fresh values.
    let apply_zoom_window = {
        let live = live.clone();
        let session_live = session_live.clone();
        let graph = graph.clone();
        let trace = trace.clone();
        let data_state = data.clone();
        let view2d = view2d.clone();
        let view2d_cell = view2d_cell.clone();
        // `None` is the auto-fit (the reset action): curves re-sample
        // over their own stored domains, data plots drop the clip.
        Rc::new(move |window: Option<(f64, f64)>| {
            if data_state.is_some() {
                // A data plot clips at render time (ADR-0055): the window
                // state alone drives the picture.
                *view2d_cell.borrow_mut() = window;
                view2d.set(window);
                return;
            }
            let s = session_live.borrow().clone();
            let (mut curves, draw_env) = {
                let l = (*live).borrow();
                (l.curves.clone(), l.draw_env.clone())
            };
            if curves.is_empty() {
                return;
            }
            // Re-sample against the pane's draw-time defs (a script
            // scope closes before the session is published — ADR-0012
            // amendment — but the plot must keep zooming as drawn).
            let env = sampling_env(&s, draw_env.as_ref());
            for c in curves.iter_mut() {
                if matches!(c.kind, epher_core::graph::CurveKind::Cartesian(_)) {
                    // Zoomed: sample inside the window; reset: back to
                    // the curve's own stored domain.
                    let domain = match window {
                        Some((lo, hi)) => (lo, hi),
                        None => c.domain,
                    };
                    let spec = epher_core::graph::CurveSpec {
                        kind: c.kind.clone(),
                        domain,
                        fill: c.fill,
                    };
                    if let Ok(samples) = epher_core::graph::sample_spec(&spec, 120, &env) {
                        // A re-sample that loses every point never wipes
                        // drawn samples: the curve keeps rendering what
                        // the user drew instead of vanishing.
                        if !samples.is_empty() || c.samples.is_empty() {
                            c.samples = samples;
                        }
                    }
                }
            }
            // The pane must never lose the curve it just showed: capture
            // whether the CURRENT window holds a finite sample and refuse
            // any commit whose window holds none. This covers a dead
            // window (every re-sample of it dropped — `graph ln(x)`
            // zoomed fully into x <= 0: the axes-only fallback in
            // geometry_in would draw an empty frame — no curve — and
            // zooming out with the cursor near the window's far edge
            // pins that edge forever) AND a reset whose sampling env
            // lost the plot's definitions. The plot stays exactly as it
            // was. (A deliberate gap view — zooming into the space
            // between a curve's branches — still works through the zoom
            // slider, whose windows always span sampled territory.)
            let has_sample_in = |cs: &[SampledCurve], w: Option<(f64, f64)>| match w {
                Some((lo, hi)) => cs.iter().any(|c| {
                    c.samples
                        .iter()
                        .any(|s| s.y.is_finite() && s.x >= lo && s.x <= hi)
                }),
                None => cs.iter().any(|c| c.samples.iter().any(|s| s.y.is_finite())),
            };
            let showed_a_curve = has_sample_in(&curves, view2d_cell.borrow().to_owned());
            if showed_a_curve && !has_sample_in(&curves, window) {
                return;
            }
            (*live).borrow_mut().trace = None;
            trace.set(None);
            *view2d_cell.borrow_mut() = window;
            view2d.set(window);
            graph.set(curves);
        })
    };
    // The base window of whichever kind owns the pane: the 2D curves'
    // shared geometry, or the data plot's own ranges.
    let current_zoom_base = {
        let live = live.clone();
        let data_state = data.clone();
        move || -> Option<(f64, f64)> {
            if let Some(d) = data_state.as_ref() {
                graph::data_geometry(d, None).map(|g| (g.x_min, g.x_max))
            } else {
                let l = live.borrow();
                zoom_base(&l.curves)
            }
        }
    };
    let on_reset_zoom2d = {
        let apply = apply_zoom_window.clone();
        Callback::from(move |_: web_sys::MouseEvent| apply(None))
    };
    let on_zoom2d = {
        let base_of = current_zoom_base.clone();
        let view2d_cell = view2d_cell.clone();
        let apply = apply_zoom_window.clone();
        Callback::from(move |(px, py, factor): (f64, f64, f64)| {
            let _ = py;
            let Some(base) = base_of() else {
                return;
            };
            let cur = (*view2d_cell).borrow().unwrap_or(base);
            // The anchor's data x under the current window.
            let anchor =
                cur.0 + (px - graph::LEFT) / (graph::RIGHT - graph::LEFT) * (cur.1 - cur.0);
            apply(Some(anchored_window(cur, anchor, factor, base.1 - base.0)));
        })
    };
    let on_set_zoom2d = {
        let base_of = current_zoom_base.clone();
        let view2d_cell = view2d_cell.clone();
        let apply = apply_zoom_window.clone();
        Callback::from(move |z: f64| {
            let Some(base) = base_of() else {
                return;
            };
            let cur = (*view2d_cell).borrow().unwrap_or(base);
            let center = (cur.0 + cur.1) / 2.0;
            apply(Some(slider_window(z, base, center)));
        })
    };
    // Wheel and pinch zoom the 3D scene (ADR-0038, ADR-0055): the zoom
    // state lives in the zoom slider's value, so a wheel notch moves the
    // zoom slider exactly as it does on the 2D pane - the consistency the
    // user asked for. The state may leave the slider's ±1 range (the
    // slider pins at its end while the zoom goes deeper), mirroring the
    // 2D pane's wheel-past-the-ends rule. The camera base itself never
    // moves: the effective camera is base × 10^(−2z).
    let on_zoom3d = {
        let view_z = view_z.clone();
        let view_z_cell = view_z_cell.clone();
        Callback::from(move |factor: f64| {
            let z = *view_z_cell.borrow();
            // camera ∝ 10^(−2z): a camera factor f is a shift of
            // −log10(f)/2 in z. The clamp keeps the effective camera in
            // the band the old direct-camera zoom used (0.01..1e7).
            let zmin = -0.5 * (1e7_f64 / 30.0).log10();
            let zmax = -0.5 * (0.01_f64 / 30.0).log10();
            let next = (z - 0.5 * factor.log10()).clamp(zmin, zmax);
            *view_z_cell.borrow_mut() = next;
            view_z.set(next);
        })
    };
    // Reset a 3D fine-control slider to its default (ADR-0055): pressing
    // the icon beside the slider. The h/v live cells reset too, or a
    // stale non-zero cell would keep a "zeroed" plot spinning.
    let on_reset_view = {
        let view_h = view_h.clone();
        let view_v = view_v.clone();
        let view_z_cell = view_z_cell.clone();
        let view_z = view_z.clone();
        let view_h_cell = view_h_cell.clone();
        let view_v_cell = view_v_cell.clone();
        Callback::from(move |axis: &'static str| match axis {
            "h" => {
                *view_h_cell.borrow_mut() = 0.0;
                view_h.set(0.0);
            }
            "v" => {
                *view_v_cell.borrow_mut() = 0.0;
                view_v.set(0.0);
            }
            _ => {
                *view_z_cell.borrow_mut() = 0.0;
                *view_z_cell.borrow_mut() = 0.0;
                view_z.set(0.0);
            }
        })
    };
    let on_reset_width_2d = {
        let on_set_line_width = on_set_line_width.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
            on_set_line_width.emit(graph::DEFAULT_STROKE_WIDTH)
        })
    };
    let on_reset_width_3d = {
        let on_set_line_width = on_set_line_width.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
            on_set_line_width.emit(graph::three_d_default_width(mobile_layout()))
        })
    };
    // One path for every solar visibility change (ADR-0038, ADR-0091,
    // ADR-0107): the manual legend checkbox and the frame presets both
    // hand their new hidden set here. The visible body set decides the
    // time knob's span AND the frame, so a change re-spans the knob (a
    // running animation picks up the new sweep immediately) and resets
    // the zoom so the pane is just big enough for the outermost orbit
    // still shown - once per change, in one place, whether the
    // checkboxes moved by hand or by a preset.
    let apply_solar_hidden: Rc<dyn Fn(Vec<i64>)> = {
        let solar_hidden = solar_hidden.clone();
        let solar_band = solar_band.clone();
        let solar_anchors = solar_anchors.clone();
        let solar = solar.clone();
        let play = play.clone();
        let play_cell = play_cell.clone();
        let view_z = view_z.clone();
        let view_z_cell = view_z_cell.clone();
        let view = view.clone();
        let view_h = view_h.clone();
        let view_v = view_v.clone();
        let spin_phase = spin_phase.clone();
        Rc::new(move |hidden: Vec<i64>| {
            // A legend toggle or preset is a structural change for the
            // anchored knob window (#459, ADR-0109): clear the anchors
            // so the track re-centres on the current drawn instant.
            (*solar_anchors).borrow_mut().clear();
            solar_hidden.set(hidden.clone());
            // The zoom resets with the fit: zero offset means the
            // default camera, which the render below applies to the
            // displayed orbits (the wheel/pinch slider reads the state).
            *view_z_cell.borrow_mut() = 0.0;
            view_z.set(0.0);
            // A running animation re-spans at once: the new sweep keeps
            // the watched instant (the span re-centers on the current
            // knob value) and refreshes the frozen frame so the layout
            // follows the fit instead of clipping it.
            if let Some(scene) = solar.as_ref() {
                if (*play_cell).borrow().is_some() {
                    let effective = effective_view(&view, *view_h, *view_v, 0.0, *spin_phase);
                    let shown = filter_solar_scene(scene, &hidden);
                    let freeze = if shown.orbits.is_empty() {
                        graph::solar_view_box(scene, &effective)
                    } else {
                        graph::solar_view_box(&shown, &effective)
                    };
                    respan_solar_play(&play, &play_cell, *solar_band, scene, &hidden, Some(freeze));
                }
            }
        })
    };
    // The solar legend's per-planet checkboxes (ADR-0038): like the curve
    // legend, unchecking hides the planet from the plot and the export.
    // The Sun is pinned (ADR-0104): the legend offers no checkbox for it
    // and the handler refuses to hide it.
    let on_toggle_solar_body = {
        let apply_solar_hidden = apply_solar_hidden.clone();
        let solar_hidden = solar_hidden.clone();
        Callback::from(move |(body, on): (i64, bool)| {
            if epher_core::astro::solar_is_pinned(body) {
                return;
            }
            let mut hidden = (*solar_hidden).clone();
            if on {
                hidden.retain(|b| *b != body);
            } else if !hidden.contains(&body) {
                hidden.push(body);
            }
            apply_solar_hidden(hidden);
        })
    };
    // The frame presets (ADR-0107): Inner / Giants / All move the legend
    // checkboxes rather than acting beside them, so the checkboxes stay
    // the single source of truth for what is shown. Core owns the sets
    // (`SolarBand::hidden_bodies()`); the callback hands one to the
    // legend's own handler, so the ADR-0091 refit, zoom reset and
    // re-span happen exactly as they do for a manual toggle. The Sun is
    // not in any set: it stays pinned wherever the preset looks.
    let on_apply_solar_preset = {
        let apply_solar_hidden = apply_solar_hidden.clone();
        Callback::from(move |band: epher_core::astro::SolarBand| {
            apply_solar_hidden(band.hidden_bodies());
        })
    };
    // The sweep selector (#459, ADR-0107): picks what one knob window
    // and play cycle cover without touching the legend or the frame. A
    // change is structural for the anchored knob window (ADR-0109): the
    // anchors clear so the track re-centres on the drawn instant at the
    // new width. A running play picks up the new sweep at once without
    // stopping: its frozen span re-centres on the watched instant and
    // one cycle still lasts ~24 s (200 ticks of the new span).
    let on_change_sweep = {
        let solar_band = solar_band.clone();
        let solar_anchors = solar_anchors.clone();
        let solar = solar.clone();
        let solar_hidden = solar_hidden.clone();
        let play = play.clone();
        let play_cell = play_cell.clone();
        Callback::from(move |band: epher_core::astro::SolarBand| {
            if *solar_band == band {
                return;
            }
            (*solar_anchors).borrow_mut().clear();
            solar_band.set(band);
            if let Some(scene) = solar.as_ref() {
                respan_solar_play(&play, &play_cell, band, scene, &solar_hidden, None);
            }
        })
    };
    // Copy the answer (ADR-0057, amended): the clipboard carries both
    // flavors, the space-aligned plain text that aligns in every
    // monospace surface (terminals, editors, code blocks), and a real
    // HTML table, so a paste into a document or a spreadsheet lands in
    // columns. The icon answers with a check for a moment; the answer
    // itself never moves.
    let on_copy_answer = {
        let result = result.clone();
        let answer_copied = answer_copied.clone();
        let localizer = localizer.clone();
        Callback::from(move |_| {
            let plain = answer_clip(&result);
            if plain.is_empty() {
                return;
            }
            let html = answer_clip_html(&result);
            answer_copied.set(true);
            if let Some(window) = web_sys::window() {
                let answer_copied = answer_copied.clone();
                let reset = Closure::once(move || answer_copied.set(false));
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                    reset.as_ref().unchecked_ref(),
                    1600,
                );
                reset.forget();
            }
            let result = result.clone();
            let localizer = localizer.clone();
            spawn_local(async move {
                let ok = write_clipboard(&plain, &html).await;
                if !ok {
                    result.set(localizer.lookup("answer-copy-failed"));
                }
            });
        })
    };
    // The pane's short-numbers toggle (ADR-0078 R7): display-only.
    // Values at six significant digits with the full value on hover;
    // every copy path still sends the transcript verbatim.
    let on_toggle_short = {
        let short_digits = short_digits.clone();
        Callback::from(move |_| short_digits.set(!*short_digits))
    };

    // Copy the points of interest (ADR-0038): the same lines the list
    // shows, one per line, onto the clipboard.
    let on_copy_pois = {
        let pois = pois.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        Callback::from(move |_| {
            let text = (*pois)
                .iter()
                .map(|p| format!("{} ({}, {})", p.label, graph::label(p.x), graph::label(p.y)))
                .collect::<Vec<_>>()
                .join("\n");
            let result = result.clone();
            let localizer = localizer.clone();
            spawn_local(async move {
                match web_sys::window().map(|w| w.navigator().clipboard()) {
                    Some(clipboard) => match clipboard.write_text(&text).await {
                        Ok(_) => result.set(localizer.lookup("poi-copied")),
                        Err(_) => result.set(localizer.lookup("graph-copy-failed")),
                    },
                    None => result.set(localizer.lookup("graph-copy-failed")),
                }
            });
        })
    };
    // Share a history line (ADR-0038, amended by ADR-0040): the OS
    // share sheet (the web share API) carries the app link with the
    // line's expression in the text; without the API the message, the
    // expression, and the link land on the clipboard together.
    let on_share = {
        let result = result.clone();
        let localizer = localizer.clone();
        Callback::from(move |line: String| {
            let expr = line;
            let link = share_link(&expr);
            // The share reads as three lines: the message, the
            // expression, the link (ADR-0040). The sheet keeps the link
            // as its own field; the clipboard fallback writes the three
            // lines together.
            let text = format!("{}\n{}", localizer.lookup("share-text"), expr);
            let text_link = format!("{text}\n{link}");
            let result = result.clone();
            let localizer = localizer.clone();
            let shared = web_sys::window().and_then(|w| {
                let navigator = w.navigator();
                let nav: &wasm_bindgen::JsValue = navigator.as_ref();
                js_sys::Reflect::has(nav, &JsValue::from_str("share"))
                    .ok()
                    .filter(|has| *has)
                    .map(|_| navigator)
            });
            if let Some(navigator) = shared {
                let obj = js_sys::Object::new();
                let _ = js_sys::Reflect::set(&obj, &JsValue::from_str("title"), &"epher".into());
                let _ = js_sys::Reflect::set(&obj, &JsValue::from_str("text"), &text.into());
                let _ = js_sys::Reflect::set(&obj, &JsValue::from_str("url"), &link.clone().into());
                let nav: &wasm_bindgen::JsValue = navigator.as_ref();
                let promise = js_sys::Reflect::get(nav, &JsValue::from_str("share"))
                    .ok()
                    .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
                    .and_then(|f| f.call1(nav, &obj.into()).ok())
                    .and_then(|v| v.dyn_into::<js_sys::Promise>().ok());
                if let Some(promise) = promise {
                    spawn_local(async move {
                        // A cancel (AbortError) is the user's own choice,
                        // not an error; the sheet already showed it.
                        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                    });
                    return;
                }
            }
            spawn_local(async move {
                match web_sys::window().map(|w| w.navigator().clipboard()) {
                    Some(clipboard) => match clipboard.write_text(&text_link).await {
                        Ok(_) => result.set(localizer.lookup("share-copied")),
                        Err(_) => result.set(localizer.lookup("share-failed")),
                    },
                    None => result.set(localizer.lookup("share-failed")),
                }
            });
        })
    };

    let is_error = result.starts_with("error:") || result.starts_with("warning:");

    // Keypad presses (ADR-0016): insert text at the textarea cursor,
    // selection-replacing, cursor after the inserted text, or act like
    // the pocket calculator keys they are. The language itself is
    // untouched: the keypad only spells input the evaluator already reads.
    // ADR-0035: on touch layouts a press never refocuses the entry, so
    // the blur that closes the mobile keyboard also zeroes the DOM
    // selection (Chromium). The selection therefore lives in a cell,
    // mirrored by selectionchange while the entry is focused and
    // refreshed at each keypad mousedown, and a press reads the cell,
    // so the next insertion point is always immediately after what was
    // just inserted. Desktop keeps ADR-0016's focus return.
    let on_keypad = {
        let input = input.clone();
        let input_ref = input_ref.clone();
        let form_ref = form_ref.clone();
        let cursor_cell = cursor_cell.clone();
        Callback::from(move |act: KeyAction| {
            let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() else {
                return;
            };
            let cursor = |v: &str| -> (usize, usize) {
                let (s, e) = *cursor_cell.borrow();
                (s.min(v.chars().count()), e.min(v.chars().count()))
            };
            let mut new_cursor = (0usize, 0usize);
            match act {
                KeyAction::Submit => {
                    if let Some(form) = form_ref.cast::<web_sys::HtmlFormElement>() {
                        let _ = form.request_submit();
                    }
                }
                KeyAction::Clear => {
                    input.set(String::new());
                    ta.set_value("");
                    ta.set_selection_start(Some(0)).ok();
                    ta.set_selection_end(Some(0)).ok();
                }
                KeyAction::Backspace => {
                    let mut v = (*input).clone();
                    let (s, e) = cursor(&v);
                    let (lo, hi) = if s == e {
                        (s.saturating_sub(1), s)
                    } else {
                        (s, e)
                    };
                    v.replace_range(char_byte(&v, lo)..char_byte(&v, hi), "");
                    input.set(v.clone());
                    ta.set_value(&v);
                    ta.set_selection_start(Some(lo as u32)).ok();
                    ta.set_selection_end(Some(lo as u32)).ok();
                    new_cursor = (lo, lo);
                }
                KeyAction::Text(t) => {
                    let mut v = (*input).clone();
                    let (s, e) = cursor(&v);
                    // ADR-0042 auto-ans: an operator on an empty entry
                    // continues from the previous answer.
                    let owned;
                    let token: &str = if v.is_empty() && wants_auto_ans(t) {
                        owned = format!("ans{t}");
                        &owned
                    } else {
                        t
                    };
                    v.replace_range(char_byte(&v, s)..char_byte(&v, e), token);
                    input.set(v.clone());
                    ta.set_value(&v);
                    let pos = s + token.chars().count();
                    ta.set_selection_start(Some(pos as u32)).ok();
                    ta.set_selection_end(Some(pos as u32)).ok();
                    new_cursor = (pos, pos);
                }
                KeyAction::Call(name) => {
                    let mut v = (*input).clone();
                    let (s, e) = cursor(&v);
                    let t = format!("{name}(");
                    v.replace_range(char_byte(&v, s)..char_byte(&v, e), &t);
                    input.set(v.clone());
                    ta.set_value(&v);
                    let pos = s + t.chars().count();
                    ta.set_selection_start(Some(pos as u32)).ok();
                    ta.set_selection_end(Some(pos as u32)).ok();
                    new_cursor = (pos, pos);
                }
            }
            *cursor_cell.borrow_mut() = new_cursor;
            // ADR-0035: on touch layouts a keypad press must never
            // summon the device keyboard, the tap itself closes it,
            // and blurring makes that explicit for browsers that keep
            // focus on the entry through the tap. Desktop keeps
            // ADR-0016's rule: focus returns to the input so typing
            // continues.
            if mobile_layout() {
                let _ = ta.blur();
            } else {
                let _ = ta.focus();
            }
        })
    };

    // Mirror the entry's caret while it owns focus (ADR-0035). Keypad
    // presses read this cell when the entry is unfocused, because the
    // blur that closes the mobile keyboard also zeroes the DOM
    // selection in Chromium, without the mirror, the next press would
    // lose the insertion point the user left.
    {
        let input_ref = input_ref.clone();
        let cursor_cell = cursor_cell.clone();
        use_effect(move || {
            let window = web_sys::window().expect("window");
            let doc = window.document().expect("document");
            let value = doc.clone();
            let listener = gloo_events::EventListener::new(&doc, "selectionchange", move |_| {
                let active_ta = value
                    .active_element()
                    .and_then(|a| a.dyn_into::<HtmlTextAreaElement>().ok());
                if let (Some(ta), Some(active)) =
                    (input_ref.cast::<HtmlTextAreaElement>(), active_ta)
                {
                    if active.as_ref() as &web_sys::Element == ta.as_ref() as &web_sys::Element {
                        let s = ta.selection_start().ok().flatten().unwrap_or(0) as usize;
                        let e = ta.selection_end().ok().flatten().unwrap_or(0) as usize;
                        *cursor_cell.borrow_mut() = (s, e);
                    }
                }
            });
            move || drop(listener)
        });
    }

    // Refresh the selection cell at each keypad mousedown (ADR-0035).
    // The mousedown handler runs before the button's default action moves
    // focus, so the entry still owns the true DOM selection; the last
    // moment it is readable. Keyboard activation (Tab to a keypad button,
    // Enter) skips mousedown and relies on the selectionchange mirror.
    let on_key_capture = {
        let input_ref = input_ref.clone();
        let cursor_cell = cursor_cell.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
            let Some(ta) = input_ref.cast::<HtmlTextAreaElement>() else {
                return;
            };
            let focused = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.active_element())
                .and_then(|a| a.dyn_into::<HtmlTextAreaElement>().ok())
                .as_ref()
                == Some(&ta);
            if focused {
                let s = ta.selection_start().ok().flatten().unwrap_or(0) as usize;
                let e = ta.selection_end().ok().flatten().unwrap_or(0) as usize;
                *cursor_cell.borrow_mut() = (s, e);
            }
        })
    };

    // (The scroll_pane and slide_pane callbacks are defined above
    // on_submit, so the submit path can move the view to a freshly drawn
    // graph.)
    let on_panes_scroll = {
        let active_pane = active_pane.clone();
        Callback::from(move |e: Event| {
            let panes = e.target_unchecked_into::<web_sys::HtmlElement>();
            let next = if panes.scroll_left() > panes.client_width() / 2 {
                "graph"
            } else {
                "calc"
            };
            if *active_pane != next {
                active_pane.set(next.to_string());
            }
        })
    };
    // A touch on the strip during an automatic slide ends the slide at
    // once, on the pane the finger lands on (ADR-0035 amendment): the
    // strip settles under the finger with its snap points back, and the
    // gesture, a swipe or a tap, proceeds from a still strip instead of
    // racing the animation. Outside a slide the touch is the strip's own
    // business and nothing happens here. (Yew delivers events through a
    // delegated listener on the body, so the event's current target is
    // never the strip; the strip is looked up by its id, and a touch on
    // any of the pane's contents reaches this handler by bubbling.)
    let on_panes_touch = Callback::from(|e: web_sys::TouchEvent| {
        let Some(panes) = strip() else {
            return;
        };
        if !panes.class_list().contains("sliding") {
            return;
        }
        let x = e.touches().item(0).map(|t| t.client_x()).unwrap_or(0)
            - panes.get_bounding_client_rect().left() as i32;
        let pane = if pane_at(panes.scroll_left(), panes.client_width(), x) == 0 {
            // The strip holds two panes: the calculator first, the
            // result pane last.
            panes.first_element_child()
        } else {
            panes.last_element_child()
        };
        end_slide(&panes);
        if let Some(target) = pane.and_then(|p| p.dyn_into::<HtmlElement>().ok()) {
            let target = target.offset_left().saturating_sub(panes.client_left());
            panes.set_scroll_left(target);
        }
    });

    // The trace announcement: coordinates in the current UI language-free
    // numeric form, announced politely (the plot itself is an image).
    let trace_text = (*trace).map(|t| format!("x = {:.3}, y = {:.3}", t.x, t.y));

    // Slider rows for a list of constant names; the 2D plot gets the
    // constants its curves reference, the 3D plot the constants its
    // surfaces reference (ADR-0014/0015). Dragging the animated slider
    // stops playback; the play button (re)starts it. The constants are
    // resolved against the pane's draw-time environment too: a script's
    // constants evaporate from the session when the scope closes
    // (ADR-0012 amendment), and the examples page opens scripts with
    // `const` knobs — `const a = 1; graph sin(x * a)` must still show
    // the slider and its play button, with the value the pane drew.
    let tune_draw = live.borrow().draw_env.clone();
    // The solar scene's state under a distinct name inside `build_rows`
    // (whose `solar` parameter is the row-list flag): the knob row reads
    // the displayed bodies to span the track (ADR-0091).
    let solar_scene_state = solar.clone();
    // `solar` marks rows of the solar pane: its time knob spans the
    // sweep band (ADR-0107) in an anchored window (ADR-0109), every
    // other pane keeps the generic span. One pane kind owns the pane at
    // a time, so the flag is a property of the row list, not of each row.
    let build_rows = |names: &[String], solar: bool, synthetic: bool| -> Vec<Html> {
        names
            .iter()
            .filter_map(|name| {
                // The synthetic anonymous time knob (#458, ADR-0109)
                // takes its value from the scene's own instant; a
                // constant knob takes the constant's value.
                let v = if synthetic {
                    solar_scene_state.as_ref()?.jd
                } else {
                    tune_value(&session, tune_draw.as_ref(), name)?
                };
                // While this constant plays, the slider window is the play
                // span fixed at press time: the thumb travels the whole
                // track and wraps cleanly from the right end back to the
                // left. A window that followed the value would stall the
                // thumb mid-track once the value left the −8..8 core and
                // the span began sliding (the ADR-0055 animation fix).
                let playing_this = (*play).as_ref().is_some_and(|p| p.name == *name);
                let (lo, hi) = match (*play).as_ref().filter(|p| p.name == *name) {
                    Some(p) => {
                        // While a solar knob plays its window is the frozen
                        // play span (re-spanned on legend/sweep changes);
                        // keep the anchored map in step so stopping resumes
                        // in exactly that window (#459, ADR-0109).
                        if solar {
                            (*solar_anchors)
                                .borrow_mut()
                                .insert(name.clone(), (p.lo, p.hi));
                        }
                        (p.lo, p.hi)
                    }
                    None if solar => match solar_scene_state.as_ref() {
                        Some(scene) => {
                            // The anchored window rule (#459, ADR-0109):
                            // the track keeps the (min, max) drawn at the
                            // last structural change while the live value
                            // moves inside it; a cleared anchor re-centres
                            // on the drawn instant under the sweep band.
                            let mut anchors = (*solar_anchors).borrow_mut();
                            match anchors.get(name).copied() {
                                Some(window) => window,
                                None => {
                                    let window = solar_knob_window(
                                        None,
                                        v,
                                        *solar_band,
                                        scene,
                                        &solar_hidden,
                                    );
                                    anchors.insert(name.clone(), window);
                                    window
                                }
                            }
                        }
                        None => solar_slider_span(v),
                    },
                    None => slider_span(v),
                };
                let on_slider = on_slider.clone();
                let stop_on_drag = {
                    let play = play.clone();
                    let play_cell = play_cell.clone();
                    let name = name.clone();
                    let on_slider = on_slider.clone();
                    Callback::from(move |e: InputEvent| {
                        let target = e.target_unchecked_into::<HtmlInputElement>();
                        let Ok(value) = target.value().parse::<f64>() else {
                            return;
                        };
                        if play.as_ref().is_some_and(|p| p.name == name) {
                            play.set(None);
                            *play_cell.borrow_mut() = None;
                        }
                        on_slider.emit((name.clone(), value));
                    })
                };
                // Grabbing the slider indicator while playback runs stops
                // the animation on the pointer-down, before the thumb can
                // run away under the finger; the drag then moves the
                // value normally (ADR-0055).
                let stop_on_grab = {
                    let play = play.clone();
                    let play_cell = play_cell.clone();
                    let name = name.clone();
                    Callback::from(move |_: web_sys::PointerEvent| {
                        if play.as_ref().is_some_and(|p| p.name == name) {
                            play.set(None);
                            *play_cell.borrow_mut() = None;
                        }
                    })
                };
                let name_for_play = name.clone();
                let start_play = start_play.clone();
                let stop_play = stop_play.clone();
                let animate_label = if playing_this {
                    localizer.lookup("animate-stop")
                } else {
                    localizer.lookup("animate")
                };
                // The solar time knob's accessible name (ADR-0106): the
                // localised "Time (Julian Date)" and the knob's name, the
                // play button's pattern. Every other slider row keeps the
                // visible `.slider-name` and no aria-label, exactly as before.
                let range_label =
                    solar.then(|| format!("{} {name}", localizer.lookup("solar3d-knob-label")));
                let solar_value = solar.then(|| solar_knob_value(v));
                Some(html! {
                    <div class="slider">
                        <span class="slider-name">{ name.clone() }</span>
                        <input
                            type="range"
                            min={lo.to_string()}
                            max={hi.to_string()}
                            step="0.1"
                            value={v.to_string()}
                            aria-label={range_label}
                            oninput={stop_on_drag}
                            onpointerdown={stop_on_grab}
                        />
                        { match solar_value {
                            Some(kv) => html! {
                                <>
                                    <span class="slider-value slider-value-date" title={kv.title}>
                                        { kv.date_time }
                                    </span>
                                    { kv.jd.map(|jd| html! { <span class="slider-jd">{ jd }</span> }) }
                                </>
                            },
                            None => html! { <span class="slider-value">{ format!("{v:.3}") }</span> },
                        } }
                        <button
                            type="button"
                            class="play-btn"
                            aria-pressed={playing_this.to_string()}
                            aria-label={format!("{animate_label} {name}")}
                            onclick={if playing_this {
                                stop_play
                            } else {
                                Callback::from(move |_: web_sys::MouseEvent| {
                                    start_play.emit((name_for_play.clone(), v))
                                })
                            }}
                        >
                            <span aria-hidden="true">{ if playing_this { "⏸" } else { "▶" } }</span>
                        </button>
                    </div>
                })
            })
            .collect()
    };
    let curve_sliders = slider_names(&graph, &[], &session, tune_draw.as_ref());
    let mut surface_sliders = slider_names(&[], &surface, &session, tune_draw.as_ref());
    for n in curve3d_slider_names(&curve3ds, &session, tune_draw.as_ref()) {
        if !surface_sliders.contains(&n) {
            surface_sliders.push(n);
        }
    }
    let solar_knobs = solar_pane_knobs(
        (*solar_source).as_deref(),
        (*solar).is_some(),
        &session,
        tune_draw.as_ref(),
    );
    let solar_synthetic = solar_knobs.iter().any(|k| k.synthetic);
    let solar_sliders: Vec<String> = solar_knobs.into_iter().map(|k| k.name).collect();
    let curve_rows = build_rows(&curve_sliders, false, false);
    let surface_rows = build_rows(&surface_sliders, false, false);
    let solar_rows = build_rows(&solar_sliders, true, solar_synthetic);

    // Per-curve visibility toggle (ADR-0015 amendment): the legend's
    // checkbox. Unchecking hides the curve from the plot, its points of
    // interest, and the SVG export; the checkbox itself stays so the
    // curve can be brought back.
    let on_toggle_curve = {
        let hidden = hidden.clone();
        Callback::from(move |(i, on): (usize, bool)| {
            let mut h = (*hidden).clone();
            if i < h.len() {
                h[i] = !on;
            }
            hidden.set(h);
        })
    };

    // The same gesture for 3D scene elements (ADR-0055): the surface and
    // space-curve legends' checkboxes hide one element (its mesh lines)
    // from the plot and the export.
    let toggle_hidden_index = |hidden: UseStateHandle<Vec<usize>>| {
        let hidden = hidden.clone();
        Callback::from(move |(i, on): (usize, bool)| {
            let mut h = (*hidden).clone();
            if on {
                h.retain(|x| *x != i);
            } else if !h.contains(&i) {
                h.push(i);
            }
            hidden.set(h);
        })
    };
    let on_toggle_surface = toggle_hidden_index(hidden_surfaces.clone());
    let on_toggle_curve3d = toggle_hidden_index(hidden_curves3d.clone());

    let legend_items: Vec<Html> = (*graph)
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let caption = graph::curve_caption(c);
            let checked = !(*hidden).get(i).copied().unwrap_or(false);
            let on_toggle_curve = on_toggle_curve.clone();
            // The curve class lives on the label so `--curve` (ADR-0014)
            // inherits into both the swatch line and the checkbox, which
            // then renders in the line's own colour.
            html! {
                <li class="legend-item">
                    <label class={format!("legend-check curve-{i}")}>
                        <input type="checkbox" checked={checked} aria-label={caption.clone()}
                            onchange={Callback::from(move |e: web_sys::Event| {
                                if let Some(el) = e
                                    .target()
                                    .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                {
                                    on_toggle_curve.emit((i, el.checked()));
                                }
                            })}
                        />
                        <span class="swatch" aria-hidden="true"></span>
                        { caption }
                    </label>
                </li>
            }
        })
        .collect();

    // The curves actually drawn: hidden ones stay out of the plot, the
    // points of interest, and the SVG export (ADR-0015 amendment). Each
    // curve keeps its ORIGINAL palette index; a hidden neighbour must
    // not shift the remaining lines' colours (they must always match
    // their legend entries).
    let visible_curves: Vec<(usize, epher_core::graph::SampledCurve)> = (*graph)
        .iter()
        .enumerate()
        .filter(|(i, _)| !(*hidden).get(*i).copied().unwrap_or(false))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let visible_pois: Vec<graph::Poi> = (*pois)
        .iter()
        .filter(|p| !(*hidden).get(p.curve).copied().unwrap_or(false))
        .cloned()
        .collect();

    let poi_items: Vec<Html> = (*pois)
        .iter()
        .map(|p| {
            let text = format!("{} ({}, {})", p.label, graph::label(p.x), graph::label(p.y));
            html! { <li>{ text }</li> }
        })
        .collect();

    // The 2D zoom slider's position and input handler (ADR-0038/0055):
    // -1 fits every object, +1 shows a single one; wheel and pinch move
    // past the ends and the slider pins there. The base window comes
    // from whichever kind owns the pane: the curves' geometry, or the
    // data plot's ranges (their zoom works the same way).
    let zoom2d_slider = if (*data).is_some() {
        (*data)
            .as_ref()
            .and_then(|d| graph::data_geometry(d, None))
            .map(|g| (g.x_min, g.x_max))
            .map(|base| zoom_slider_value(*view2d, base))
            .unwrap_or(0.0)
    } else {
        zoom_base(&graph)
            .map(|base| zoom_slider_value(*view2d, base))
            .unwrap_or(0.0)
    };
    let on_zoom2d_input = {
        let on_set_zoom2d = on_set_zoom2d.clone();
        Callback::from(move |e: web_sys::InputEvent| {
            if let Some(el) = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                if let Ok(v) = el.value().parse::<f64>() {
                    on_set_zoom2d.emit(v);
                }
            }
        })
    };

    // The tuning strip (ADR-0041, ADR-0055 amendment): the graph's
    // adjustment sliders - line thickness plus the view controls - as
    // one compact row above the plot in every kind, each slider named by
    // an icon. Pressing the icon resets that slider to its default (the
    // icon is a real button, so the reset is keyboard-accessible); the
    // words live in the tooltip/aria-label. The numeric readouts are
    // gone; the slider IS the control. 2D carries thickness + zoom; 3D
    // and solar carry thickness + the two rotation speeds + zoom. On
    // mobile the strip wraps into two rows of two (ADR-0035 amendment):
    // zoom lands under the width slider and vertical rotation under the
    // horizontal, so each row pairs the controls that read together.
    let tune_reset = {
        let localizer = localizer.clone();
        move |name_key: &str, icon: yew::Html, reset: Callback<web_sys::MouseEvent>| {
            let tip = localizer.lookup(name_key);
            let label = localizer.lookup_args("tune-reset", &[("name", &tip)]);
            html! {
                <button
                    type="button"
                    class="icon-btn tune-reset"
                    title={label.clone()}
                    aria-label={label}
                    onclick={reset}
                >
                    { icon }
                </button>
            }
        }
    };
    let tuning_2d = {
        let on_set_line_width = on_set_line_width.clone();
        let on_zoom2d_input = on_zoom2d_input.clone();
        let on_reset_width_2d = on_reset_width_2d.clone();
        let on_reset_zoom2d = on_reset_zoom2d.clone();
        let localizer = localizer.clone();
        html! {
            <>
                <span class="tune">
                    { tune_reset("tune-line-width", line_width_icon(), on_reset_width_2d) }
                    <input
                        type="range"
                        class="graph-width-slider"
                        min="0" max="4" step="0.1"
                        value={width_2d.to_string()}
                        title={localizer.lookup("tune-line-width")}
                        aria-label={localizer.lookup("tune-line-width")}
                        oninput={Callback::from(move |e: web_sys::InputEvent| {
                            if let Some(w) = e
                                .target()
                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .and_then(|el| el.value().parse::<f64>().ok())
                            {
                                on_set_line_width.emit(w);
                            }
                        })}
                    />
                </span>
                <span class="tune">
                    { tune_reset("tune-zoom", zoom_icon(), on_reset_zoom2d) }
                    <input
                        type="range"
                        class="view3d-slider"
                        min="-1" max="1" step="0.1"
                        value={zoom2d_slider.to_string()}
                        title={localizer.lookup("tune-zoom")}
                        aria-label={localizer.lookup("tune-zoom")}
                        oninput={on_zoom2d_input}
                    />
                </span>
            </>
        }
    };
    let tuning_3d = {
        let on_set_line_width = on_set_line_width.clone();
        let on_set_view = on_set_view.clone();
        let on_reset_width_3d = on_reset_width_3d.clone();
        let on_reset_view = on_reset_view.clone();
        let localizer = localizer.clone();
        // The rotation sliders' order (ADR-0035 amendment): the mobile
        // strip wraps into two rows of two, so the DOM order there puts
        // zoom second, it lands under the width slider, and vertical
        // rotation last, under the horizontal. Desktop keeps its one-row
        // h, v, z order byte-identical.
        let axes: [(&str, &str); 3] = if *is_mobile {
            [("h", "tune-rot-h"), ("z", "tune-zoom"), ("v", "tune-rot-v")]
        } else {
            [("h", "tune-rot-h"), ("v", "tune-rot-v"), ("z", "tune-zoom")]
        };
        html! {
            <>
                <span class="tune">
                    { tune_reset("tune-line-width", line_width_icon(), on_reset_width_3d) }
                    <input
                        type="range"
                        class="graph-width-slider"
                        min="0"
                        max={graph::three_d_width_range(*is_mobile).0.to_string()}
                        step={graph::three_d_width_range(*is_mobile).1.to_string()}
                        value={width_3d.to_string()}
                        title={localizer.lookup("tune-line-width")}
                        aria-label={localizer.lookup("tune-line-width")}
                        oninput={Callback::from(move |e: web_sys::InputEvent| {
                            if let Some(w) = e
                                .target()
                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .and_then(|el| el.value().parse::<f64>().ok())
                            {
                                on_set_line_width.emit(w);
                            }
                        })}
                    />
                </span>
                { for axes.iter().copied().map(|(axis, tip)| {
                    let value = match axis {
                        "h" => *view_h,
                        "v" => *view_v,
                        // The zoom state may sit past the slider ends (a
                        // wheel zoomed deeper); the slider pins there.
                        _ => (*view_z).clamp(-1.0, 1.0),
                    };
                    let on_input = {
                        let on_set_view = on_set_view.clone();
                        Callback::from(move |e: web_sys::InputEvent| {
                            if let Some(el) = e
                                .target()
                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                            {
                                if let Ok(v) = el.value().parse::<f64>() {
                                    on_set_view.emit((axis, v));
                                }
                            }
                        })
                    };
                    let reset = {
                        let on_reset_view = on_reset_view.clone();
                        Callback::from(move |_: web_sys::MouseEvent| on_reset_view.emit(axis))
                    };
                    html! {
                        <span class="tune">
                            { tune_reset(tip, match axis {
                                "h" => rot_h_icon(),
                                "v" => rot_v_icon(),
                                _ => zoom_icon(),
                            }, reset) }
                            <input
                                type="range"
                                class="view3d-slider"
                                min="-1" max="1" step="0.1"
                                value={value.to_string()}
                                title={localizer.lookup(tip)}
                                aria-label={localizer.lookup(tip)}
                                oninput={on_input}
                            />
                        </span>
                    }
                })}
            </>
        }
    };

    // ADR-0017: on mobile the menu bar folds into a hamburger whose panel
    // lists the same three menus as labeled groups. Items share the
    // desktop handlers and close the panel when activated.
    let close_hamburger = {
        let hamburger_open = hamburger_open.clone();
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            hamburger_open.set(false);
            menu_open.set(None);
        })
    };
    let mobile_item = |action: Callback<web_sys::MouseEvent>| {
        let close = close_hamburger.clone();
        Callback::from(move |e: web_sys::MouseEvent| {
            action.emit(e);
            close.emit(());
        })
    };

    // ADR-0018: clear the graph pane, curves, points of interest, 3D
    // surfaces, and any trace/animation state (the same as the `graph
    // clear` / `graph3d clear` commands, in one button).
    let on_graph_clear = {
        let graph = graph.clone();
        let pois = pois.clone();
        let hidden_surfaces = hidden_surfaces.clone();
        let hidden_curves3d = hidden_curves3d.clone();
        let surface = surface.clone();
        let curve3ds = curve3ds.clone();
        let solar = solar.clone();
        let solar_source = solar_source.clone();
        let surface3d_cell = surface3d_cell.clone();
        let slide_pane = slide_pane.clone();
        let trace = trace.clone();
        let play = play.clone();
        let play_cell = play_cell.clone();
        let live = live.clone();
        let result = result.clone();
        let localizer = localizer.clone();
        let view_h = view_h.clone();
        let view_v = view_v.clone();
        let view_z = view_z.clone();
        let spin_phase = spin_phase.clone();
        let spin_phase_cell = spin_phase_cell.clone();
        let hidden = hidden.clone();
        let view2d = view2d.clone();
        let view2d_cell = view2d_cell.clone();
        let solar_hidden = solar_hidden.clone();
        let solar_band = solar_band.clone();
        let solar_anchors = solar_anchors.clone();
        Callback::from(move |_| {
            hidden.set(Vec::new());
            hidden_surfaces.set(Vec::new());
            hidden_curves3d.set(Vec::new());
            graph.set(Vec::new());
            pois.set(Vec::new());
            surface.set(Vec::new());
            curve3ds.set(Vec::new());
            solar.set(None);
            solar_source.set(None);
            solar_hidden.set(Vec::new());
            solar_band.set(epher_core::astro::SolarBand::All);
            (*solar_anchors).borrow_mut().clear();
            *view2d_cell.borrow_mut() = None;
            view2d.set(None);
            *surface3d_cell.borrow_mut() = false;
            trace.set(None);
            // Mobile (ADR-0035): the pane is empty now, slide the view
            // back to the calculator.
            if mobile_layout() {
                slide_pane.emit("calc-pane");
            }
            play.set(None);
            *play_cell.borrow_mut() = None;
            *live.borrow_mut() = GraphLive::default();
            view_h.set(0.0);
            view_v.set(0.0);
            *view_z_cell.borrow_mut() = 0.0;
            view_z.set(0.0);
            spin_phase.set((0.0, 0.0));
            *spin_phase_cell.borrow_mut() = (0.0, 0.0);
            result.set(localizer.lookup("graph-cleared"));
        })
    };

    // ADR-0018: the in-app user guide; the same markdown the website
    // guide pages are built from, rendered for the current language.
    let on_open_guide = {
        let guide_open = guide_open.clone();
        Callback::from(move |_: web_sys::MouseEvent| guide_open.set(true))
    };
    let on_close_guide = {
        let guide_open = guide_open.clone();
        Callback::from(move |_: web_sys::MouseEvent| guide_open.set(false))
    };

    // File → Quit (ADR-0023): the desktop shell exits its process; a
    // browser tab can only ask the browser, which refuses for tabs it did
    // not open, after a moment still on screen, say so honestly.
    let on_quit = {
        let result = result.clone();
        let localizer = localizer.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
            if bridge == Bridge::Tauri {
                spawn_local(async move { bridge.quit().await });
            } else {
                if let Some(w) = web_sys::window() {
                    let _ = w.close();
                }
                let result = result.clone();
                let localizer = localizer.clone();
                spawn_local(async move {
                    gloo_timers::future::sleep(std::time::Duration::from_millis(300)).await;
                    result.set(localizer.lookup("quit-tab-hint"));
                });
            }
        })
    };

    // Native menu behavior (ADR-0023): a click anywhere outside the menu
    // bar closes the open menu, like every desktop menubar. Inside the
    // bar, the button handlers own the toggle, so this only watches the
    // outside.
    let menubar_ref = use_node_ref();
    {
        let menu_open = menu_open.clone();
        let menubar_ref = menubar_ref.clone();
        use_effect_with((), move |_| {
            let menu_open = menu_open.clone();
            let menu_open_cell = menu_open_cell.clone();
            let menubar_ref = menubar_ref.clone();
            let window = web_sys::window().expect("window");
            let callback: Rc<Closure<dyn FnMut(web_sys::Event)>> =
                Rc::new(Closure::new(move |e: web_sys::Event| {
                    if menu_open_cell.borrow().is_none() {
                        return;
                    }
                    let inside = e
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                        .and_then(|el| {
                            menubar_ref
                                .cast::<web_sys::Element>()
                                .map(|bar| bar.contains(Some(&el)))
                        })
                        .unwrap_or(false);
                    if !inside {
                        menu_open.set(None);
                    }
                }));
            window
                .add_event_listener_with_callback(
                    "mousedown",
                    callback.as_ref().as_ref().unchecked_ref(),
                )
                .expect("mousedown listener");
            // The destructor keeps the closure alive and removes it on
            // unmount. Raw web-sys rather than gloo-events: the app's
            // unified gloo build does not deliver raw DOM events to
            // EventListener callbacks (ADR-0023).
            let window = window.clone();
            let cb = callback.clone();
            move || {
                let _ = window.remove_event_listener_with_callback(
                    "mousedown",
                    cb.as_ref().as_ref().unchecked_ref(),
                );
            }
        });
    }

    // The brand link to epher.org. In the desktop shell the webview must
    // not navigate away, the calculator app would be gone with no way
    // back, so the click rides the shell's OS opener command; the
    // browser PWA follows the anchor's href like any link.
    let on_brand_click = {
        Callback::from(move |e: web_sys::MouseEvent| {
            if bridge == Bridge::Tauri {
                e.prevent_default();
                bridge.open_external(BRAND_URL);
            }
        })
    };

    html! {
        <main class="epher">
            <h1 class="visually-hidden">{ localizer.lookup("app-name") }</h1>
            <header class="topbar">
                {
                    // File → Open history / Open script: two real file
                    // pickers, hidden from the tab order (reached through
                    // the menu items).
                    html! {
                        <>
                            <input
                                type="file"
                                class="visually-hidden-file"
                                ref={file_ref.clone()}
                                onchange={on_script_chosen}
                                tabindex="-1"
                                aria-hidden="true"
                            />
                        </>
                    }
                }
                // The brand on the mobile top line: the mark beside the
                // word, to the left of the pane switch so Calculator
                // stays the centre link of the three. Hidden at the
                // desktop breakpoint, where the rail's own brand item
                // takes over.
                <a class="brand-link" href={BRAND_URL} onclick={{
                    let close_hamburger = close_hamburger.clone();
                    let on_brand_click = on_brand_click.clone();
                    Callback::from(move |e: web_sys::MouseEvent| {
                        close_hamburger.emit(());
                        on_brand_click.emit(e);
                    })
                }}>
                    { brand_icon() }
                    <span>{"epher"}</span>
                </a>
                <nav
                    class="menubar"
                    role="menubar"
                    aria-orientation="vertical"
                    aria-label={localizer.lookup("menu")}
                    ref={menubar_ref.clone()}
                    onkeydown={{
                        let menu_open = menu_open.clone();
                        Callback::from(move |e: web_sys::KeyboardEvent| {
                            if e.key() == "Escape" {
                                menu_open.set(None);
                            }
                        })
                    }}
                >
                    // The rail's brand item at the top of the vertical
                    // menu: the mark over the word, linking to the
                    // project site.
                    <a
                        class="menu-brand"
                        role="menuitem"
                        href={BRAND_URL}
                        onclick={{
                            let menu_open = menu_open.clone();
                            let on_brand_click = on_brand_click.clone();
                            Callback::from(move |e: web_sys::MouseEvent| {
                                menu_open.set(None);
                                on_brand_click.emit(e);
                            })
                        }}
                    >
                        { brand_icon() }
                        <span class="menu-brand-name">{"epher"}</span>
                    </a>
                    <div class="menu">
                        <button
                            type="button"
                            role="menuitem"
                            aria-haspopup="menu"
                            aria-expanded={(*menu_open == Some("file")).to_string()}
                            aria-label={localizer.lookup("menu-file")}
                            title={localizer.lookup("menu-file")}
                            class={if *menu_open == Some("file") { "menu-top open" } else { "menu-top" }}
                            onclick={{
                                let menu_open = menu_open.clone();
                                Callback::from(move |_| menu_open.set(if *menu_open == Some("file") { None } else { Some("file") }))
                            }}
                        >
                            { menu_icon(ICON_FILE) }
                        </button>
                        {
                            if *menu_open == Some("file") {
                                html! {
                                    <div class="menu-drop" role="menu" aria-label={localizer.lookup("menu-file")}>
                                        <button type="button" role="menuitem" class="menu-item"
                                            onclick={Callback::from({
                                                let menu_open = menu_open.clone();
                                                let examples_shown = examples_shown.clone();
                                                move |_| { menu_open.set(None); examples_shown.set(true); }
                                            })}
                                        >
                                            { localizer.lookup("menu-example-scripts") }
                                        </button>
                                        <button type="button" role="menuitem" class="menu-item"
                                            onclick={Callback::from({
                                                let menu_open = menu_open.clone();
                                                let on_open_script = on_open_script.clone();
                                                move |_| { menu_open.set(None); on_open_script.emit(()); }
                                            })}
                                        >
                                            { localizer.lookup("menu-open-script") }
                                        </button>
                                        <button type="button" role="menuitem" class="menu-item" onclick={on_save_script.clone()}>
                                            { localizer.lookup("menu-save-script") }
                                        </button>
                                        <div class="menu-sep" role="separator"></div>
                                        <button type="button" role="menuitem" class="menu-item"
                                            onclick={Callback::from({
                                                let menu_open = menu_open.clone();
                                                let on_quit = on_quit.clone();
                                                move |e: web_sys::MouseEvent| { menu_open.set(None); on_quit.emit(e); }
                                            })}
                                        >
                                            { localizer.lookup("menu-quit") }
                                        </button>
                                    </div>
                                }
                            } else { html! {} }
                        }
                    </div>
                    <div class="menu">
                        <button
                            type="button"
                            role="menuitem"
                            aria-haspopup="menu"
                            aria-expanded={(*menu_open == Some("edit")).to_string()}
                            aria-label={localizer.lookup("menu-edit")}
                            title={localizer.lookup("menu-edit")}
                            class={if *menu_open == Some("edit") { "menu-top open" } else { "menu-top" }}
                            onclick={{
                                let menu_open = menu_open.clone();
                                Callback::from(move |_| menu_open.set(if *menu_open == Some("edit") { None } else { Some("edit") }))
                            }}
                        >
                            { menu_icon(ICON_EDIT) }
                        </button>
                        {
                            if *menu_open == Some("edit") {
                                html! {
                                    <div class="menu-drop" role="menu" aria-label={localizer.lookup("menu-edit")}>
                                        <button type="button" role="menuitem" class="menu-item" onclick={Callback::from({
                                            let menu_open = menu_open.clone();
                                            let on_cut = on_cut.clone();
                                            move |e: web_sys::MouseEvent| { menu_open.set(None); on_cut.emit(e); }
                                        })}>
                                            { localizer.lookup("menu-cut") }
                                        </button>
                                        <button type="button" role="menuitem" class="menu-item" onclick={Callback::from({
                                            let menu_open = menu_open.clone();
                                            let on_copy = on_copy.clone();
                                            move |e: web_sys::MouseEvent| { menu_open.set(None); on_copy.emit(e); }
                                        })}>
                                            { localizer.lookup("menu-copy") }
                                        </button>
                                        <button type="button" role="menuitem" class="menu-item" onclick={Callback::from({
                                            let menu_open = menu_open.clone();
                                            let on_paste = on_paste.clone();
                                            move |e: web_sys::MouseEvent| { menu_open.set(None); on_paste.emit(e); }
                                        })}>
                                            { localizer.lookup("menu-paste") }
                                        </button>
                                    </div>
                                }
                            } else { html! {} }
                        }
                    </div>
                    <div class="menu">
                        <button
                            type="button"
                            role="menuitem"
                            aria-haspopup="menu"
                            aria-expanded={(*menu_open == Some("help")).to_string()}
                            aria-label={localizer.lookup("menu-help")}
                            title={localizer.lookup("menu-help")}
                            class={if *menu_open == Some("help") { "menu-top open" } else { "menu-top" }}
                            onclick={{
                                let menu_open = menu_open.clone();
                                Callback::from(move |_| menu_open.set(if *menu_open == Some("help") { None } else { Some("help") }))
                            }}
                        >
                            { menu_icon(ICON_HELP) }
                        </button>
                        {
                            if *menu_open == Some("help") {
                                html! {
                                    <div class="menu-drop" role="menu" aria-label={localizer.lookup("menu-help")}>
                                        <button type="button" role="menuitem" class="menu-item"
                                            onclick={Callback::from({
                                                let menu_open = menu_open.clone();
                                                let on_open_guide = on_open_guide.clone();
                                                move |e: web_sys::MouseEvent| { menu_open.set(None); on_open_guide.emit(e); }
                                            })}
                                        >
                                            { localizer.lookup("menu-guide") }
                                        </button>
                                        <button type="button" role="menuitem" class="menu-item"
                                            onclick={Callback::from({
                                                let menu_open = menu_open.clone();
                                                let constants_open = constants_open.clone();
                                                move |_| {
                                                    menu_open.set(None);
                                                    constants_open.set(true);
                                                }
                                            })}
                                        >
                                            { localizer.lookup("menu-constants") }
                                        </button>
                                    </div>
                                }
                            } else { html! {} }
                        }
                    </div>
                    <div class="menu">
                        <button
                            type="button"
                            role="menuitem"
                            aria-haspopup="menu"
                            aria-expanded={(*menu_open == Some("settings")).to_string()}
                            aria-label={localizer.lookup("menu-settings")}
                            title={localizer.lookup("menu-settings")}
                            class={if *menu_open == Some("settings") { "menu-top open" } else { "menu-top" }}
                            onclick={{
                                let menu_open = menu_open.clone();
                                Callback::from(move |_| menu_open.set(if *menu_open == Some("settings") { None } else { Some("settings") }))
                            }}
                        >
                            { menu_icon(ICON_SETTINGS) }
                        </button>
                        {
                            if *menu_open == Some("settings") {
                                html! {
                                    <div class="menu-drop wide" role="menu" aria-label={localizer.lookup("menu-settings")}>
                                        <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-theme") }</p>
                                        { for crate::THEME_CHOICES.map(|name| {
                                            let label = match name {
                                                "system" => localizer.lookup("theme-system"),
                                                "light" => localizer.lookup("theme-light"),
                                                "night" => localizer.lookup("theme-night"),
                                                _ => localizer.lookup("theme-dark"),
                                            };
                                            let checked = *theme == name;
                                            html! {
                                                <button type="button" role="menuitemradio" class="menu-item"
                                                    aria-checked={checked.to_string()}
                                                    onclick={Callback::from({
                                                        let menu_open = menu_open.clone();
                                                        let on_set_theme = on_set_theme.clone();
                                                        let name = name.to_string();
                                                        move |_| { on_set_theme.emit(name.clone()); menu_open.set(None); }
                                                    })}
                                                >
                                                    <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                                    { label }
                                                </button>
                                            }
                                        }) }
                                        <div class="menu-sep" role="separator"></div>
                                        <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-language") }</p>
                                        { for epher_i18n::SUPPORTED_LOCALES.iter().map(|code| {
                                            let checked = localizer.locale() == *code;
                                            html! {
                                                <button type="button" role="menuitemradio" class="menu-item"
                                                    aria-checked={checked.to_string()}
                                                    onclick={Callback::from({
                                                        let menu_open = menu_open.clone();
                                                        let on_set_language = on_set_language.clone();
                                                        let code = code.to_string();
                                                        move |_| { on_set_language.emit(code.clone()); menu_open.set(None); }
                                                    })}
                                                >
                                                    <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                                    { native_language_name(code) }
                                                </button>
                                            }
                                        }) }
                                        <div class="menu-sep" role="separator"></div>
                                        <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-results") }</p>
                                        { for [true, false].map(|on| {
                                            let checked = display_prefs.exact_fractions == on;
                                            let label = if on { localizer.lookup("results-on") } else { localizer.lookup("results-off") };
                                            html! {
                                                <button type="button" role="menuitemradio" class="menu-item"
                                                    aria-checked={checked.to_string()}
                                                    onclick={Callback::from({
                                                        let menu_open = menu_open.clone();
                                                        let on_set_display = on_set_display.clone();
                                                        let display_prefs = display_prefs.clone();
                                                        move |_| {
                                                            let mut p = *display_prefs;
                                                            p.exact_fractions = on;
                                                            on_set_display.emit(p);
                                                            menu_open.set(None);
                                                        }
                                                    })}
                                                >
                                                    <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                                    { format!("{}: {}", localizer.lookup("results-fractions"), label) }
                                                </button>
                                            }
                                        }) }
                                        { for [Notation::Auto, Notation::Scientific, Notation::Engineering].map(|notation| {
                                            let checked = display_prefs.notation == notation;
                                            let label = match notation {
                                                Notation::Auto => localizer.lookup("results-auto"),
                                                Notation::Scientific => localizer.lookup("results-scientific"),
                                                Notation::Engineering => localizer.lookup("results-engineering"),
                                            };
                                            html! {
                                                <button type="button" role="menuitemradio" class="menu-item"
                                                    aria-checked={checked.to_string()}
                                                    onclick={Callback::from({
                                                        let menu_open = menu_open.clone();
                                                        let on_set_display = on_set_display.clone();
                                                        let display_prefs = display_prefs.clone();
                                                        move |_| {
                                                            let mut p = *display_prefs;
                                                            p.notation = notation;
                                                            on_set_display.emit(p);
                                                            menu_open.set(None);
                                                        }
                                                    })}
                                                >
                                                    <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                                    { label }
                                                </button>
                                            }
                                        }) }
                                        { for [true, false].map(|on| {
                                            let checked = display_prefs.separators == on;
                                            let label = if on { localizer.lookup("results-on") } else { localizer.lookup("results-off") };
                                            html! {
                                                <button type="button" role="menuitemradio" class="menu-item"
                                                    aria-checked={checked.to_string()}
                                                    onclick={Callback::from({
                                                        let menu_open = menu_open.clone();
                                                        let on_set_display = on_set_display.clone();
                                                        let display_prefs = display_prefs.clone();
                                                        move |_| {
                                                            let mut p = *display_prefs;
                                                            p.separators = on;
                                                            on_set_display.emit(p);
                                                            menu_open.set(None);
                                                        }
                                                    })}
                                                >
                                                    <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                                    { format!("{}: {}", localizer.lookup("results-separators"), label) }
                                                </button>
                                            }
                                        }) }
                                    </div>
                                }
                            } else { html! {} }
                        }
                    </div>
                </nav>
                <nav class="pane-switch">
                    <button
                        type="button"
                        aria-pressed={(*active_pane == "calc").to_string()}
                        aria-label={localizer.lookup("calc-pane")}
                        onclick={{
                            let scroll_pane = scroll_pane.clone();
                            Callback::from(move |_| scroll_pane.emit("calc-pane"))
                        }}
                    >
                        { localizer.lookup("calc-pane") }
                    </button>                    <button
                        type="button"
                        aria-pressed={(*active_pane == "graph").to_string()}
                        aria-label={localizer.lookup("result-pane")}
                        onclick={{
                            let scroll_pane = scroll_pane.clone();
                            Callback::from(move |_| scroll_pane.emit("graph-pane"))
                        }}
                    >
                        { localizer.lookup("result-pane") }
                    </button>
                </nav>
                <button
                    type="button"
                    class="hamburger-btn"
                    aria-label={localizer.lookup("menu")}
                    aria-haspopup="menu"
                    aria-expanded={hamburger_open.to_string()}
                    onclick={{
                        let hamburger_open = hamburger_open.clone();
                        Callback::from(move |_| hamburger_open.set(!*hamburger_open))
                    }}
                >
                    {"\u{2630}"}
                </button>
                {
                    if *hamburger_open {
                        html! {
                            <div
                                id="mobile-menu"
                                class="mobile-menu"
                                role="menu"
                                aria-label={localizer.lookup("menu")}
                                tabindex="0"
                                onkeydown={{
                                    let hamburger_open = hamburger_open.clone();
                                    Callback::from(move |e: web_sys::KeyboardEvent| {
                                        if e.key() == "Escape" {
                                            hamburger_open.set(false);
                                        }
                                    })
                                }}
                            >
                                <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-file") }</p>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(Callback::from({
                                    let examples_shown = examples_shown.clone();
                                    move |_: web_sys::MouseEvent| examples_shown.set(true)
                                }))}>
                                    { localizer.lookup("menu-example-scripts") }
                                </button>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(Callback::from({
                                    let on_open_script = on_open_script.clone();
                                    move |_: web_sys::MouseEvent| on_open_script.emit(())
                                }))}>
                                    { localizer.lookup("menu-open-script") }
                                </button>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(on_save_script.clone())}>
                                    { localizer.lookup("menu-save-script") }
                                </button>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(on_quit.clone())}>
                                    { localizer.lookup("menu-quit") }
                                </button>
                                <div class="menu-sep" role="separator"></div>
                                <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-edit") }</p>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(on_cut.clone())}>
                                    { localizer.lookup("menu-cut") }
                                </button>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(on_copy.clone())}>
                                    { localizer.lookup("menu-copy") }
                                </button>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(on_paste.clone())}>
                                    { localizer.lookup("menu-paste") }
                                </button>
                                <div class="menu-sep" role="separator"></div>
                                <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-help") }</p>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(Callback::from({
                                    let on_open_guide = on_open_guide.clone();
                                    move |e: web_sys::MouseEvent| on_open_guide.emit(e)
                                }))}>
                                    { localizer.lookup("menu-guide") }
                                </button>
                                <button type="button" role="menuitem" class="menu-item" onclick={mobile_item(Callback::from({
                                    let constants_open = constants_open.clone();
                                    move |_: web_sys::MouseEvent| constants_open.set(true)
                                }))}>
                                    { localizer.lookup("menu-constants") }
                                </button>
                                <div class="menu-sep" role="separator"></div>
                                <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-theme") }</p>
                                { for crate::THEME_CHOICES.map(|name| {
                                    let label = match name {
                                        "system" => localizer.lookup("theme-system"),
                                        "light" => localizer.lookup("theme-light"),
                                        "night" => localizer.lookup("theme-night"),
                                        _ => localizer.lookup("theme-dark"),
                                    };
                                    let checked = *theme == name;
                                    html! {
                                        <button type="button" role="menuitemradio" class="menu-item"
                                            aria-checked={checked.to_string()}
                                            onclick={Callback::from({
                                                let on_set_theme = on_set_theme.clone();
                                                let close = close_hamburger.clone();
                                                let name = name.to_string();
                                                move |_| { on_set_theme.emit(name.clone()); close.emit(()); }
                                            })}
                                        >
                                            <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                            { label }
                                        </button>
                                    }
                                }) }
                                <div class="menu-sep" role="separator"></div>
                                <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-language") }</p>
                                { for epher_i18n::SUPPORTED_LOCALES.iter().map(|code| {
                                    let checked = localizer.locale() == *code;
                                    html! {
                                        <button type="button" role="menuitemradio" class="menu-item"
                                            aria-checked={checked.to_string()}
                                            onclick={Callback::from({
                                                let on_set_language = on_set_language.clone();
                                                let close = close_hamburger.clone();
                                                let code = code.to_string();
                                                move |_| { on_set_language.emit(code.clone()); close.emit(()); }
                                            })}
                                        >
                                            <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                            { native_language_name(code) }
                                        </button>
                                    }
                                }) }
                                <div class="menu-sep" role="separator"></div>
                                <p class="menu-group" aria-hidden="true">{ localizer.lookup("menu-results") }</p>
                                { for [true, false].map(|on| {
                                    let checked = display_prefs.exact_fractions == on;
                                    let label = if on { localizer.lookup("results-on") } else { localizer.lookup("results-off") };
                                    html! {
                                        <button type="button" role="menuitemradio" class="menu-item"
                                            aria-checked={checked.to_string()}
                                            onclick={Callback::from({
                                                let display_prefs = display_prefs.clone();
                                                let on_set_display = on_set_display.clone();
                                                let close = close_hamburger.clone();
                                                move |_| {
                                                    let mut p = *display_prefs;
                                                    p.exact_fractions = on;
                                                    on_set_display.emit(p);
                                                    close.emit(());
                                                }
                                            })}
                                        >
                                            <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                            { format!("{}: {}", localizer.lookup("results-fractions"), label) }
                                        </button>
                                    }
                                }) }
                                { for [Notation::Auto, Notation::Scientific, Notation::Engineering].map(|notation| {
                                    let checked = display_prefs.notation == notation;
                                    let label = match notation {
                                        Notation::Auto => localizer.lookup("results-auto"),
                                        Notation::Scientific => localizer.lookup("results-scientific"),
                                        Notation::Engineering => localizer.lookup("results-engineering"),
                                    };
                                    html! {
                                        <button type="button" role="menuitemradio" class="menu-item"
                                            aria-checked={checked.to_string()}
                                            onclick={Callback::from({
                                                let display_prefs = display_prefs.clone();
                                                let on_set_display = on_set_display.clone();
                                                let close = close_hamburger.clone();
                                                move |_| {
                                                    let mut p = *display_prefs;
                                                    p.notation = notation;
                                                    on_set_display.emit(p);
                                                    close.emit(());
                                                }
                                            })}
                                        >
                                            <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                            { label }
                                        </button>
                                    }
                                }) }
                                { for [true, false].map(|on| {
                                    let checked = display_prefs.separators == on;
                                    let label = if on { localizer.lookup("results-on") } else { localizer.lookup("results-off") };
                                    html! {
                                        <button type="button" role="menuitemradio" class="menu-item"
                                            aria-checked={checked.to_string()}
                                            onclick={Callback::from({
                                                let display_prefs = display_prefs.clone();
                                                let on_set_display = on_set_display.clone();
                                                let close = close_hamburger.clone();
                                                move |_| {
                                                    let mut p = *display_prefs;
                                                    p.separators = on;
                                                    on_set_display.emit(p);
                                                    close.emit(());
                                                }
                                            })}
                                        >
                                            <span class="menu-check" aria-hidden="true">{ if checked { "\u{2713}" } else { "" } }</span>
                                            { format!("{}: {}", localizer.lookup("results-separators"), label) }
                                        </button>
                                    }
                                }) }
                            </div>
                        }
                    } else {
                        html! {}
                    }
                }
            </header>
            <div class="panes" id="panes" onscroll={on_panes_scroll} ontouchstart={on_panes_touch}>
                <section class="pane" id="calc-pane">
                    {
                        if *show_install_cli {
                            html! {
                                <button
                                    type="button"
                                    class="install-cli"
                                    onclick={on_install_cli}
                                >
                                    { localizer.lookup("install-cli") }
                                </button>
                            }
                        } else {
                            html! {}
                        }
                    }
                    <form ref={form_ref.clone()} onsubmit={on_submit}>
                        <textarea
                            ref={input_ref.clone()}
                            rows="1"
                            placeholder={localizer.lookup("entry-placeholder")}
                            value={(*input).clone()}
                            oninput={on_input}
                            onkeydown={on_keydown}
                            autofocus={true}
                            aria-label={localizer.lookup("entry-label")}
                            aria-invalid={if is_error { "true" } else { "false" }}
                            aria-describedby={if is_error { "epher-result" } else { "" }}
                            aria-controls={if autocomplete.is_some() { "epher-autocomplete" } else { "" }}
                            aria-activedescendant={(*autocomplete)
                                .as_ref()
                                .map(|ac| format!("epher-ac-{}", ac.selected))
                                .unwrap_or_default()}
                        />
                        {
                            // The suggestion list (ADR-0042): a combobox under
                            // the entry. Focus never leaves the textarea - the
                            // arrows move the highlight, Enter/Tab accept,
                            // Escape closes, and a click accepts without
                            // stealing focus (the mousedown is suppressed for
                            // that reason). It lives inside the form so the
                            // CSS can anchor it just below the entry.
                            if let Some(ac) = (*autocomplete).clone() {
                                html! {
                                    <ul
                                        class="autocomplete"
                                        id="epher-autocomplete"
                                        role="listbox"
                                        aria-label={localizer.lookup("autocomplete-label")}
                                    >
                                        { for ac.items.iter().enumerate().map(|(i, item)| {
                                            let selected = i == ac.selected;
                                            let item_name = item.name.clone();
                                            let autocomplete_for_click = autocomplete.clone();
                                            let input_for_click = input.clone();
                                            let input_ref_for_click = input_ref.clone();
                                            let on_pick = Callback::from(move |e: MouseEvent| {
                                                e.prevent_default();
                                                if let Some(state) = (*autocomplete_for_click).clone() {
                                                    accept_suggestion(
                                                        &state,
                                                        state
                                                            .items
                                                            .iter()
                                                            .position(|s| s.name == item_name)
                                                            .unwrap_or(state.selected),
                                                        &input_for_click,
                                                        &input_ref_for_click,
                                                        &autocomplete_for_click,
                                                    );
                                                }
                                            });
                                            html! {
                                                <li
                                                    key={item.name.clone()}
                                                    id={format!("epher-ac-{i}")}
                                                    role="option"
                                                    class={if selected { "selected" } else { "" }}
                                                    aria-selected={selected.to_string()}
                                                    onmousedown={Callback::from(
                                                        |e: MouseEvent| e.prevent_default(),
                                                    )}
                                                    onclick={on_pick}
                                                >
                                                    <span class="ac-name">{ item.name.clone() }</span>
                                                    if !item.hint.is_empty() {
                                                        <span class="ac-hint">{ item.hint.clone() }</span>
                                                    }
                                                </li>
                                            }
                                        }) }
                                    </ul>
                                }
                            } else {
                                html! {}
                            }
                        }
                    </form>
                    {
                        // A fresh session carries the examples hint
                        // (ADR-0077): the fleet is installed, this line is
                        // how a new user learns it. The count comes from
                        // the compile-time catalog, so it never drifts.
                        if input.is_empty() && result.is_empty() {
                            let n = epher_scripts_catalog::count().to_string();
                            html! {
                                <p class="examples-hint" role="note">
                                    { localizer.lookup_args("web-examples-hint", &[("n", n.as_str())]) }
                                </p>
                            }
                        } else {
                            html! {}
                        }
                    }
                    <div class="answer">
                        <span class="visually-hidden" id="answer-label">
                            { localizer.lookup("answer") }
                        </span>
                        <div class="answer-row">
                        {
                            // Copy the answer (ADR-0057): one copy icon
                            // just left of the answer, present only while
                            // an answer is on screen. It answers a press
                            // with a check, then returns to the copy mark.
                            if answer_fits(&result) && !result.is_empty() {
                                html! {
                                    <button
                                        type="button"
                                        class="icon-btn copy-answer"
                                        title={ if *answer_copied { localizer.lookup("answer-copied") } else { localizer.lookup("answer-copy") } }
                                        aria-label={ if *answer_copied { localizer.lookup("answer-copied") } else { localizer.lookup("answer-copy") } }
                                        onclick={on_copy_answer.clone()}
                                    >
                                        { if *answer_copied { check_icon() } else { copy_icon() } }
                                    </button>
                                }
                            } else {
                                html! {}
                            }
                        }
                        <div
                            id="epher-result"
                            class="result"
                            role="status"
                            aria-live="polite"
                            aria-labelledby="answer-label"
                            tabindex="0"
                        >
                            {
                                // The armed guard speaks here (ADR-0094
                                // amendment): the live region announces
                                // the armed action, and any interaction
                                // but the confirmation cancels it and
                                // brings the previous answer back.
                                if let Some(gesture) = *armed_destructive.borrow() {
                                    html! { <p class="guard-line">{ match gesture {
                                        DestructiveGesture::ClearHistory => localizer.lookup("web-guard-clear"),
                                        DestructiveGesture::Reset => localizer.lookup("web-guard-reset"),
                                    } }</p> }
                                } else if answer_fits(&result) {
                                    html! { { for answer_items(&result) } }
                                } else {
                                    html! {}
                                }
                            }
                        </div>
                        </div>
                    </div>
                    <section class="history-box" tabindex="0" aria-label={localizer.lookup("history")} ref={history_box_ref.clone()}>
                        <div class="history-head">
                            // The trash (ADR-0041, ADR-0055 layout): the
                            // icon sits LEFT of the heading, the same
                            // command the icon's tooltip names (Ctrl+L in
                            // the terminal).
                            <button
                                type="button"
                                class="icon-btn clear-history"
                                title={localizer.lookup("clear-history")}
                                aria-label={localizer.lookup("clear-history")}
                                onclick={on_clear_history}
                            >
                                { trash_icon() }
                            </button>
                            <h2>{ localizer.lookup("history") }</h2>
                        </div>
                        <ul class="history">
                            { for session.history().iter().rev().enumerate().map(|(display_idx, h)| {
                                // The history walk (ADR-0093): the row the arrows
                                // recalled wears the highlight, the list's
                                // feedback while the entry is walked from the
                                // keyboard; the highlight goes with the walk.
                                let recalled = recalled_row(&recall, &input) == Some(display_idx);
                                // Clickable history (ADR-0027): picking a
                                // line loads it into the entry, replacing
                                // whatever is there, for editing and
                                // re-running, the same gesture the TUI's
                                // history focus mode offers.
                                let on_pick = {
                                    let input = input.clone();
                                    let input_ref = input_ref.clone();
                                    let cursor_cell = cursor_cell.clone();
                                    let line = h.expr.clone();
                                    Callback::from(move |_| {
                                        // ADR-0031: the pick loads the
                                        // expression, the recorded
                                        // answer stays out of the
                                        // input so the user can edit and
                                        // re-run it; the record keeps
                                        // the two apart (ADR-0097).
                                        let expr = line.clone();
                                        input.set(expr.clone());
                                        // The load puts the cursor at the
                                        // end of the expression (ADR-0035).
                                        *cursor_cell.borrow_mut() =
                                    (expr.chars().count(), expr.chars().count());
                                        // ADR-0035: on touch layouts the pick
                                        // loads the line without summoning
                                        // the device keyboard, only a touch
                                        // inside the entry opens it. Desktop
                                        // keeps ADR-0016's focus return.
                                        if !mobile_layout() {
                                            if let Some(ta) =
                                                input_ref.cast::<web_sys::HtmlTextAreaElement>()
                                            {
                                                let _ = ta.focus();
                                            }
                                        }
                                    })
                                };
                                // Share (ADR-0038): the OS share sheet with
                                // an app link carrying this line's
                                // expression - the same contents a pick
                                // loads. The icon sits left of the item.
                                let on_share = on_share.clone();
                                let line = h.expr.clone();
                                html! {
                                    <li
                                        class={classes!("history-row", recalled.then_some("recalled"))}
                                        aria-current={if recalled { "true" } else { "false" }}
                                    >
                                        <button
                                            type="button"
                                            class="icon-btn share-btn"
                                            aria-label={localizer.lookup("share-item")}
                                            title={localizer.lookup("share-item")}
                                            onclick={Callback::from(move |_| on_share.emit(line.clone()))}
                                        >
                                            { share_icon() }
                                        </button>
                                        <button type="button" class="history-item" onclick={on_pick}>{ h.display() }</button>
                                    </li>
                                }
                            }) }
                        </ul>
                    </section>
                    // The drawer (ADR-0060, amended drag-only): the grab
                    // bar rides the rule above the keypad; dragging it
                    // down docks the keypad away and hands its height to
                    // the history list; dragging up brings it back to
                    // this exact place. There is no click path; the bar
                    // is a plain div, not a button, and only a drag
                    // moves it. The clip animates the height; the
                    // section below is untouched.
                    <div class="keypad-drawer" data-open={(*keypad_open).to_string()} ref={keypad_drawer_ref.clone()}>
                        <div
                            class="keypad-grab"
                            onpointerdown={on_grab_down}
                            onpointermove={on_grab_move}
                            onpointerup={on_grab_end.clone()}
                            onpointercancel={on_grab_end}
                        >
                            <span class="keypad-grab-pill" aria-hidden="true"></span>
                        </div>
                        <div class="keypad-clip">
                    <section class="keypad" aria-label={localizer.lookup("keypad")}>
                        // The hints row (ADR-0039): the tab list plus the
                        // hints toggle, a sibling OUTSIDE the tablist (a
                        // non-tab button inside role="tablist" breaks the
                        // ARIA tabs pattern).
                        <div class="keypad-top">
                            <div class="keypad-tabs" role="tablist" aria-label={localizer.lookup("keypad")}>
                                { for TABS.iter().map(|t| {
                                    let on_tab = {
                                        let key_tab = key_tab.clone();
                                        let id = t.id;
                                        Callback::from(move |_| key_tab.set(id.to_string()))
                                    };
                                    html! {
                                        <button
                                            type="button"
                                            role="tab"
                                            id={format!("keypad-tab-{}", t.id)}
                                            aria-selected={(*key_tab == t.id).to_string()}
                                            aria-controls="keypad-panel"
                                            aria-label={localizer.lookup(t.i18n)}
                                            onclick={on_tab}
                                        >
                                            { t.label }
                                        </button>
                                    }
                                }) }
                            </div>
                            <button
                                type="button"
                                class="keypad-hints-btn"
                                aria-pressed={(*show_key_hints).to_string()}
                                aria-label={localizer.lookup("keypad-hints")}
                                title={localizer.lookup("keypad-hints")}
                                onclick={
                                    let show_key_hints = show_key_hints.clone();
                                    Callback::from(move |_| show_key_hints.set(!*show_key_hints))
                                }
                            >{ "?" }</button>
                        </div>
                        // The hint bar (ADR-0039): pointer hover and
                        // keyboard focus both speak here, one line, no
                        // floating tooltip to clip inside the scrolling
                        // grid. aria-hidden: screen readers announce the
                        // key's aria-label directly instead.
                        <div class="keypad-hint-bar" aria-hidden="true">
                            { if key_hint_bar.is_empty() {
                                localizer.lookup("keypad-hint-idle")
                            } else {
                                (*key_hint_bar).clone()
                            } }
                        </div>
                        <div
                            class={if *show_key_hints { "keypad-grid show-hints" } else { "keypad-grid" }}
                            role="tabpanel"
                            id="keypad-panel"
                            // The key recreates the panel per tab, so a
                            // bank change starts scrolled to the top
                            // instead of inheriting the old scroll.
                            key={(*key_tab).clone()}
                            aria-labelledby={format!("keypad-tab-{}", (*key_tab).as_str())}
                        >
                            { for TABS.iter()
                                .find(|t| t.id == *key_tab)
                                .map(|t| t.keys.iter().map(|k| {
                                    let on_key = {
                                        let on_keypad = on_keypad.clone();
                                        let act = k.act;
                                        Callback::from(move |_| on_keypad.emit(act))
                                    };
                                    // The hint text joins the aria-label, so
                                    // screen readers hear "jd: Julian Day of
                                    // a moment" when the key takes focus;
                                    // the caption span is aria-hidden (the
                                    // label already says it).
                                    let hint = if k.hint.is_empty() {
                                        String::new()
                                    } else {
                                        localizer.lookup(k.hint)
                                    };
                                    let aria = if hint.is_empty() {
                                        k.label.to_string()
                                    } else {
                                        format!("{}: {}", k.label, hint)
                                    };
                                    // The bar callbacks are explicit per event:
                                    // hover is a MouseEvent, focus a
                                    // FocusEvent.
                                    let bar_hover = {
                                        let key_hint_bar = key_hint_bar.clone();
                                        let hint = hint.clone();
                                        let label = k.label.to_string();
                                        Callback::from(move |_: web_sys::MouseEvent| {
                                            if !hint.is_empty() {
                                                key_hint_bar.set(format!("{}: {}", label, hint));
                                            }
                                        })
                                    };
                                    let bar_focus = {
                                        let key_hint_bar = key_hint_bar.clone();
                                        let hint = hint.clone();
                                        let label = k.label.to_string();
                                        Callback::from(move |_: web_sys::FocusEvent| {
                                            if !hint.is_empty() {
                                                key_hint_bar.set(format!("{}: {}", label, hint));
                                            }
                                        })
                                    };
                                    let bar_leave = {
                                        let key_hint_bar = key_hint_bar.clone();
                                        Callback::from(
                                            move |_: web_sys::MouseEvent| key_hint_bar.set(String::new()),
                                        )
                                    };
                                    let bar_blur = {
                                        let key_hint_bar = key_hint_bar.clone();
                                        Callback::from(
                                            move |_: web_sys::FocusEvent| key_hint_bar.set(String::new()),
                                        )
                                    };
                                    let class = format!(
                                        "keypad-btn{}{}",
                                        if *show_key_hints { " show-hint" } else { "" },
                                        if k.cls.is_empty() {
                                            String::new()
                                        } else {
                                            format!(" {}", k.cls)
                                        }
                                    );
                                    html! {
                                        <button
                                            type="button"
                                            class={class}
                                            aria-label={aria}
                                            onmousedown={on_key_capture.clone()}
                                            onclick={on_key}
                                            onmouseover={bar_hover}
                                            onfocus={bar_focus}
                                            onmouseleave={bar_leave}
                                            onblur={bar_blur}
                                        >
                                            { k.label }
                                            if *show_key_hints && !hint.is_empty() {
                                                <span class="keypad-hint" aria-hidden="true">{ hint }</span>
                                            }
                                        </button>
                                    }
                                }).collect::<Vec<Html>>())
                                .unwrap_or_default() }
                        </div>
                    </section>
                        </div>
                    </div>
                </section>
                <section class="pane" id="graph-pane" aria-label={localizer.lookup("result-pane")}>
                    {
                        // The result transcript (ADR-0056): a long answer -
                        // a pasted script's transcript, a table, a long
                        // number - renders here, one answer per line, where
                        // the pane can give it room. Short single answers
                        // stay on the answer line under the entry; graphs
                        // and curves share this pane as before.
                        //
                        // The pane re-renders what it receives (ADR-0078):
                        // setup echoes dim, the final labeled line carries
                        // the answer's weight, verdicts wear a check, a
                        // matrix becomes a grid, and a long list folds
                        // behind an "n more" disclosure. Copy always sends
                        // the original text.
                        if !result.is_empty() && !answer_fits(&result) {
                            let views = pane_line_views(
                                &result,
                                ANSWER_SEP,
                                *short_digits,
                                display_prefs.separators,
                            );
                            let answers = result
                                .split(ANSWER_SEP)
                                .filter(|p| !p.is_empty())
                                .count();
                            // The macOS desktop shell announces through the OS
                            // screen-reader channel (issue #345): the live region goes
                            // silent there so the answer is spoken once, not twice.
                            // Browsers keep the live region (Safari announces it; the
                            // PWA audit pins it). Only a shell that exposes the
                            // announce command qualifies: an older shell keeps the
                            // live region and the focus fallback.
                            let shell_announces =
                                live_region_is_silent() && Bridge::detect() == Bridge::Tauri;
                            html! {
                                <section class="pane-result" role="status" aria-live={if shell_announces { "off" } else { "polite" }} aria-atomic="true">
                                    <button
                                        type="button"
                                        class="icon-btn copy-answer"
                                        title={ if *answer_copied { localizer.lookup("answer-copied") } else { localizer.lookup("answer-copy") } }
                                        aria-label={ if *answer_copied { localizer.lookup("answer-copied") } else { localizer.lookup("answer-copy") } }
                                        onclick={on_copy_answer.clone()}
                                    >
                                        { if *answer_copied { check_icon() } else { copy_icon() } }
                                    </button>
                                    <div class="pane-content">
                                    <div class="pane-meta">
                                        <span class="answers-count">{ localizer.lookup_args("answers-count", &[("n", &answers.to_string())]) }</span>
                                        <button
                                            type="button"
                                            class="toggle-short"
                                            aria-pressed={(*short_digits).to_string()}
                                            title={localizer.lookup("short-numbers")}
                                            onclick={on_toggle_short.clone()}
                                        >
                                            { localizer.lookup("short-numbers") }
                                        </button>
                                    </div>
                                    <div class="pane-answers">
                                        { for views.iter().enumerate().map(|(idx, view)| {
                                                pane_answer_html(
                                                    view,
                                                    idx,
                                                    *line_copied,
                                                    expanded_lines.contains(&idx),
                                                    &localizer,
                                                    &line_copied,
                                                    &expanded_lines,
                                                )
                                            }) }
                                    </div>
                                    </div>
                                </section>
                            }
                        } else {
                            html! {}
                        }
                    }
                    {
                        // The toolbar shows for every plotting pane: 2D,
                        // 3D surfaces, 3D parametric curves (ADR-0055:
                        // the space-curve pane was missing it), and the
                        // solar system (whose sliders drive the same
                        // shared view state).
                        if !(*graph).is_empty()
                            || !(*surface).is_empty()
                            || !(*curve3ds).is_empty()
                            || (*solar).is_some()
                        {
                            html! {
                                // The pane toolbar (ADR-0023): commands and
                                // settings sit above the plot, Clear and
                                // Copy SVG as equal buttons, the graph
                                // options beside them, not scattered under
                                // it. Everything is a real labelled control.
                                <div class="graph-head">
                                    // The toolbar commands read as icons
                                    // (ADR-0040): a trash can and the copy
                                    // mark instead of two long text labels.
                                    // The names stay available to assistive
                                    // tech (aria-label) and as tooltips
                                    // (title); 44px targets keep the icon
                                    // buttons finger-friendly.
                                    <button
                                        type="button"
                                        class="icon-btn"
                                        title={localizer.lookup("graph-clear")}
                                        aria-label={localizer.lookup("graph-clear")}
                                        onclick={on_graph_clear.clone()}
                                    >
                                        { trash_icon() }
                                    </button>
                                    <button
                                        type="button"
                                        class="icon-btn"
                                        title={localizer.lookup("graph-copy")}
                                        aria-label={localizer.lookup("graph-copy")}
                                        onclick={on_copy_svg}
                                    >
                                        { copy_icon() }
                                    </button>
                                    // Save PNG (ADR-0042): the same document Copy
                                    // SVG produces, rasterized and saved through
                                    // the platform's save flow.
                                    <button
                                        type="button"
                                        class="icon-btn"
                                        title={localizer.lookup("graph-save-png")}
                                        aria-label={localizer.lookup("graph-save-png")}
                                        onclick={on_save_png.clone()}
                                    >
                                        { download_icon() }
                                    </button>
                                    // The graph options row (ADR-0020, ADR-0025):
                                    // the two points-of-interest toggles
                                    // (ADR-0019) belong to the 2D plot only, so
                                    // they render just when curves exist. Real form
                                    // controls, focusable and labelled, not menu
                                    // items, because they are adjustments, not
                                    // commands.
                                    <div class="graph-options">
                                        {
                                            if !(*graph).is_empty() {
                                                html! {
                                                    <>
                                                        <label class="graph-option">
                                                            <input type="checkbox" checked={*poi_list} onchange={Callback::from({
                                                                let on_set_poi_list = on_set_poi_list.clone();
                                                                move |e: web_sys::Event| {
                                                                    if let Some(el) = e
                                                                        .target()
                                                                        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                                    {
                                                                        on_set_poi_list.emit(el.checked());
                                                                    }
                                                                }
                                                            })} />
                                                            { localizer.lookup("graph-points") }
                                                        </label>
                                                        <label class="graph-option">
                                                            <input type="checkbox" checked={*poi_markers} onchange={Callback::from({
                                                                let on_set_poi_markers = on_set_poi_markers.clone();
                                                                move |e: web_sys::Event| {
                                                                    if let Some(el) = e
                                                                        .target()
                                                                        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                                    {
                                                                        on_set_poi_markers.emit(el.checked());
                                                                    }
                                                                }
                                                            })} />
                                                            { localizer.lookup("settings-markers") }
                                                        </label>
                                                    </>
                                                }
                                            } else {
                                                html! {}
                                            }
                                        }
                                    </div>
                                    // The 3D fine controls (ADR-0031): three sliders above
                                    // the plot, visible while any 3D pane is displayed -
                                    // surfaces and the solar system alike (the solar pane
                                    // renders from the same shared view state, so it
                                    // inherits the same controls).
                                    // Each spans −1..1, step 0.1, default 0, and updates the
                                    // plot in real time, on top of the orbit gesture.
                                </div>
                            }
                        } else {
                            html! {}
                        }
                    }
                    {
                        if let Some(data) = (*data).as_ref() {
                            let fit_caption = data.fit.map(|f| graph::fit_legend(&f));
                            let caption = data.source.trim();
                            let extra = fit_caption.as_deref();
                            html! {
                                <section class="graph">
                                    <ul class="legend">
                                        <li>
                                            <span class="swatch" aria-hidden="true"></span>
                                            { caption }
                                            {
                                                if let Some(extra) = extra {
                                                    html! { <span class="fit-caption">{ " " }{ extra }</span> }
                                                } else {
                                                    html! {}
                                                }
                                            }
                                        </li>
                                    </ul>
                                    <div class="graph-tuning">
                                        { tuning_2d.clone() }
                                    </div>
                                    <div class="plot-box">
                                        <Graph
                                            curves={Vec::new()}
                                            data={(*data).clone()}
                                            pois={Vec::new()}
                                            trace={None}
                                            markers={false}
                                            line_width={*width_2d}
                                            window={*view2d}
                                            on_trace={on_trace.clone()}
                                            on_zoom={on_zoom2d.clone()}
                                            on_key={on_trace_key.clone()}
                                            on_leave={on_trace_leave.clone()}
                                        />
                                    </div>
                                </section>
                            }
                        } else {
                            html! {}
                        }
                    }
                    {
                        if !(*graph).is_empty() {
                            html! {
                                <section class="graph">
                                    <ul class="legend">
                                        { for legend_items }
                                    </ul>
                                    <div class="graph-tuning">
                                        { tuning_2d }
                                    </div>
                                    <div class="plot-box">
                                        <Graph
                                            curves={visible_curves.clone()}
                                            data={(*data).clone()}
                                            pois={visible_pois.clone()}
                                            trace={*trace}
                                            markers={*poi_markers}
                                            line_width={*width_2d}
                                            window={*view2d}
                                            on_trace={on_trace}
                                            on_zoom={on_zoom2d}
                                            on_key={on_trace_key}
                                            on_leave={on_trace_leave}
                                        />
                                    </div>
                                    <p class="trace" role="status" aria-live="polite">
                                        { trace_text }
                                    </p>
                                    <div class="sliders">
                                        { for curve_rows }
                                    </div>
                                    {
                                        if !(*pois).is_empty() && *poi_list {
                                            let on_copy_pois = on_copy_pois.clone();
                                            html! {
                                                <>
                                                    <div class="poi-head">
                                                        <button
                                                            type="button"
                                                            class="icon-btn"
                                                            aria-label={localizer.lookup("poi-copy")}
                                                            title={localizer.lookup("poi-copy")}
                                                            onclick={on_copy_pois}
                                                        >
                                                            { copy_icon() }
                                                        </button>
                                                        <p class="poi-heading">{ localizer.lookup("graph-points") }</p>
                                                    </div>
                                                    <ul class="poi-list">
                                                        { for poi_items }
                                                    </ul>
                                                </>
                                            }
                                        } else {
                                            html! {}
                                        }
                                    }
                                </section>
                            }
                        } else {
                            html! {}
                        }
                    }
                    {
                        if let Some(scene) = (*solar).as_ref() {
                            // The solar system pane (ADR-0037): orbit
                            // curves, trails, and positioned dots through
                            // the same 3D pane, orbit and fine controls
                            // inherited (the ADR-0015 amendment). The
                            // legend's unchecked bodies (ADR-0038) stay out
                            // of the render and the aria name.
                            let shown = filter_solar_scene(scene, &solar_hidden);
                            let effective =
                                effective_view(&view, *view_h, *view_v, *view_z, *spin_phase);
                            // The frame follows the DISPLAYED bodies
                            // (ADR-0091): the pane is always just big
                            // enough for the outermost orbit still shown —
                            // the toggle handler zeroes the zoom offset so
                            // the refit lands exactly, and the frozen play
                            // box (below) carries the same fit. This
                            // supersedes the ADR-0038 amendment's
                            // hide-never-rescales rule for the solar pane;
                            // the frame still never resizes WHILE the
                            // system rotates or animates, because the fit
                            // reads the fixed orbit curves, not the moving
                            // dots. When every orbit is hidden the full
                            // scene keeps the frame around the pinned Sun
                            // (ADR-0104; the ADR-0039 amendment's framed
                            // pane, no longer empty), and the exports
                            // fit the same scene through the shared rule,
                            // so they keep matching the pane.
                            let fit_scene = graph::solar_fit_scene(&shown, scene);
                            let rendered = graph::solar_view_box(fit_scene, &effective).map(
                                |view_box| {
                                    let content = graph::solar_parts_in_live(
                                        &shown,
                                        &effective,
                                        *width_3d,
                                        &view_box,
                                    )
                                    .map(|(_, content)| content)
                                    .unwrap_or_default();
                                    (view_box, content)
                                },
                            );
                            let aria = format!(
                                "{}: {}",
                                localizer.lookup("solar3d-title"),
                                shown
                                    .dots
                                    .iter()
                                    .map(|d| epher_core::astro::body_name(d.body))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            );
                            // The legend (ADR-0038): one entry per body, the
                            // checkbox hiding its orbit, trail, and dot - the
                            // curve legend's gesture on the solar pane. The
                            // pinned Sun (ADR-0104) is a plain swatch with no
                            // checkbox: it is always on screen, and the
                            // legend says so by offering no control.
                            let solar_legend: Vec<Html> = scene
                                .dots
                                .iter()
                                .map(|d| {
                                    let body = d.body;
                                    let name = epher_core::astro::body_name(body);
                                    let color = epher_core::graph_svg::solar_color(body);
                                    let style = format!("--curve: {color}");
                                    if epher_core::astro::solar_is_pinned(body) {
                                        return html! {
                                            <li class="legend-item">
                                                <span
                                                    class="legend-check legend-pinned"
                                                    style={style}
                                                    title={localizer.lookup("solar3d-sun-pinned").to_string()}
                                                >
                                                    <span class="swatch" aria-hidden="true"></span>
                                                    { name }
                                                </span>
                                            </li>
                                        };
                                    }
                                    let checked = !solar_hidden.contains(&body);
                                    let on_toggle_solar_body = on_toggle_solar_body.clone();
                                    html! {
                                        <li class="legend-item">
                                            <label
                                                class="legend-check"
                                                style={format!("--curve: {color}")}
                                            >
                                                <input
                                                    type="checkbox"
                                                    checked={checked}
                                                    aria-label={name.to_string()}
                                                    onchange={Callback::from(
                                                        move |e: web_sys::Event| {
                                                            if let Some(el) = e
                                                                .target()
                                                                .and_then(|t| {
                                                                    t.dyn_into::<
                                                                        web_sys::HtmlInputElement,
                                                                    >()
                                                                    .ok()
                                                                })
                                                            {
                                                                on_toggle_solar_body
                                                                    .emit((body, el.checked()));
                                                            }
                                                        },
                                                    )}
                                                />
                                                <span class="swatch" aria-hidden="true"></span>
                                                { name }
                                            </label>
                                        </li>
                                    }
                                })
                                .collect();
                            // The frame presets (ADR-0107): a labelled group of
                            // three buttons beside the legend. The band names
                            // are localized; the hidden sets come from core.
                            let preset_buttons: Vec<Html> = epher_core::astro::SolarBand::ALL
                                .iter()
                                .map(|band| {
                                    let band = *band;
                                    let label = localizer.lookup(solar_band_key(band));
                                    let on_apply_solar_preset = on_apply_solar_preset.clone();
                                    html! {
                                        <button
                                            type="button"
                                            onclick={Callback::from(move |_: web_sys::MouseEvent| {
                                                on_apply_solar_preset.emit(band);
                                            })}
                                        >
                                            { label }
                                        </button>
                                    }
                                })
                                .collect();
                            // The sweep selector (#459, ADR-0107): a labelled
                            // group beside the knob that picks what one knob
                            // window / play cycle covers. It only changes the
                            // span, never the legend or the frame; All is the
                            // default and the fresh-pane reset.
                            let sweep_buttons: Vec<Html> = epher_core::astro::SolarBand::ALL
                                .iter()
                                .map(|band| {
                                    let band = *band;
                                    let label = localizer.lookup(solar_band_key(band));
                                    let pressed = (*solar_band == band).to_string();
                                    let on_change_sweep = on_change_sweep.clone();
                                    html! {
                                        <button
                                            type="button"
                                            aria-pressed={pressed}
                                            onclick={Callback::from(move |_: web_sys::MouseEvent| {
                                                on_change_sweep.emit(band);
                                            })}
                                        >
                                            { label }
                                        </button>
                                    }
                                })
                                .collect();
                            if let Some((view_box, content)) = rendered {
                                *rendered_box.borrow_mut() = Some(view_box.clone());
                                let shown_box = (*play)
                                    .as_ref()
                                    .and_then(|p| p.freeze.clone())
                                    .unwrap_or(view_box);
                                html! {
                                    <section class="graph graph3d">
                                        <h2 class="graph3d-title">{ localizer.lookup("solar3d-title") }</h2>
                                        // The epoch line (ADR-0106): the drawn instant as a UTC
                                        // calendar date and the Julian Date beside it, the core
                                        // label for the scene's own Julian Date - so the line
                                        // follows the knob and the play, because the scene
                                        // is rebuilt at that instant on every input.
                                        <p class="solar-epoch">
                                            { epher_core::astro::solar_epoch_label(scene.jd) }
                                        </p>
                                        <div class="solar-legend-row">
                                            <ul class="legend legend-solar">
                                                { for solar_legend }
                                            </ul>
                                            <div
                                                class="solar-presets"
                                                role="group"
                                                aria-labelledby="solar-presets-label"
                                            >
                                                <span
                                                    class="solar-presets-label"
                                                    id="solar-presets-label"
                                                >
                                                    { localizer.lookup("solar3d-presets-label") }
                                                </span>
                                                { for preset_buttons }
                                            </div>
                                        </div>
                                        <div class="graph-tuning">
                                            { tuning_3d.clone() }
                                        </div>
                                        <div class="plot-box">
                                            <Graph3D
                                                view_box={shown_box}
                                                content={content}
                                                aria_label={aria}
                                                stroke_px={graph::THREE_D_PX_PER_WIDTH * *width_3d}
                                                on_orbit={on_orbit}
                                                on_zoom={on_zoom3d.clone()}
                                            />
                                        </div>
                                        <p class="graph3d-hint">{ localizer.lookup("solar3d-hint") }</p>
                                        <div class="sliders">
                                            { for solar_rows }
                                            <div
                                                class="solar-sweep"
                                                role="group"
                                                aria-labelledby="solar-sweep-label"
                                            >
                                                <span
                                                    class="solar-sweep-label"
                                                    id="solar-sweep-label"
                                                >
                                                    { localizer.lookup("solar3d-sweep-label") }
                                                </span>
                                                { for sweep_buttons }
                                            </div>
                                        </div>
                                    </section>
                                }
                            } else {
                                html! {}
                            }
                        } else if !(*curve3ds).is_empty() {
                            // 3D parametric curves (ADR-0054): the same
                            // pose, sliders, controls, and legend as the
                            // surface pane (ADR-0055): every curve gets a
                            // checkbox, and hidden curves stay out of the
                            // plot and the export while keeping their
                            // palette index.
                            let effective =
                                effective_view(&view, *view_h, *view_v, *view_z, *spin_phase);
                            let visible3d: Vec<(usize, epher_core::graph::SpaceCurve)> =
                                (*curve3ds)
                                    .iter()
                                    .enumerate()
                                    .filter(|(i, _)| !(*hidden_curves3d).contains(i))
                                    .map(|(i, c)| (i, c.clone()))
                                    .collect();
                            let rendered =
                                graph::scene_parts_indexed(&[], &visible3d, &effective, *width_3d);
                            let curve3d_legend: Vec<Html> = (*curve3ds)
                                .iter()
                                .enumerate()
                                .map(|(i, c)| {
                                    let caption = format!("param {}", c.source.trim());
                                    let checked = !(*hidden_curves3d).contains(&i);
                                    let on_toggle_curve3d = on_toggle_curve3d.clone();
                                    html! {
                                        <li class="legend-item">
                                            <label class={format!("legend-check curve-{i}")}>
                                                <input type="checkbox" checked={checked} aria-label={caption.clone()}
                                                    onchange={Callback::from(move |e: web_sys::Event| {
                                                        if let Some(el) = e
                                                            .target()
                                                            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                        {
                                                            on_toggle_curve3d.emit((i, el.checked()));
                                                        }
                                                    })}
                                                />
                                                <span class="swatch" aria-hidden="true"></span>
                                                { caption }
                                            </label>
                                        </li>
                                    }
                                })
                                .collect();
                            let aria = format!(
                                "{}: {}",
                                "3D",
                                (*curve3ds)
                                    .iter()
                                    .map(|c| format!("param {}", c.source.trim()))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            );
                            html! {
                                <section class="graph graph3d">
                                    <ul class="legend">
                                        { for curve3d_legend }
                                    </ul>
                                    <div class="graph-tuning">
                                        { tuning_3d.clone() }
                                    </div>
                                    {
                                        if let Some((view_box, content)) = rendered {
                                            // Record for play-freeze; while playing,
                                            // keep the frozen box so the layout stays
                                            // put.
                                            *rendered_box.borrow_mut() = Some(view_box.clone());
                                            let shown_box = (*play)
                                                .as_ref()
                                                .and_then(|p| p.freeze.clone())
                                                .unwrap_or(view_box);
                                            html! {
                                                <>
                                                    <div class="plot-box">
                                                        <Graph3D
                                                            view_box={shown_box}
                                                            content={content}
                                                            aria_label={aria}
                                                stroke_px={graph::THREE_D_PX_PER_WIDTH * *width_3d}
                                                            on_orbit={on_orbit}
                                                            on_zoom={on_zoom3d.clone()}
                                                        />
                                                    </div>
                                                    <p class="graph3d-hint">{ localizer.lookup("graph3d-hint") }</p>
                                                    <div class="sliders">
                                                        { for surface_rows }
                                                    </div>
                                                </>
                                            }
                                        } else {
                                            html! { <div class="plot-box"></div> }
                                        }
                                    }
                                </section>
                            }
                        } else if !(*surface).is_empty() {
                            // The fine-control sliders ride on the orbit
                            // base (ADR-0031); the rotation sliders spin
                            // the pose (ADR-0032). The pane renders the
                            // effective pose. The legend (ADR-0055) is the
                            // 2D curve legend's gesture: one checkbox per
                            // surface, hiding its mesh from the plot and
                            // the export.
                            let effective =
                                effective_view(&view, *view_h, *view_v, *view_z, *spin_phase);
                            let visible3d: Vec<(usize, epher_core::graph::Surface)> =
                                (*surface)
                                    .iter()
                                    .enumerate()
                                    .filter(|(i, _)| !(*hidden_surfaces).contains(i))
                                    .map(|(i, s)| (i, s.clone()))
                                    .collect();
                            let rendered =
                                graph::scene_parts_indexed(&visible3d, &[], &effective, *width_3d);
                            let surface_legend: Vec<Html> = (*surface)
                                .iter()
                                .enumerate()
                                .map(|(i, s)| {
                                    let caption = format!("z = {}", s.source.trim());
                                    let checked = !(*hidden_surfaces).contains(&i);
                                    let on_toggle_surface = on_toggle_surface.clone();
                                    html! {
                                        <li class="legend-item">
                                            <label class={format!("legend-check curve-{i}")}>
                                                <input type="checkbox" checked={checked} aria-label={caption.clone()}
                                                    onchange={Callback::from(move |e: web_sys::Event| {
                                                        if let Some(el) = e
                                                            .target()
                                                            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                        {
                                                            on_toggle_surface.emit((i, el.checked()));
                                                        }
                                                    })}
                                                />
                                                <span class="swatch" aria-hidden="true"></span>
                                                { caption }
                                            </label>
                                        </li>
                                    }
                                })
                                .collect();
                            let aria = format!(
                                "{}: {}",
                                "3D",
                                (*surface)
                                    .iter()
                                    .map(|s| format!("z = {}", s.source.trim()))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            );
                            html! {
                                <section class="graph graph3d">
                                    <ul class="legend">
                                        { for surface_legend }
                                    </ul>
                                    <div class="graph-tuning">
                                        { tuning_3d.clone() }
                                    </div>
                                    {
                                        if let Some((view_box, content)) = rendered {
                                            // Record for play-freeze; while playing,
                                            // keep the frozen box so the layout stays
                                            // put.
                                            *rendered_box.borrow_mut() = Some(view_box.clone());
                                            let shown_box = (*play)
                                                .as_ref()
                                                .and_then(|p| p.freeze.clone())
                                                .unwrap_or(view_box);
                                            html! {
                                                <>
                                                    <div class="plot-box">
                                                        <Graph3D
                                                            view_box={shown_box}
                                                            content={content}
                                                            aria_label={aria}
                                                stroke_px={graph::THREE_D_PX_PER_WIDTH * *width_3d}
                                                            on_orbit={on_orbit}
                                                            on_zoom={on_zoom3d.clone()}
                                                        />
                                                    </div>
                                                    <p class="graph3d-hint">{ localizer.lookup("graph3d-hint") }</p>
                                                    <div class="sliders">
                                                        { for surface_rows }
                                                    </div>
                                                </>
                                            }
                                        } else {
                                            html! { <div class="plot-box"></div> }
                                        }
                                    }
                                </section>
                            }
                        } else {
                            html! {}
                        }
                    }
                </section>
            </div>
            {
                if *guide_open {
                    html! {
                        <div
                            class="guide-overlay"
                            role="dialog"
                            aria-modal="true"
                            aria-label={localizer.lookup("menu-guide")}
                            onkeydown={{
                                let guide_open = guide_open.clone();
                                Callback::from(move |e: web_sys::KeyboardEvent| {
                                    if e.key() == "Escape" {
                                        guide_open.set(false);
                                    }
                                })
                            }}
                        >
                            <div class="guide-head">
                                <h2>{ localizer.lookup("menu-guide") }</h2>
                                <button type="button" class="guide-close-btn" ref={guide_close_ref.clone()} onclick={on_close_guide.clone()}>
                                    { localizer.lookup("guide-close") }
                                </button>
                            </div>
                            <div class="guide-search">
                                <input
                                    type="search"
                                    aria-label={localizer.lookup("guide-search")}
                                    placeholder={localizer.lookup("guide-search-placeholder")}
                                    value={(*guide_query).clone()}
                                    oninput={Callback::from({
                                        let guide_query = guide_query.clone();
                                        let guide_hits = guide_hits.clone();
                                        move |e: web_sys::InputEvent| {
                                            let q = e
                                                .target()
                                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                .map(|el| el.value())
                                                .unwrap_or_default();
                                            guide_hits.set(guide_search(&q));
                                            guide_query.set(q);
                                        }
                                    })}
                                    onkeydown={Callback::from({
                                        let guide_query = guide_query.clone();
                                        let guide_hits = guide_hits.clone();
                                        move |e: web_sys::KeyboardEvent| {
                                            match e.key().as_str() {
                                                // Enter jumps to the first hit.
                                                "Enter" => {
                                                    if let Some(hit) = guide_hits.first() {
                                                        guide_jump_to(hit.index);
                                                    }
                                                    e.prevent_default();
                                                }
                                                "Escape" => {
                                                    guide_query.set(String::new());
                                                    guide_hits.set(Vec::new());
                                                }
                                                _ => {}
                                            }
                                        }
                                    })}
                                />
                                {
                                    if !(*guide_query).trim().is_empty() {
                                        if guide_hits.is_empty() {
                                            html! { <p class="guide-no-results" role="status">{ localizer.lookup("guide-no-results") }</p> }
                                        } else {
                                            html! {
                                                <ul class="guide-results" role="listbox" aria-label={localizer.lookup("guide-search")}>
                                                    { for guide_hits.iter().map(|hit| {
                                                        let index = hit.index;
                                                        let chapter = if hit.chapter.is_empty() { hit.snippet.clone() } else { hit.chapter.clone() };
                                                        html! {
                                                            <li>
                                                                <button
                                                                    type="button"
                                                                    role="option"
                                                                    aria-selected="false"
                                                                    class="guide-result"
                                                                    onclick={Callback::from(move |_| {
                                                                        guide_jump_to(index);
                                                                    })}
                                                                >
                                                                    <span class="guide-result-chapter">{ chapter }</span>
                                                                    <span class="guide-result-snippet">{ hit.snippet.clone() }</span>
                                                                </button>
                                                            </li>
                                                        }
                                                    }) }
                                                </ul>
                                            }
                                        }
                                    } else {
                                        html! {}
                                    }
                                }
                            </div>
                            <p class="guide-insert-hint">{ localizer.lookup("guide-insert-hint") }</p>
                            <div class="guide-body" tabindex="0" onclick={Callback::from({
                                let input = input.clone();
                                let input_ref = input_ref.clone();
                                let guide_open = guide_open.clone();
                                let slide_pane = slide_pane.clone();
                                let cursor_cell = cursor_cell.clone();
                                move |e: web_sys::MouseEvent| {
                                    // Clicking an example loads its code into
                                    // the entry field and returns to the
                                    // calculator (ADR-0018). Clicking a
                                    // table-of-contents item scrolls the
                                    // guide body to its chapter (ADR-0018
                                    // amendment).
                                    if let Some(target) =
                                        e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                                    {
                                        if let Some(btn) =
                                            target.closest(".guide-toc-btn").ok().flatten()
                                        {
                                            if let Some(n) = btn.get_attribute("data-jump") {
                                                if let Some(el) = web_sys::window()
                                                    .and_then(|w| w.document())
                                                    .and_then(|d| {
                                                        d.query_selector(&format!(
                                                            ".guide-body #guide-ch-{}",
                                                            n
                                                        ))
                                                        .ok()
                                                        .flatten()
                                                    })
                                                {
                                                    el.scroll_into_view();
                                                }
                                            }
                                        }
                                        if let Some(btn) =
                                            target.closest(".guide-example-btn").ok().flatten()
                                        {
                                            if let Some(code) = btn.get_attribute("data-code") {
                                                input.set(code.clone());
                                                // The load puts the cursor at the
                                                // end of the code (ADR-0035).
                                                *cursor_cell.borrow_mut() =
                                                    (code.chars().count(), code.chars().count());
                                                guide_open.set(false);
                                                slide_pane.emit("calc-pane");
                                                // ADR-0035: on touch layouts the
                                                // load does not summon the device
                                                // keyboard, only a touch inside
                                                // the entry opens it. Desktop
                                                // keeps ADR-0016's focus return.
                                                if !mobile_layout() {
                                                    if let Some(ta) =
                                                        input_ref.cast::<web_sys::HtmlTextAreaElement>()
                                                    {
                                                        let _ = ta.focus();
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            })}>
                                {
                                    guide_body(&localizer, &guide_cache.borrow())
                                }
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }
            }
            {
                if *constants_open {
                    let q = (*constants_query).trim().to_lowercase();
                    let group_key = |g: epher_core::ConstGroup| match g {
                        epher_core::ConstGroup::Math => "constants-group-math",
                        epher_core::ConstGroup::Astronomy => "constants-group-astronomy",
                        epher_core::ConstGroup::Physics => "constants-group-physics",
                        epher_core::ConstGroup::Chemistry => "constants-group-chemistry",
                    };
                    // The catalog is name-sorted, so cluster by group
                    // explicitly: four headed sections in a fixed order.
                    // One constants-catalog section: its localized
                    // heading and the (name, value) rows.
                    type GroupRows = Vec<(String, Vec<(&'static str, Option<f64>)>)>;
                    let mut groups: GroupRows = Vec::new();
                    for g in [
                        epher_core::ConstGroup::Math,
                        epher_core::ConstGroup::Astronomy,
                        epher_core::ConstGroup::Physics,
                        epher_core::ConstGroup::Chemistry,
                    ] {
                        let key = group_key(g).to_string();
                        let rows: Vec<_> = epher_core::builtin_constant_groups()
                            .iter()
                            .filter(|(_, group)| *group == g)
                            .filter(|(name, _)| q.is_empty() || name.to_lowercase().contains(&q))
                            .map(|(name, _)| (*name, epher_core::builtin_constant_value(name)))
                            .collect();
                        if !rows.is_empty() {
                            groups.push((key, rows));
                        }
                    }
                    html! {
                        <div
                            class="guide-overlay"
                            role="dialog"
                            aria-modal="true"
                            aria-label={localizer.lookup("menu-constants")}
                            onkeydown={{
                                let constants_open = constants_open.clone();
                                Callback::from(move |e: web_sys::KeyboardEvent| {
                                    if e.key() == "Escape" {
                                        constants_open.set(false);
                                    }
                                })
                            }}
                        >
                            <div class="guide-head">
                                <h2>{ localizer.lookup("menu-constants") }</h2>
                                <button type="button" class="guide-close-btn" ref={constants_close_ref.clone()} onclick={on_close_constants.clone()}>
                                    { localizer.lookup("guide-close") }
                                </button>
                            </div>
                            <p class="guide-insert-hint">{ localizer.lookup("constants-insert-hint") }</p>
                            <div class="guide-search">
                                <input
                                    type="search"
                                    aria-label={localizer.lookup("constants-search")}
                                    placeholder={localizer.lookup("constants-search")}
                                    value={(*constants_query).clone()}
                                    oninput={Callback::from({
                                        let constants_query = constants_query.clone();
                                        move |e: web_sys::InputEvent| {
                                            let v = e
                                                .target()
                                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                .map(|el| el.value())
                                                .unwrap_or_default();
                                            constants_query.set(v);
                                        }
                                    })}
                                />
                            </div>
                            <div class="constants-list" role="list">
                                {
                                    if groups.is_empty() {
                                        html! { <p class="guide-no-results" role="status">{ localizer.lookup("constants-no-results") }</p> }
                                    } else {
                                        html! {
                                            <>
                                                { for groups.into_iter().map(|(key, rows)| {
                                                    let heading = localizer.lookup(&key);
                                                    html! {
                                                        <>
                                                            <h3 class="constants-group">{ heading }</h3>
                                                            { for rows.into_iter().map(|(name, value)| {
                                                                let hint_key = format!("key-hint-{name}");
                                                                let hint = {
                                                                    let h = localizer.lookup(&hint_key);
                                                                    if h == hint_key { String::new() } else { h }
                                                                };
                                                                let shown = match value {
                                                                    Some(v) => epher_core::format_value(&Value::float(v), &session.display()),
                                                                    None => String::new(),
                                                                };
                                                                let name_owned = name.to_string();
                                                                let label = if shown.is_empty() { name_owned.clone() } else { format!("{name}, {shown}") };
                                                                html! {
                                                                    <button
                                                                        type="button"
                                                                        class="constants-row"
                                                                        role="listitem"
                                                                        aria-label={label}
                                                                        onclick={{
                                                                            let insert_constant = insert_constant.clone();
                                                                            let name = name_owned.clone();
                                                                            move |_: web_sys::MouseEvent| insert_constant.emit(name.clone())
                                                                        }}
                                                                    >
                                                                        <span class="constants-name">{ name_owned }</span>
                                                                        {
                                                                            if shown.is_empty() {
                                                                                html! {}
                                                                            } else {
                                                                                html! { <span class="constants-value">{ shown }</span> }
                                                                            }
                                                                        }
                                                                        {
                                                                            if hint.is_empty() {
                                                                                html! {}
                                                                            } else {
                                                                                html! { <span class="constants-hint">{ hint }</span> }
                                                                            }
                                                                        }
                                                                    </button>
                                                                }
                                                            }) }
                                                        </>
                                                    }
                                                }) }
                                            </>
                                        }
                                    }
                                }
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }
            }
            // The examples browser (ADR-0077): the bundled scripts in a
            // searchable dialog; the same dialog shape as the constants
            // browser, one row per script with its purpose.
            {
                if *examples_shown {
                    let q = (*examples_query).trim().to_lowercase();
                    // Groups in catalog order: (field, area) pairs, each
                    // with the rows that match the query. Three area names
                    // repeat across fields, so the label can be
                    // field-qualified (the catalog decides).
                    let mut groups: Vec<(String, Vec<&epher_scripts_catalog::Entry>)> = Vec::new();
                    for entry in epher_scripts_catalog::ENTRIES {
                        if !q.is_empty()
                            && !entry.title.to_lowercase().contains(&q)
                            && !entry.path.to_lowercase().contains(&q)
                        {
                            continue;
                        }
                        match groups.last_mut() {
                            Some((label, rows))
                                if *label
                                    == epher_scripts_catalog::area_label(entry.field, entry.area) =>
                            {
                                rows.push(entry);
                            }
                            _ => groups.push((
                                epher_scripts_catalog::area_label(entry.field, entry.area),
                                vec![entry],
                            )),
                        }
                    }
                    html! {
                        <div
                            class="guide-overlay"
                            role="dialog"
                            aria-modal="true"
                            aria-label={localizer.lookup("menu-example-scripts")}
                            onkeydown={{
                                let examples_shown = examples_shown.clone();
                                Callback::from(move |e: web_sys::KeyboardEvent| {
                                    if e.key() == "Escape" {
                                        examples_shown.set(false);
                                    }
                                })
                            }}
                        >
                            <div class="guide-head">
                                <h2>{ localizer.lookup("menu-example-scripts") }</h2>
                                <button type="button" class="guide-close-btn" ref={examples_close_ref.clone()} onclick={on_close_examples.clone()}>
                                    { localizer.lookup("guide-close") }
                                </button>
                            </div>
                            <p class="guide-insert-hint">{ localizer.lookup("examples-load-hint") }</p>
                            <div class="guide-search">
                                <input
                                    type="search"
                                    aria-label={localizer.lookup("examples-search")}
                                    placeholder={localizer.lookup("examples-search")}
                                    value={(*examples_query).clone()}
                                    oninput={Callback::from({
                                        let examples_query = examples_query.clone();
                                        move |e: InputEvent| {
                                            let v = e
                                                .target()
                                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                .map(|el| el.value())
                                                .unwrap_or_default();
                                            examples_query.set(v);
                                        }
                                    })}
                                />
                            </div>
                            <div class="constants-list" role="list">
                                {
                                    if groups.is_empty() {
                                        html! { <p class="guide-no-results" role="status">{ localizer.lookup("examples-no-results") }</p> }
                                    } else {
                                        html! {
                                            <>
                                                { for groups.into_iter().map(|(label, rows)| {
                                                    let heading = label.clone();
                                                    html! {
                                                        <>
                                                            <h3 class="constants-group">{ heading }</h3>
                                                            { for rows.into_iter().map(|entry| {
                                                                let file = entry
                                                                    .path
                                                                    .rsplit('/')
                                                                    .next()
                                                                    .unwrap_or(entry.path)
                                                                    .to_string();
                                                                let aria = format!("{}, {}", entry.title, label);
                                                                let path = entry.path;
                                                                html! {
                                                                    <button
                                                                        type="button"
                                                                        class="constants-row"
                                                                        role="listitem"
                                                                        aria-label={aria}
                                                                        onclick={{
                                                                            let on_pick_example = on_pick_example.clone();
                                                                            move |_: web_sys::MouseEvent| on_pick_example.emit(path)
                                                                        }}
                                                                    >
                                                                        <span class="constants-name">{ file }</span>
                                                                        <span class="examples-desc">{ entry.title }</span>
                                                                    </button>
                                                                }
                                                            }) }
                                                        </>
                                                    }
                                                }) }
                                            </>
                                        }
                                    }
                                }
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }
            }
        </main>

    }
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    yew::Renderer::<EpherApp>::new().render();
}

#[cfg(test)]
mod tests {
    use super::{
        answer_clip, answer_clip_html, auto_slide_offset, error_line, install_error_renderer,
        keypad_snap, pane_at, sample_data_plot, slider_span, table_cells, Session, AUTO_SLIDE_MS,
        TABS,
    };

    /// The automatic slide's pace (ADR-0035 amendment): a quarter of a
    /// second from rest to rest, with the intermediate offsets strictly
    /// between the endpoints, in order, and symmetric around the middle
    /// (an ease-in-out, not a linear scroll).
    #[test]
    fn auto_slide_takes_a_quarter_of_a_second_end_to_end() {
        assert_eq!(AUTO_SLIDE_MS, 250.0);
        let (from, to) = (0, 390);
        assert_eq!(
            auto_slide_offset(from, to, -10.0),
            from,
            "rests at the start"
        );
        assert_eq!(auto_slide_offset(from, to, 0.0), from);
        assert_eq!(auto_slide_offset(from, to, AUTO_SLIDE_MS), to);
        assert_eq!(auto_slide_offset(from, to, 9_999.0), to, "rests at the end");
        // The ease-in's first ticks move less than a pixel and its last
        // ticks land on the target a few ms early (rounding), so the
        // offsets only ever hold or advance, never retreat, and never
        // overshoot the target.
        let mut last = from;
        for step in 1..50 {
            let offset = auto_slide_offset(from, to, AUTO_SLIDE_MS * f64::from(step) / 50.0);
            assert!(
                offset >= last && offset <= to,
                "step {step}: {offset} after {last}"
            );
            last = offset;
        }
        // The reverse direction mirrors the forward one.
        for step in 0..=50 {
            let t = AUTO_SLIDE_MS * f64::from(step) / 50.0;
            assert_eq!(
                auto_slide_offset(to, from, t),
                to - auto_slide_offset(from, to, t),
                "mirror at {t}ms"
            );
        }
        // Slow start, quick middle, gentle landing: a quarter of the way
        // in time moves well under a quarter of the distance, the exact
        // middle of the time is the halfway point, and the middle half
        // of the time carries more than three quarters of the distance.
        let t = AUTO_SLIDE_MS;
        assert!(auto_slide_offset(from, to, t / 4.0) < (to - from) / 10);
        assert_eq!(auto_slide_offset(from, to, t / 2.0), (to - from) / 2);
        let middle =
            auto_slide_offset(from, to, 3.0 * t / 4.0) - auto_slide_offset(from, to, t / 4.0);
        assert!(middle > 3 * (to - from) / 4);
        // Already there: nothing moves.
        assert_eq!(auto_slide_offset(to, to, t / 2.0), to);
    }

    /// A touch during an automatic slide settles on the pane it lands on
    /// (ADR-0035 amendment): with the strip scrolled partway, a point on
    /// the calculator's remaining width is pane 0 and a point on the
    /// result pane's revealed width is pane 1; the index simply runs on
    /// past the end (the strip's last pane takes every index but 0).
    #[test]
    fn pane_at_reads_the_pane_under_the_point() {
        let width = 390;
        assert_eq!(pane_at(0, width, 0), 0);
        assert_eq!(pane_at(0, width, width - 1), 0);
        assert_eq!(pane_at(0, width, width), 1);
        assert_eq!(pane_at(200, width, 100), 0, "still on the calculator");
        assert_eq!(
            pane_at(200, width, 190),
            1,
            "the result pane's revealed edge"
        );
        assert_eq!(pane_at(200, width, -500), 0, "before the strip's start");
        assert_eq!(
            pane_at(width, width, width),
            2,
            "past the end the index runs on; only 0 is the calculator"
        );
        assert_eq!(
            pane_at(100, 0, 50),
            0,
            "an unmeasured strip is the calculator"
        );
    }

    /// The table grammar (ADR-0014 amendment): a table block is rows of
    /// single-token cells separated by two-or-more-space runs; a
    /// transcript's single-spaced "= 5" voice is not a table.
    #[test]
    fn table_cells_recognizes_exactly_the_table_form() {
        let table = "         x           y\n         0           0\n       0.3       0.296";
        let rows = table_cells(table).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], vec!["x", "y"]);
        assert_eq!(rows[2], vec!["0.3", "0.296"]);
        // The derivative form carries a third column.
        assert_eq!(
            table_cells("         x           y          y'\n         0           0            1")
                .unwrap()[0],
            vec!["x", "y", "y'"]
        );
        // Transcripts are single-spaced, never a table.
        assert_eq!(table_cells("= 5\n= 6"), None);
        // A ragged row breaks the contract.
        assert_eq!(table_cells("a   b\nc   d   e"), None);
        // One line is not a table.
        assert_eq!(table_cells("a   b"), None);
    }

    /// The plain clipboard flavor keeps the table's exact alignment and
    /// strips the voice elsewhere (ADR-0057).
    #[test]
    fn answer_clip_keeps_tables_verbatim_and_strips_the_voice() {
        let table = "x   y\n0   0";
        assert_eq!(answer_clip(table), table);
        assert_eq!(answer_clip("= 4"), "4");
        assert_eq!(answer_clip("= 4\u{1f}= 9"), "4\n9");
    }

    /// The HTML clipboard flavor carries a real table so a paste lands
    /// in columns (ADR-0057 amendment).
    #[test]
    fn answer_clip_html_wraps_tables_in_a_table() {
        let html = answer_clip_html("x   y\n0   0");
        assert!(html.contains("<table>"), "{html}");
        assert!(html.contains("<td"), "{html}");
        assert!(html.contains(">y<"), "{html}");
        // Transcripts stay preformatted text, not cells.
        let html = answer_clip_html("= 5\n= 6");
        assert!(!html.contains("<table>"), "{html}");
        assert!(html.contains("<pre"), "{html}");
        // Cells are escaped.
        let html = answer_clip_html("a<b   c&d\n1   2");
        assert!(html.contains("a&lt;b"), "{html}");
        assert!(html.contains("c&amp;d"), "{html}");
    }

    /// The snap contract (ADR-0060): a downward flick collapses, an
    /// upward flick opens, and a slow release keeps the keypad wherever
    /// the majority of it already is.
    #[test]
    fn keypad_snap_flicks_beat_distance() {
        // Mostly open, but flicked down fast: away.
        assert!(keypad_snap(240.0, 260.0, 0.8));
        // Mostly closed, but flicked up fast: back.
        assert!(!keypad_snap(20.0, 260.0, -0.8));
        // The exact flick threshold (0.5 px/ms) belongs to the flick.
        assert!(keypad_snap(240.0, 260.0, 0.5));
        assert!(!keypad_snap(20.0, 260.0, -0.5));
    }

    #[test]
    fn keypad_snap_slow_release_follows_the_majority() {
        let open_h = 260.0;
        // Slower than half stays open.
        assert!(!keypad_snap(open_h * 0.5, open_h, 0.0));
        assert!(!keypad_snap(open_h - 1.0, open_h, 0.0));
        // Past half (any slow speed) goes away.
        assert!(keypad_snap(open_h * 0.5 - 0.5, open_h, 0.1));
        assert!(keypad_snap(0.0, open_h, 0.0));
        // Exactly half stays: the tie belongs to the keypad.
        assert!(!keypad_snap(open_h * 0.5, open_h, -0.1));
    }

    #[test]
    fn small_values_keep_the_base_window() {
        // The ADR-0014 default: a constant near zero plays across −10..10.
        assert_eq!(slider_span(0.0), (-10.0, 10.0));
        assert_eq!(slider_span(2.5), (-10.0, 10.0));
        assert_eq!(slider_span(-7.0), (-10.0, 10.0));
        assert_eq!(slider_span(8.0), (-10.0, 10.0));
    }

    /// The digits tab is frozen (ADR-0042 amendment): it is exactly full
    /// (24 keys, where = spans two cells of the five-row, five-column
    /// grid), so any addition scrolls the bank. Changes need the project
    /// owner's explicit approval; this test holds the line.
    #[test]
    fn the_digits_tab_is_frozen_and_full() {
        let digits = &TABS[0];
        assert_eq!(digits.id, "digits");
        assert_eq!(digits.keys.len(), 24);
        assert_eq!(digits.keys[23].label, "=");
    }

    /// Every tab except astronomy must fit the fixed five-row keypad
    /// (ADR-0039): five columns, and a spanning = (class eq) counts as
    /// two cells. An overflowing tab scrolls; the long astronomy bank is
    /// the one tab allowed to, everything else must fit like 123 does.
    #[test]
    fn every_tab_fits_the_five_row_grid() {
        for tab in TABS {
            let spans: usize = tab
                .keys
                .iter()
                .map(|k| if k.cls == "eq" { 2 } else { 1 })
                .sum();
            if tab.id == "astro" {
                continue; // ADR-0039: the astronomy bank scrolls by design
            }
            assert!(
                spans <= 25,
                "tab {} needs {spans} cells, the grid holds 25",
                tab.id
            );
        }
    }

    #[test]
    fn large_values_get_a_tight_window() {
        // A Julian Date (or any large-magnitude constant) gets a v±2
        // window: draggable, and play's 0.1 step loops in ≈ 5 s,
        // not a multi-million-wide slider that wraps v to −10.
        let (lo, hi) = slider_span(2_461_282.762);
        assert!((lo - 2_461_280.762).abs() < 1e-9);
        assert!((hi - 2_461_284.762).abs() < 1e-9);
        let (lo, hi) = slider_span(-1e6);
        assert_eq!(lo, -1e6 - 2.0);
        assert_eq!(hi, -1e6 + 2.0);
    }

    #[test]
    fn the_window_always_contains_the_value() {
        for v in [-100.0, -9.0, 8.5, 42.0, 5e5] {
            let (lo, hi) = slider_span(v);
            assert!(lo <= v && v <= hi, "span {lo}..{hi} misses {v}");
        }
    }

    /// Every keypad hint key (ADR-0039) must resolve in every locale -
    /// the hint is an accessibility surface, a missing translation must
    /// fail here rather than fall back to the key name on screen.
    #[test]
    fn keypad_hints_resolve_in_every_locale() {
        for locale in epher_i18n::SUPPORTED_LOCALES {
            let l = epher_i18n::Localizer::resolve(Some(locale), &[]);
            for tab in TABS {
                for k in tab.keys {
                    if k.hint.is_empty() {
                        // only the self-evident digits are bare
                        assert!(
                            k.label.chars().all(|c| c.is_ascii_digit()) || k.label == ".",
                            "key {} needs a hint",
                            k.label
                        );
                    } else {
                        assert_ne!(l.lookup(k.hint), k.hint, "hint {} missing", k.hint);
                    }
                }
            }
        }
    }

    /// Fluent wraps interpolated values in bidi isolating characters
    /// (U+2068/69); strip them to assert on the visible text, the same
    /// way the i18n catalogue tests and the TUI's error tests do.
    fn strip_isolates(s: &str) -> String {
        s.chars()
            .filter(|c| *c != '\u{2068}' && *c != '\u{2069}')
            .collect()
    }

    /// ADR-0098, the acceptance case: an unknown name submitted to a
    /// German-running web session names the identifier in German. One
    /// Yew crate serves the PWA and the desktop shell, so this session
    /// seam covers both.
    #[test]
    fn an_unknown_name_renders_localised_in_the_web_session() {
        let mut s = Session::new();
        let localizer = epher_i18n::Localizer::resolve(Some("de"), &[]);
        install_error_renderer(&mut s, &localizer);
        assert_eq!(
            strip_isolates(&s.submit("nosuch")),
            "error: unbekannter Name: nosuch"
        );
    }

    /// Ticket #331: a numeric Type message localises with zero web-side
    /// work: the raise site carries the key and the typed argument,
    /// and the same session renderer fills the catalogue message.
    #[test]
    fn a_promotion_error_renders_localised_in_the_web_session() {
        let mut s = Session::new();
        let localizer = epher_i18n::Localizer::resolve(Some("de"), &[]);
        install_error_renderer(&mut s, &localizer);
        assert_eq!(
            strip_isolates(&s.submit("1e999 + dec(0.5)")),
            "error: kann inf nicht zu einer Dezimalzahl befördern"
        );
    }

    /// The interim is retired (ticket #334): every variant carries a
    /// key, so the last prose carrier localises like the rest. The
    /// Display fallback inside `error_line` stays as the renderer
    /// contract's seam, pinned at the mechanism level in core.
    #[test]
    fn a_dimension_error_localises_through_the_catalogue() {
        let mut s = Session::new();
        let localizer = epher_i18n::Localizer::resolve(Some("de"), &[]);
        install_error_renderer(&mut s, &localizer);
        assert_eq!(
            strip_isolates(&s.submit("5 m + 3 s")),
            "error: kann 5 m und 3 s nicht addieren"
        );
    }

    /// The renderer is reinstalled with the Localizer, so a language
    /// switch localises later errors in the new language without a
    /// reload.
    #[test]
    fn a_language_switch_relocalises_error_rendering() {
        let mut s = Session::new();
        let localizer = epher_i18n::Localizer::resolve(Some("de"), &[]);
        install_error_renderer(&mut s, &localizer);
        assert_eq!(
            strip_isolates(&s.submit("nosuch")),
            "error: unbekannter Name: nosuch"
        );
        let localizer = epher_i18n::Localizer::resolve(Some("fr"), &[]);
        install_error_renderer(&mut s, &localizer);
        assert_eq!(
            strip_isolates(&s.submit("nosuch")),
            "error: nom inconnu : nosuch"
        );
    }

    /// Ticket #330: the structured errors render localised through the
    /// session renderer; the web adds no per-variant code.
    #[test]
    fn the_structured_errors_render_localised_in_the_session() {
        let mut s = Session::new();
        let localizer = epher_i18n::Localizer::resolve(Some("de"), &[]);
        install_error_renderer(&mut s, &localizer);
        s.submit("const tax = 0.2");
        assert_eq!(
            strip_isolates(&s.submit("tax = 0.25")),
            "error: Zuweisung an die Konstante tax ist nicht möglich"
        );
        assert_eq!(
            strip_isolates(&s.submit("1/0")),
            "error: Division durch null"
        );
        s.submit("const x = 1");
        assert_eq!(
            strip_isolates(&s.submit("const x = 2")),
            "error: Konstante bereits definiert: x"
        );
        s.submit("n = 1");
        assert_eq!(
            strip_isolates(&s.submit("const n = 2")),
            "error: Konstante n kann nicht definiert werden: der Name ist bereits eine Variable (diese Sitzung hat ihn bereits gebunden; `reset` startet eine neue Sitzung, oder wähle einen anderen Namen)"
        );
    }

    /// The graph pane's direct sampling paths call the core samplers
    /// with the session env, not through submit, so their errors go
    /// through the same [`error_line`] helper the submit path gets
    /// from the session renderer: an unknown name in a plotted
    /// expression shows the localised message.
    #[test]
    fn a_graph_sampling_unknown_name_renders_localised() {
        let localizer = epher_i18n::Localizer::resolve(Some("de"), &[]);
        let err = sample_data_plot("scatter({nosuch}, {1, 2, 3})", &epher_core::Env::default())
            .unwrap_err();
        assert_eq!(
            strip_isolates(&error_line(&err, &localizer)),
            "error: unbekannter Name: nosuch"
        );
    }

    /// The keypad and the core catalog must agree on what is a function
    /// (ADR-0016 amendment, the `now` bug): a `Text` key that spells a
    /// catalog function name bare hands the parser an unbound name,
    /// never a call, so function keys are `Call`. The reverse guards
    /// typos: a `Call` must name a real catalog function, or the key
    /// inserts a dead token.
    #[test]
    fn keypad_keys_match_the_core_catalog() {
        use crate::KeyAction;
        let functions: std::collections::HashSet<&str> = epher_core::catalog()
            .iter()
            .chain(epher_core::supplementary_catalog().iter())
            .filter(|e| e.kind == epher_core::CatalogKind::Function)
            .map(|e| e.name)
            .collect();
        for tab in TABS {
            for k in tab.keys {
                match k.act {
                    KeyAction::Text(t) => {
                        assert!(
                            !functions.contains(t),
                            "tab {}: key {} inserts the bare function {t}; it \
                             must be KeyAction::Call so the entry parses as a call",
                            tab.id,
                            k.label
                        );
                    }
                    KeyAction::Call(name) => {
                        assert!(
                            functions.contains(name),
                            "tab {}: key {} calls {name}, which the catalog \
                             does not declare",
                            tab.id,
                            k.label
                        );
                    }
                    _ => {}
                }
            }
        }
    }
}
