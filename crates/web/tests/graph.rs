//! Pure tests for the web graph renderer (ADR-0006/0014: the core samples,
//! each frontend renders). SVG as a string so the tests run natively, no
//! browser needed.

use epher_core::graph::{parse_graph_source, sample_spec, CurveKind, InterestKind, SampledCurve};
use epher_core::{Env, Sample, Session};
use epher_web::graph::{
    geometry, geometry_in, graph_svg, segments, ticks, trace_nearest, Poi, TracePoint,
    DEFAULT_STROKE_WIDTH,
};
use epher_web::{
    anchored_window, resample, slider_names, slider_window, solar_slider_span,
    solar_slider_span_shown, tune_value, zoom_slider_value,
};

fn env() -> Env {
    Env::default()
}

fn curve(source: &str) -> SampledCurve {
    let spec = parse_graph_source(source).unwrap();
    let samples = sample_spec(&spec, 120, &env()).unwrap();
    SampledCurve {
        source: source.to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples,
        fill: spec.fill,
    }
}

fn samples_of(ys: &[f64]) -> Vec<Sample> {
    ys.iter()
        .enumerate()
        .map(|(i, y)| Sample {
            x: -10.0 + i as f64 * (20.0 / (ys.len() as f64 - 1.0)),
            y: *y,
        })
        .collect()
}

#[test]
fn a_script_scoped_constant_still_gets_its_slider_and_value() {
    // The examples page opens scripts with `const` knobs — the report's
    // sequence is `const a = 1` + `graph sin(x * a)`: the multi-piece
    // submit runs in a script scope whose constants evaporate from the
    // session when it closes (ADR-0012 amendment; merging them back was
    // considered and rejected), and the tune panel gated its sliders on
    // the session's const sources — so the curve drew but the slider and
    // its play button never appeared. The knobs must survive the close
    // exactly as the pane's re-samples do, resolved against the
    // pane's draw-time environment.
    let mut s = Session::new();
    s.begin_script();
    s.submit_quiet("const a = 1");
    let draw_env = s.env().clone();
    s.end_script();

    // The session really did forget the constant (the documented
    // scope rule, not a defect).
    assert!(s.const_sources().get("a").is_none());
    assert!(s.env().constant("a").is_none());

    let spec = parse_graph_source("sin(x * a)").unwrap();
    let samples = sample_spec(&spec, 120, &draw_env).unwrap();
    let curve = SampledCurve {
        source: "sin(x * a)".to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples,
        fill: spec.fill,
    };

    // With the draw env the knob exists, with the value the pane drew.
    assert_eq!(
        slider_names(std::slice::from_ref(&curve), &[], &s, Some(&draw_env)),
        vec!["a".to_string()]
    );
    assert_eq!(tune_value(&s, Some(&draw_env), "a"), Some(1.0));

    // Without a draw env (nothing drawn this session) there is no
    // knob: the evaporation stands.
    assert!(slider_names(&[curve], &[], &s, None).is_empty());
    assert_eq!(tune_value(&s, None, "a"), None);
}

#[test]
fn slider_gates_still_know_interactive_constants_and_skip_builtins() {
    // A constant typed interactively (not in a script) keeps its knob
    // from the session's const sources alone, as before; built-in
    // constants are inherited, never defined by the user, and get no
    // slider even though the env resolves them.
    let mut s = Session::new();
    s.submit_quiet("const k = 3");
    let mk = |source: &str| {
        let spec = parse_graph_source(source).unwrap();
        let samples = sample_spec(&spec, 120, s.env()).unwrap();
        SampledCurve {
            source: source.to_string(),
            kind: spec.kind,
            domain: spec.domain,
            samples,
            fill: spec.fill,
        }
    };
    let k = mk("sin(x * k)");
    assert_eq!(
        slider_names(&[k], &[], &s, None),
        vec!["k".to_string()],
        "interactive constants gate on the session's const sources"
    );

    let pi = mk("sin(x * pi)");
    assert!(
        slider_names(std::slice::from_ref(&pi), &[], &s, None).is_empty(),
        "builtins get no slider from the session"
    );
    let inherited = s.env().clone();
    assert!(
        slider_names(&[pi], &[], &s, Some(&inherited)).is_empty(),
        "builtins get no slider even through a draw env that merely inherited them"
    );
}

#[test]
fn empty_curves_render_nothing() {
    assert_eq!(graph_svg(&[], &[], None, true, DEFAULT_STROKE_WIDTH), "");
}

#[test]
fn a_wrong_variable_plot_is_rejected_at_submit_and_drawn_samples_survive_resampling() {
    // The web submit gates a `graph` line on parse + sample: the
    // wrong-variable shape (ticket #430) errors instead of drawing an
    // empty pane, and the submit's Err branch renders it in the result
    // area. A curve drawn while its name was bound re-samples to the
    // same rejection once the binding is gone; the pane's guard keeps
    // the drawn samples (Err never replaces them), so a re-sample can
    // no longer silently wipe the curve either.
    let mut s = Session::new();
    s.submit_quiet("amp = 2");
    let spec = parse_graph_source("amp").unwrap();
    let drawn = sample_spec(&spec, 120, s.env()).unwrap();
    assert_eq!(drawn.len(), 120, "the env-bound plot draws");

    // The same source in a session that lost the binding: rejected at
    // submit, naming the plot variable.
    let spec = parse_graph_source("amp").unwrap();
    let e = sample_spec(&spec, 120, &Env::default()).unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-type-graph-plots-the-free-variable")
    );

    // The pane's real re-sample loop (the submit path already proved
    // above): the wrong-variable rejection keeps the drawn samples, an
    // empty `Ok` keeps them too, and a bound re-sample still redraws.
    let mut curves = vec![SampledCurve {
        source: "amp".to_string(),
        kind: spec.kind.clone(),
        domain: spec.domain,
        samples: drawn.clone(),
        fill: None,
    }];
    resample(&mut curves, &Env::default());
    assert_eq!(
        curves[0].samples, drawn,
        "the drawn samples survive the rejection"
    );

    // The other half of the guard: an `Ok` with no samples (the plot
    // variable is present, every point merely fails) must not replace
    // drawn samples either.
    s.submit_quiet("amp = 2");
    let spec = parse_graph_source("amp / (x - 100) from 0 to 1").unwrap();
    let drawn = sample_spec(&spec, 120, s.env()).unwrap();
    assert_eq!(drawn.len(), 120, "the amp plot draws on the small domain");
    let mut curves = vec![SampledCurve {
        source: "amp / (x - 100) from 0 to 1".to_string(),
        kind: spec.kind.clone(),
        domain: spec.domain,
        samples: drawn.clone(),
        fill: None,
    }];
    resample(&mut curves, &Env::default());
    assert_eq!(
        curves[0].samples, drawn,
        "an empty Ok never replaces drawn samples"
    );

    // The positive control: a re-sample that succeeds redraws.
    let spec = parse_graph_source("x").unwrap();
    let mut curves = vec![SampledCurve {
        source: "x".to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples: Vec::new(),
        fill: None,
    }];
    resample(&mut curves, &Env::default());
    assert_eq!(
        curves[0].samples.len(),
        120,
        "a successful re-sample redraws"
    );
}

#[test]
fn a_line_maps_the_domain_onto_the_plot_area() {
    // y = x sampled from -10 to 10: with 6% y padding the curve still runs
    // corner to corner (the padding lifts it 6% off the plot edges).
    let svg = graph_svg(&[curve("x")], &[], None, true, DEFAULT_STROKE_WIDTH);
    assert!(svg.contains("viewBox=\"0 0 640 400\""));
    assert!(svg.contains("48.0,348.9"), "{svg}");
    assert!(svg.contains("632.0,31.1"), "{svg}");
}

#[test]
fn geometry_uses_the_union_of_domains_and_padded_y_range() {
    let curves = vec![curve("x from -5 to 5"), curve("x ^ 2")];
    let g = geometry(&curves).unwrap();
    assert_eq!(g.x_min, -10.0);
    assert_eq!(g.x_max, 10.0);
    // y range covers the parabola (0..=100) plus 6% padding of the whole
    // span on each side.
    assert!(g.y_min < -10.0 && g.y_min > -13.0, "y_min {}", g.y_min);
    assert!(g.y_max > 105.0 && g.y_max < 112.0, "y_max {}", g.y_max);
    assert!(g.zero_axis);
}

#[test]
fn jump_splitting_breaks_asymptote_branches() {
    // 1 / x: the two branches must never be joined by a vertical line.
    let s = segments(&samples_of(&[-20.0, -10.0, f64::NAN, 10.0, 20.0]), 40.0);
    assert_eq!(
        s.len(),
        2,
        "both branches survive as separate segments: {s:?}"
    );
    assert_eq!(s[0].len(), 2);
    assert_eq!(s[1].len(), 2);

    // A finite but huge jump (tan-style) also splits.
    let s = segments(&samples_of(&[1.0, 2.0, -1000.0, 900.0]), 2000.0);
    assert_eq!(s.len(), 2);

    // A steep but continuous line stays in one piece.
    let s = segments(&samples_of(&[0.0, 100.0, 200.0]), 2000.0);
    assert_eq!(s.len(), 1);
}

#[test]
fn ticks_land_on_nice_steps_and_snap_zero() {
    // Exact binary steps land on exact ticks, with the zero tick snapped.
    assert_eq!(ticks(-1.0, 1.0, 0.5), vec![-1.0, -0.5, 0.0, 0.5, 1.0]);
    assert_eq!(ticks(-0.5, 0.5, 0.25), vec![-0.5, -0.25, 0.0, 0.25, 0.5]);
    // Even when float drift drops the boundary value, the middle of the
    // range is intact and zero stays exactly 0.
    let t = ticks(-0.3, 0.3, 0.1);
    assert_eq!(t.len(), 5);
    assert_eq!(t[2], 0.0);
}

#[test]
fn fills_emit_polygons_closed_against_the_plot_edge() {
    let svg = graph_svg(
        &[curve("y < x ^ 2 from -2 to 2")],
        &[],
        None,
        true,
        DEFAULT_STROKE_WIDTH,
    );
    assert!(svg.contains("<polygon class=\"fill curve-0\""), "{svg}");
    assert!(svg.contains("368.0"), "closed against the bottom edge");
}

#[test]
fn curves_get_distinct_classes_for_color_and_dash() {
    let svg = graph_svg(
        &[curve("x"), curve("x ^ 2")],
        &[],
        None,
        true,
        DEFAULT_STROKE_WIDTH,
    );
    assert!(svg.contains("class=\"curve curve-0\""), "{svg}");
    assert!(svg.contains("class=\"curve curve-1\""), "{svg}");
}

#[test]
fn points_of_interest_render_with_labels() {
    let pois = vec![Poi {
        kind: InterestKind::Root,
        label: "root".to_string(),
        x: 1.0,
        y: 0.0,
        curve: 0,
    }];
    let svg = graph_svg(
        &[curve("x ^ 2 - 1")],
        &pois,
        None,
        true,
        DEFAULT_STROKE_WIDTH,
    );
    assert!(svg.contains("class=\"poi\""), "{svg}");
    assert!(svg.contains("root (1, 0)"), "{svg}");
}

#[test]
fn points_of_interest_hide_when_markers_are_off() {
    let pois = vec![Poi {
        kind: InterestKind::Root,
        label: "root".to_string(),
        x: 1.0,
        y: 0.0,
        curve: 0,
    }];
    let svg = graph_svg(
        &[curve("x ^ 2 - 1")],
        &pois,
        None,
        false,
        DEFAULT_STROKE_WIDTH,
    );
    assert!(!svg.contains("class=\"poi\""), "{svg}");
    assert!(!svg.contains("class=\"poi-label\""), "{svg}");
    assert!(
        svg.contains("class=\"curve curve-0\""),
        "the plot itself stays"
    );
}

#[test]
fn trace_finds_the_nearest_sample_within_radius() {
    let curves = vec![curve("x")];
    let g = geometry(&curves).unwrap();
    let t = trace_nearest(&curves, &g, g.sx(2.0), g.sy(2.0));
    let Some(TracePoint { curve, index, x, y }) = t else {
        panic!("expected a trace point");
    };
    assert_eq!(curve, 0);
    assert!(index > 0);
    assert!((x - 2.0).abs() < 0.2, "nearest sample x ≈ 2, got {x}");
    assert!((y - 2.0).abs() < 0.2);

    // Far from any curve: nothing.
    assert!(trace_nearest(&curves, &g, 640.0, 400.0).is_none());
}

#[test]
fn trace_render_includes_the_cursor() {
    let t = TracePoint {
        curve: 0,
        index: 60,
        x: 0.0,
        y: 0.0,
    };
    let svg = graph_svg(&[curve("x")], &[], Some(t), true, DEFAULT_STROKE_WIDTH);
    assert!(svg.contains("class=\"trace\""), "{svg}");
}

#[test]
fn parametric_and_polar_curves_share_the_plot() {
    let svg = graph_svg(
        &[curve("param t, t ^ 2"), curve("polar 2")],
        &[],
        None,
        true,
        DEFAULT_STROKE_WIDTH,
    );
    assert!(svg.contains("class=\"curve curve-0\""), "{svg}");
    assert!(svg.contains("class=\"curve curve-1\""), "{svg}");
}

#[test]
fn legend_captions_keep_the_y_prefix_for_cartesian() {
    let c = curve("x ^ 2");
    assert_eq!(epher_web::graph::curve_caption(&c), "y = x ^ 2");
    let p = curve("polar 2");
    assert_eq!(epher_web::graph::curve_caption(&p), "polar 2");
    assert!(matches!(p.kind, CurveKind::Polar(_)));
}

#[test]
fn trace_at_center_of_sin_finds_the_zero_crossing() {
    let c = curve("sin(x)");
    let geom = geometry(std::slice::from_ref(&c)).unwrap();
    // The viewBox is 640x400; sin(0)=0 passes exactly through the center.
    let found = trace_nearest(&[c], &geom, 320.0, 200.0);
    assert!(found.is_some(), "center of sin(x) must trace");
    let t = found.unwrap();
    assert!(t.x.abs() < 0.1, "x = {}", t.x);
    assert!(t.y.abs() < 0.1, "y = {}", t.y);
}

// ===== zoom (ADR-0038): the slider's two-decade range and the
// anchor-stable gesture windows =====

#[test]
fn the_zoom_slider_spans_two_decades_each_way() {
    let base = (-10.0, 10.0);
    // 0 keeps the fit window; -1 widens 100x (every object fits),
    // +1 narrows 100x (a single object fills the pane).
    let mid = slider_window(0.0, base, 0.0);
    assert!((mid.1 - mid.0 - 20.0).abs() < 1e-9);
    let out = slider_window(-1.0, base, 0.0);
    assert!((out.1 - out.0 - 2000.0).abs() < 1e-9);
    let in_ = slider_window(1.0, base, 0.0);
    assert!((in_.1 - in_.0 - 0.2).abs() < 1e-9);
    // The slider reads back the same value from its own window.
    assert!((zoom_slider_value(Some(out), base) - (-1.0)).abs() < 1e-9);
    assert!((zoom_slider_value(Some(in_), base) - 1.0).abs() < 1e-9);
    assert!((zoom_slider_value(Some(mid), base)).abs() < 1e-9);
    // No window: the slider sits at the fit position, 0.
    assert_eq!(zoom_slider_value(None, base), 0.0);
    // Values past the ends pin at the slider's ends.
    assert_eq!(zoom_slider_value(Some((-1.0e5, 1.0e5)), base), -1.0);
}

#[test]
fn gesture_windows_keep_the_anchor_still() {
    let base = (-10.0, 10.0);
    let cur = (-10.0, 10.0);
    // Zoom in 4x around x = 5: the anchor's share of the window holds.
    let win = anchored_window(cur, 5.0, 0.25, base.1 - base.0);
    assert!((win.1 - win.0 - 5.0).abs() < 1e-9);
    assert!((5.0 - win.0) / 5.0 - (5.0 - cur.0) / 20.0 < 1e-9);
    // Zooming out around the center recenters on the anchor.
    let wide = anchored_window(cur, 0.0, 4.0, base.1 - base.0);
    assert!((wide.1 - wide.0 - 80.0).abs() < 1e-9);
    // One event zooms at most 5x in or out (a wheel notch or a pinch
    // step); repeated steps keep the journey going until the clamp
    // takes over at nine decades from the base window.
    let mut deep = cur;
    for _ in 0..200 {
        deep = anchored_window(deep, 0.0, 0.25, base.1 - base.0);
    }
    assert!(((deep.1 - deep.0) / (20.0 * 1e-9) - 1.0).abs() < 1e-6);
    let mut far = cur;
    for _ in 0..200 {
        far = anchored_window(far, 0.0, 4.0, base.1 - base.0);
    }
    assert!(((far.1 - far.0) / (20.0 * 1e9) - 1.0).abs() < 1e-6);
}

#[test]
fn answer_fits_routes_short_single_answers_to_the_answer_line() {
    // The headless desktop width (>880px): one short answer, no line
    // breaks, fits the answer line (ADR-0056).
    assert!(epher_web::answer_fits_at("= 2", false));
    assert!(epher_web::answer_fits_at(
        "= [[1, 2, 3], [4, 5, 6], [7, 8, 10]]",
        false
    ));
    assert!(epher_web::answer_fits_at(
        "= they agree within 1e-12: true",
        false
    ));
    // A script transcript (several answers) renders in the result pane.
    assert!(!epher_web::answer_fits_at("= 2\u{1f}= 6", false));
    // The same rule on a phone: a shorter cap, same decisions otherwise.
    assert!(epher_web::answer_fits_at("= 0.5", true));
    assert!(!epher_web::answer_fits_at(
        "= [[1, 2, 3], [4, 5, 6], [7, 8, 10]]",
        true
    ));
    // So does a table or matrix with its own line breaks.
    assert!(!epher_web::answer_fits_at("x  y\n1  2", false));
    // So does an answer too long for one calm line.
    let long = format!("= {}", "1234567890".repeat(5));
    assert!(!epher_web::answer_fits_at(&long, false));
    // Empty keeps whatever routing the absence implies (the answer line
    // renders nothing either way).
    assert!(!epher_web::answer_fits_at("", false));
}

#[test]
fn three_d_width_contract_follows_the_layout() {
    // The touch layout keeps ADR-0035's original slider and default
    // (0-0.2 step 0.01, 0.1); the desktop keeps ADR-0055's revision
    // (0-0.4 step 0.05, 0.2). Both render at 10 px per unit of width
    // (non-scaling stroke), so the defaults draw 1 px and 2 px.
    assert_eq!(
        epher_core::graph_svg::three_d_width_range(true),
        (0.2, 0.01)
    );
    assert_eq!(
        epher_core::graph_svg::three_d_width_range(false),
        (0.4, 0.05)
    );
    assert_eq!(
        epher_core::graph_svg::three_d_default_width(true),
        epher_core::graph_svg::THREE_D_DEFAULT_WIDTH_MOBILE
    );
    assert_eq!(
        epher_core::graph_svg::three_d_default_width(false),
        epher_core::graph_svg::THREE_D_DEFAULT_WIDTH
    );
    assert_eq!(
        epher_core::graph_svg::three_d_default_width(true)
            * epher_core::graph_svg::THREE_D_PX_PER_WIDTH,
        1.0
    );
    assert_eq!(
        epher_core::graph_svg::three_d_default_width(false)
            * epher_core::graph_svg::THREE_D_PX_PER_WIDTH,
        2.0
    );
}

// ===== zoom: "the graph disappears and won't come back" (recreation + fix) =====

/// The app's 2D zoom state, modeled faithfully on the real wiring:
/// `live` is the store the wheel/slider base reads (last-submitted
/// samples — only submit and the animation tick write it), `render` is
/// the pane state `apply_zoom_window` publishes (re-sampled curves),
/// and `window` is the stored zoom window (view2d). `wheel` replays
/// `on_zoom2d` (the anchor math and the exp(delta_y/300) factor of the
/// wheel listener in src/graph.rs) and `apply` replays
/// `apply_zoom_window` with the bounce guard — all against the same
/// pure pieces (anchored_window, sample_spec, geometry, geometry_in),
/// so the test runs without a browser.
struct ZoomState {
    live: Vec<SampledCurve>,
    render: Vec<SampledCurve>,
    window: Option<(f64, f64)>,
    base_span: f64,
    env: Env,
}

impl ZoomState {
    fn new(source: &str) -> Self {
        Self::sampled(curve(source), env())
    }

    /// A pane whose samples were drawn inside a script scope: the
    /// samples are baked, and `env` is whatever re-sampling will run
    /// against (the caller models the submit path's env choice).
    fn sampled(c: SampledCurve, env: Env) -> Self {
        let base = epher_web::zoom_base(std::slice::from_ref(&c)).expect("base window");
        Self {
            render: vec![c.clone()],
            live: vec![c],
            window: None,
            base_span: base.1 - base.0,
            env,
        }
    }

    /// One wheel notch; false when the callback would bail (no base).
    fn wheel(&mut self, cursor_px: f64, delta_y: f64) -> bool {
        use epher_core::graph_svg::{LEFT, RIGHT};
        let Some(base) = epher_web::zoom_base(&self.live) else {
            return false; // on_zoom2d's `let Some(base) = base_of() else { return }`
        };
        let cur = self.window.unwrap_or(base);
        let anchor = cur.0 + (cursor_px - LEFT) / (RIGHT - LEFT) * (cur.1 - cur.0);
        let factor = (delta_y / 300.0).exp().clamp(0.5, 2.0);
        self.apply(Some(anchored_window(cur, anchor, factor, self.base_span)))
    }

    /// apply_zoom_window: re-sample every Cartesian curve over the
    /// window from the live store against the pane's sampling env,
    /// publish to the pane — unless a guard refuses (see the comment
    /// in src/lib.rs): no drawn sample is wiped by an empty re-sample,
    /// and a pane that just showed a curve is never committed into a
    /// window that holds none of it.
    fn apply(&mut self, window: Option<(f64, f64)>) -> bool {
        let mut curves = self.live.clone();
        let has_sample_in = |cs: &[SampledCurve], w: Option<(f64, f64)>| match w {
            Some((lo, hi)) => cs.iter().any(|c| {
                c.samples
                    .iter()
                    .any(|s| s.y.is_finite() && s.x >= lo && s.x <= hi)
            }),
            None => cs.iter().any(|c| c.samples.iter().any(|s| s.y.is_finite())),
        };
        let showed_a_curve = has_sample_in(&curves, self.window);
        for c in curves.iter_mut() {
            if matches!(c.kind, CurveKind::Cartesian(_)) {
                let domain = match window {
                    Some((lo, hi)) => (lo, hi),
                    None => c.domain,
                };
                let spec = epher_core::graph::CurveSpec {
                    kind: c.kind.clone(),
                    domain,
                    fill: c.fill,
                };
                if let Ok(samples) = sample_spec(&spec, 120, &self.env) {
                    // A re-sample that loses every point never wipes
                    // drawn samples.
                    if !samples.is_empty() || c.samples.is_empty() {
                        c.samples = samples;
                    }
                }
            }
        }
        if showed_a_curve && !has_sample_in(&curves, window) {
            return false; // bounced: the plot stays exactly as it was
        }
        self.render = curves;
        self.window = window;
        true
    }

    /// The pane's graph_html gate: it renders `html! {}` — no curve,
    /// no axes, nothing — exactly when this is true.
    fn pane_blank(&self) -> bool {
        match self.window {
            Some((lo, hi)) => geometry_in(&self.render, lo, hi).is_none(),
            None => geometry(&self.render).is_none(),
        }
    }
}

#[test]
fn zooming_toward_a_curve_s_undefined_region_bounces_and_keeps_the_pane() {
    // The report's sequence: `graph ln(x)` auto-fits to its full
    // (-10, 10) domain, so the left half of the plot is x < 0, where ln
    // has no values. The cursor rests over that half (viewBox x = 170
    // of 48..632, data x ≈ -5.8) and the user scrolls up a few notches.
    // Before the fix the third notch committed a window every re-sample
    // of which errors — the pane lost the curve (in v0.9.8 entirely,
    // html! {}, axes and all) and the only way back was clearing the
    // results pane (zooming out with the cursor near the window's far
    // edge pins that edge and never re-crosses x = 0). Now the third
    // notch bounces — its window holds none of the curve — and the
    // plot stays exactly as it was.
    let mut z = ZoomState::new("ln(x)");
    assert!(!z.pane_blank(), "the plot draws before any zoom");

    let mut applied = 0;
    for _ in 0..8 {
        if z.wheel(170.0, -100.0) {
            applied += 1;
        }
        assert!(
            !z.pane_blank(),
            "the pane must never blank, whatever the wheel does"
        );
    }
    assert_eq!(
        applied, 2,
        "the third notch bounced instead of entering ln's dead half"
    );
    let (lo, hi) = z.window.expect("a live window after zooming in");
    assert!(
        hi > 0.0,
        "the window kept a foothold in defined x: ({lo}, {hi})"
    );
    assert!(
        z.render[0].samples.iter().any(|s| s.y.is_finite()),
        "the published curve still has samples"
    );

    // A window with no sample of the curve in it is refused outright,
    // however it was reached.
    assert!(!z.apply(Some((-7.5, -0.01))), "a dead window is refused");
    assert!(!z.pane_blank());

    // Zooming out still works exactly as before, in either direction
    // and as many notches as the user likes.
    for _ in 0..6 {
        assert!(z.wheel(340.0, 300.0), "zoom-out notches apply");
        assert!(!z.pane_blank());
    }
    let (lo, hi) = z.window.expect("window set");
    assert!(hi - lo > z.base_span, "the window widened past the base");
}

#[test]
fn zoom_base_falls_back_to_the_domains_when_the_samples_are_gone() {
    // geometry() needs one finite sample anywhere; when a state has
    // none (the animation tick can produce this: it re-samples live
    // curves as a constant slides through an undefined region and
    // commits even empty results), the old base lookup returned None
    // and both zoom callbacks bailed before touching the window — the
    // controls' dead state. The domains take over instead.
    let mut c = curve("ln(x)");
    assert!(epher_web::zoom_base(&[c.clone()]).is_some());
    c.samples.clear();
    assert!(
        geometry(&[c.clone()]).is_none(),
        "the degraded state is real"
    );
    assert_eq!(
        epher_web::zoom_base(&[c]),
        Some((-10.0, 10.0)),
        "the domain union keeps the controls alive"
    );
}

#[test]
fn a_script_scoped_def_keeps_zoom_and_reset_working_after_the_scope_closes() {
    // The reported incident, replayed end to end: the front page's
    // planck example defines the function and graphs it in ONE
    // submitted script. The web submit runs that script in a scope that
    // closes before the session is published, and its defs cross only
    // by `share` (ADR-0012 amendment) — so the curve keeps its drawn
    // samples but every re-sample ran against a def-less env, which
    // answers `Ok` with no points (the wipe): wheel zoom bounced as a
    // silent no-op and Reset blanked the whole pane. The pane now keeps
    // the draw-time env and absorbs it before re-sampling.
    let mut session = Session::default();
    session.begin_script();
    assert!(
        !session
            .submit("def planck(x) = (2 * h * c ^ 2) / ((x * 1e-9) ^ 5 * (exp((h * c) / ((x * 1e-9) * k_b * 5778)) - 1))")
            .contains("error")
    );
    let spec = parse_graph_source("planck(x) from 100 to 2000").unwrap();
    let samples = sample_spec(&spec, 120, session.env()).unwrap();
    assert_eq!(samples.len(), 120, "the draw-time env samples the curve");
    let draw_env = session.env().clone();
    session.end_script();
    assert!(
        sample_spec(&spec, 120, session.env()).unwrap().is_empty(),
        "the published session lost the def (the wipe signature)"
    );

    // What `sampling_env` builds for the pane: session env + absorbed
    // draw-time snapshot.
    let mut env = session.env().clone();
    env.absorb_defs(&draw_env);
    let curve = SampledCurve {
        source: "planck(x) from 100 to 2000".to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples,
        fill: spec.fill,
    };
    let mut z = ZoomState::sampled(curve, env);
    assert!(!z.pane_blank(), "the drawn plot renders");

    // Wheel: the re-samples are faithful, so every notch applies.
    for _ in 0..3 {
        assert!(z.wheel(340.0, -100.0), "zoom-in notches apply");
        assert!(!z.pane_blank(), "the pane never blanks");
    }
    // Reset rebuilds the drawn plot: window cleared, samples intact.
    assert!(z.apply(None), "reset applies");
    assert!(z.window.is_none());
    assert!(!z.pane_blank());
    assert!(
        z.render[0].samples.iter().all(|s| s.y.is_finite()),
        "reset re-samples the curve fully"
    );
}

#[test]
fn a_lost_draw_env_never_blanks_the_pane_it_just_rendered() {
    // Defense in depth: even when the sampling env CANNOT re-sample the
    // curve (the draw-time snapshot is gone; sample_spec answers Ok
    // with no points), neither zoom nor reset may blank a pane that
    // just rendered — drawn samples are never wiped, so the pane stays
    // visible (stale but honest) instead of rendering `html! {}`.
    let mut session = Session::default();
    session.begin_script();
    let _ = session.submit("def planck(x) = (2 * h * c ^ 2) / ((x * 1e-9) ^ 5 * (exp((h * c) / ((x * 1e-9) * k_b * 5778)) - 1))");
    let spec = parse_graph_source("planck(x) from 100 to 2000").unwrap();
    let samples = sample_spec(&spec, 120, session.env()).unwrap();
    session.end_script();
    let curve = SampledCurve {
        source: "planck(x) from 100 to 2000".to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples,
        fill: spec.fill,
    };
    // The def-less published env, no snapshot absorbed.
    let mut z = ZoomState::sampled(curve, session.env().clone());
    assert!(!z.pane_blank());
    for _ in 0..3 {
        assert!(
            z.wheel(340.0, -100.0),
            "zoom keeps applying (the drawn samples stay visible)"
        );
        assert!(!z.pane_blank());
    }
    assert!(z.apply(None), "reset applies");
    assert!(!z.pane_blank(), "reset must never blank the pane");
}

// ===== the solar pane's time knob (ADR-0090 + the ADR-0091 amendment) =====

#[test]
fn solar_time_knob_spans_the_outermost_displayed_orbit_and_play_keeps_the_24s_cycle() {
    // The guide promises "press the play button to watch the planets
    // move". The knob's sweep is the orbital period of the OUTERMOST
    // body the legend still shows (ADR-0091): one cycle — 200 ticks at
    // the 120 ms cadence, ~24 s — completes exactly that orbit.
    // Unchecking the outermost planet hands the sweep to the next one
    // out; with nothing orbit-bearing displayed the ADR-0090 month
    // window stands.
    let jd = 2_461_366.5;
    let scene = epher_core::astro::solar_scene(jd).expect("the scene builds");

    // Everything displayed: Pluto's ~248-year orbit, one sweep.
    let (lo, hi) = solar_slider_span_shown(jd, &scene, &[]);
    let width = hi - lo;
    assert!(
        (88_000.0..94_000.0).contains(&width),
        "one cycle is Pluto's orbit: {width} days"
    );
    assert!((lo + hi - 2.0 * jd).abs() < 1e-9, "centered on jd");

    // Hide Pluto: Neptune's ~165-year orbit takes over.
    let (lo8, hi8) = solar_slider_span_shown(jd, &scene, &[9]);
    let width8 = hi8 - lo8;
    assert!(
        (58_000.0..62_000.0).contains(&width8),
        "Neptune takes the sweep: {width8} days"
    );
    assert!(
        width8 < width,
        "hiding the outermost planet shortens the sweep"
    );

    // Hide every orbit-bearing body: the month fallback keeps the pane
    // alive (the ADR-0039 empty pane still animates).
    let (flo, fhi) = solar_slider_span_shown(jd, &scene, &[1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert_eq!((flo, fhi), solar_slider_span(jd), "the month fallback");

    // The base −10..10 span keeps the historical 0.1 step exactly.
    assert!((epher_web::play_step(-10.0, 10.0) - 0.1).abs() < 1e-9);
    // Whatever the span, a play cycle stays 200 ticks: Pluto's sweep
    // steps ~453 days per tick, Earth-only ~1.8 days.
    assert!((epher_web::play_step(lo, hi) - width / 200.0).abs() < 1e-9);
    let (elo, ehi) = solar_slider_span_shown(jd, &scene, &[1, 2, 4, 5, 6, 7, 8, 9]);
    assert!(
        ((ehi - elo) - epher_core::astro::SIDEREAL_YEAR_DAYS).abs() < 5.0,
        "Earth-only sweep is one year: {}",
        ehi - elo
    );
}

#[test]
fn the_solar_knob_resolves_through_the_draw_env_like_the_curve_knobs() {
    // The examples page opens `const t = now()` + `solar3d t` as a
    // script; the constant evaporates from the session when the scope
    // closes, and the knob must still resolve against the pane's
    // draw-time environment (the 88faecc rule, now asserted for the
    // solar list too).
    let mut s = Session::new();
    s.begin_script();
    s.submit_quiet("const t = now()");
    let draw_env = s.env().clone();
    s.end_script();
    assert!(s.const_sources().get("t").is_none());
    assert_eq!(
        epher_web::solar_slider_names("t", &s, Some(&draw_env)),
        vec!["t".to_string()]
    );
    let v = tune_value(&s, Some(&draw_env), "t").expect("draw-time value");
    let (lo, hi) = epher_web::solar_slider_span(v);
    assert!(hi - lo > 50.0, "a month-wide window, not ±2: {lo}..{hi}");
}

// ===== the solar pane says when it is: the time knob's value (ADR-0106, #453) =====

#[test]
fn a_solar_time_knob_shows_the_date_and_time_with_the_julian_date_beside_it() {
    // The knob's value cell stops printing a bare Julian Date: it names
    // the calendar date and clock time, the Julian Date sits beside it,
    // and the cell's title is the pane's epoch label - every piece a
    // core helper's own spelling, so the knob, the epoch line and the
    // `date`/`time` builtins can never disagree. JD 2459031.5 is
    // 2020-07-01 00:00 UTC.
    let v = epher_web::solar_knob_value(2_459_031.5);
    assert_eq!(v.date_time, "2020-07-01 00:00");
    assert_eq!(v.jd.as_deref(), Some("JD 2459031.5"));
    assert_eq!(v.title, "2020-07-01 00:00 UTC · JD 2459031.5");
    // One JD spelling: three decimals at most, trailing zeros dropped.
    let later = epher_web::solar_knob_value(2_461_404.057);
    assert_eq!(later.date_time, "2026-12-29 13:22");
    assert_eq!(later.jd.as_deref(), Some("JD 2461404.057"));
}

#[test]
fn a_solar_time_knob_degrades_to_the_julian_date_before_the_calendar_epoch() {
    // A Julian Date the calendar conversion refuses never breaks the
    // knob: the cell says the Julian Date alone, as the epoch line does.
    let v = epher_web::solar_knob_value(-1.0);
    assert_eq!(v.date_time, "JD -1");
    assert_eq!(v.jd, None, "nothing to put beside the Julian Date");
    assert_eq!(v.title, "JD -1");
    // The calendar's own epoch, JD 0, still converts (astronomical
    // numbering): 1 January -4712 at noon.
    let epoch = epher_web::solar_knob_value(0.0);
    assert_eq!(epoch.date_time, "-4712-01-01 12:00");
}

// ===== the time knob on every solar pane (#458, ADR-0109) =====

#[test]
fn a_solar_pane_lists_its_constant_knobs_or_one_anonymous_time_knob() {
    // The rule (#458): a pane with no solar scene lists no time knob; a
    // solar pane whose time expression references tunable constants
    // lists exactly those constants and no synthetic knob; a solar pane
    // whose expression references none - a literal `jd(2020, 7, 1)` or
    // `now()` - lists one anonymous `t` knob bound to the scene's own
    // instant.
    let s = Session::new();
    assert!(epher_web::solar_pane_knobs(None, false, &s, None).is_empty());
    assert!(epher_web::solar_pane_knobs(Some("now()"), false, &s, None).is_empty());

    let literal = epher_web::solar_pane_knobs(Some("jd(2020, 7, 1)"), true, &s, None);
    assert_eq!(
        literal,
        vec![epher_web::SolarKnob {
            name: "t".to_string(),
            synthetic: true,
        }],
        "a literal instant gets the anonymous t knob"
    );
    assert_eq!(
        epher_web::solar_pane_knobs(Some("now()"), true, &s, None),
        literal,
        "a literal now() gets the same anonymous t knob"
    );

    // A constant the user defined: exactly the constant knob, no second
    // synthetic knob, even when the constant happens to be named `t`.
    let mut s = Session::new();
    s.submit_quiet("const t = now()");
    assert_eq!(
        epher_web::solar_pane_knobs(Some("t"), true, &s, None),
        vec![epher_web::SolarKnob {
            name: "t".to_string(),
            synthetic: false,
        }],
        "the constant knob is not the synthetic one"
    );
    s.submit_quiet("const a = 30");
    assert_eq!(
        epher_web::solar_pane_knobs(Some("t + a"), true, &s, None),
        vec![
            epher_web::SolarKnob {
                name: "a".to_string(),
                synthetic: false,
            },
            epher_web::SolarKnob {
                name: "t".to_string(),
                synthetic: false,
            },
        ],
        "every tunable constant the time expression references gets a knob"
    );

    // A script-scoped constant evaporates from the session but stays in
    // the pane's draw-time env: it is still a constant knob, not the
    // synthetic one.
    let mut s = Session::new();
    s.begin_script();
    s.submit_quiet("const clock = now()");
    let draw_env = s.env().clone();
    s.end_script();
    assert!(s.const_sources().get("clock").is_none());
    assert_eq!(
        epher_web::solar_pane_knobs(Some("clock"), true, &s, Some(&draw_env)),
        vec![epher_web::SolarKnob {
            name: "clock".to_string(),
            synthetic: false,
        }]
    );
}

// ===== anchored knob + sweep bands (#459, ADR-0107 / ADR-0109) =====

#[test]
fn the_sweep_band_pins_the_knob_span_to_its_reference_orbit() {
    // The sweep selector's pure rule: Inner pins one cycle to Mars's
    // orbit (~687 days) and Giants to Jupiter's (~4333 days), read from
    // the FULL scene whatever the legend hides; All keeps ADR-0091's
    // outermost shown orbit rule and the month fallback when nothing is
    // shown.
    use epher_core::astro::SolarBand;
    let jd = 2_461_366.5;
    let scene = epher_core::astro::solar_scene(jd).expect("the scene builds");

    let (ilo, ihi) = epher_web::solar_band_span(jd, SolarBand::Inner, &scene, &[]);
    let inner = ihi - ilo;
    assert!(
        (680.0..695.0).contains(&inner),
        "Inner is Mars's orbit (~687 days): {inner}"
    );
    assert!(
        (ilo + ihi - 2.0 * jd).abs() < 1e-9,
        "centred on the drawn instant"
    );

    let (glo, ghi) = epher_web::solar_band_span(jd, SolarBand::Giants, &scene, &[]);
    let giants = ghi - glo;
    assert!(
        (4300.0..4370.0).contains(&giants),
        "Giants is Jupiter's orbit (~4333 days): {giants}"
    );
    assert!(
        (glo + ghi - 2.0 * jd).abs() < 1e-9,
        "centred on the drawn instant"
    );

    // A fixed band ignores the legend: unchecking Mars, Jupiter, or
    // every planet leaves its reference orbit's span untouched.
    let none_shown = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    assert_eq!(
        epher_web::solar_band_span(jd, SolarBand::Inner, &scene, &none_shown),
        (ilo, ihi)
    );
    assert_eq!(
        epher_web::solar_band_span(jd, SolarBand::Giants, &scene, &none_shown),
        (glo, ghi)
    );
    assert_eq!(
        epher_web::solar_band_span(jd, SolarBand::Inner, &scene, &[4]),
        (ilo, ihi)
    );
    assert_eq!(
        epher_web::solar_band_span(jd, SolarBand::Giants, &scene, &[5]),
        (glo, ghi)
    );

    // All follows the outermost SHOWN orbit: Pluto with everything
    // shown, Neptune with Pluto hidden, the month fallback with none.
    let (alo, ahi) = epher_web::solar_band_span(jd, SolarBand::All, &scene, &[]);
    assert!(
        (88_000.0..94_000.0).contains(&(ahi - alo)),
        "All = Pluto: {}",
        ahi - alo
    );
    let (nlo, nhi) = epher_web::solar_band_span(jd, SolarBand::All, &scene, &[9]);
    assert!(
        (58_000.0..62_000.0).contains(&(nhi - nlo)),
        "All = Neptune: {}",
        nhi - nlo
    );
    let (flo, fhi) = epher_web::solar_band_span(jd, SolarBand::All, &scene, &none_shown);
    assert_eq!((flo, fhi), solar_slider_span(jd), "the month fallback");
}

#[test]
fn a_solar_time_knob_stays_anchored_while_scrubbed_and_recentres_on_a_change() {
    // The anchored-window rule (ADR-0109, superseding the value-centred
    // span): the window is drawn around the pane's drawn instant when
    // the pane appears or a structural change lands, and while the user
    // scrubs the SAME min and max stay put; only the value travels
    // inside them. A drag from 50% to 80% of the track therefore lands
    // at 80% of the window that existed when the drag began, and two
    // drags advance linearly (each step is the same fraction of one
    // window) instead of compounding as a re-centred track does.
    use epher_core::astro::SolarBand;
    let jd = 2_461_366.5;
    let scene = epher_core::astro::solar_scene(jd).expect("the scene builds");

    // A fresh pane (no anchored window yet) draws it around the drawn
    // instant, centred there under the sweep band.
    let anchored = epher_web::solar_knob_window(None, jd, SolarBand::All, &scene, &[]);
    let width = anchored.1 - anchored.0;
    assert!((anchored.0 + anchored.1 - 2.0 * jd).abs() < 1e-9);
    assert!((88_000.0..94_000.0).contains(&width));

    // While scrubbing, the anchored window does not follow the value:
    // the value at 50% and at 80% of the track both see the same
    // min/max, so the thumb stays where the pointer put it.
    let at50 = anchored.0 + 0.5 * width;
    let at80 = anchored.0 + 0.8 * width;
    let window_at_50 =
        epher_web::solar_knob_window(Some(anchored), at50, SolarBand::All, &scene, &[]);
    let window_at_80 =
        epher_web::solar_knob_window(Some(anchored), at80, SolarBand::All, &scene, &[]);
    assert_eq!(window_at_50, anchored);
    assert_eq!(window_at_80, anchored);
    // 50% → 80% moves the value by 0.3 of one anchored window.
    assert!(((at80 - at50) / width - 0.3).abs() < 1e-9);
    // Two such drags compound linearly: another 0.3 of the SAME
    // window, not an exponential step from a re-centred one.
    let at_110 = anchored.0 + 1.1 * width;
    let window_after_second =
        epher_web::solar_knob_window(Some(anchored), at_110, SolarBand::All, &scene, &[]);
    assert_eq!(window_after_second, anchored);
    assert!(((at_110 - at80) - (at80 - at50)).abs() < 1e-9);

    // A structural change (legend toggle, preset, sweep change, fresh
    // pane, start of play) drops the anchor: the window re-centres on
    // the current value, thumb back in the middle.
    let recentred = epher_web::solar_knob_window(None, at80, SolarBand::All, &scene, &[]);
    assert!((recentred.0 + recentred.1 - 2.0 * at80).abs() < 1e-9);
    assert_eq!(recentred.1 - recentred.0, width);

    // The anchored window keeps the band's width, too: switching the
    // sweep re-draws the window around the current value.
    let inner_now = epher_web::solar_knob_window(None, at80, SolarBand::Inner, &scene, &[]);
    let inner_width = inner_now.1 - inner_now.0;
    assert!((680.0..695.0).contains(&inner_width));
    assert!((inner_now.0 + inner_now.1 - 2.0 * at80).abs() < 1e-9);
    // And once drawn, a fixed band's anchored window stays put as the
    // value scrubs even with its reference body hidden.
    let pinned = epher_web::solar_knob_window(
        Some(inner_now),
        at80 + 300.0,
        SolarBand::Inner,
        &scene,
        &[4],
    );
    assert_eq!(pinned, inner_now);
}
