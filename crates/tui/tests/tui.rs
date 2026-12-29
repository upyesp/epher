use epher_core::Sample;
use epher_core::Session;
use epher_tui::{answer_fits, render_ascii, render_ascii3d, render_ascii_data, App};

fn app_session_constant(app: &App, name: &str) -> epher_core::Value {
    app.session()
        .env()
        .constant(name)
        .cloned()
        .unwrap_or(epher_core::Value::float(f64::NAN))
}

#[test]
fn answer_routing_follows_the_web_rule() {
    // ADR-0056: one short answer stays on the answer line; empty,
    // multi-line, and over-cap results go to the result pane.
    assert!(answer_fits("= 4", true));
    assert!(answer_fits("= 4", false));
    assert!(!answer_fits("", true), "empty renders nowhere");
    assert!(
        !answer_fits("= 2\n= 4", true),
        "a transcript is never a one-line answer"
    );
    // The caps count the whole line, "= " prefix included, exactly as
    // the web's rule counts the result text.
    assert!(
        !answer_fits(&format!("= {}", "3".repeat(43)), true),
        "over the desktop cap the answer moves to the pane"
    );
    assert!(answer_fits(&format!("= {}", "3".repeat(42)), true));
    // The narrow stack uses the phone-like cap, like the web on mobile.
    assert!(answer_fits(&format!("= {}", "3".repeat(22)), false));
    assert!(!answer_fits(&format!("= {}", "3".repeat(23)), false));
}

#[test]
fn submit_evaluates_against_persistent_env() {
    let mut app = App::default();
    app.set_input("x = 5; x + 1");
    app.submit();
    // A script shows every answer it produced, in order (ADR-0052).
    assert_eq!(app.result(), "= 5\n= 6");
    app.set_input("x * 2");
    app.submit();
    assert_eq!(app.result(), "= 10");
    assert_eq!(app.history().len(), 2);
}

#[test]
fn app_with_session_starts_from_seeded_history() {
    let mut app = App::with_session(Session::with_history(vec!["old  = 1".to_string()]));
    assert_eq!(app.history().len(), 1);
    app.set_input("1 + 1");
    app.submit();
    assert_eq!(app.result(), "= 2");
    assert_eq!(app.history().len(), 2);
}

#[test]
fn errors_are_shown_not_crashing() {
    let mut app = App::default();
    app.set_input("1/0");
    app.submit();
    assert_eq!(app.result(), "error: division by zero");
}

#[test]
fn empty_input_does_nothing() {
    let mut app = App::default();
    app.submit();
    assert_eq!(app.result(), "");
    assert_eq!(app.history().len(), 0);
}

#[test]
fn graph_command_samples_expression() {
    let mut app = App::default();
    app.submit_graph("x ^ 2", &Localizer::resolve(None, &[]))
        .expect("graph should sample");
    assert_eq!(app.graph().len(), 1);
    assert_eq!(app.graph()[0].samples.len(), 120);
    app.submit_graph("1 / x", &Localizer::resolve(None, &[]))
        .expect("graph should sample");
    assert_eq!(app.graph().len(), 2, "curves overlay");
}

#[test]
fn graph_command_uses_session_functions() {
    let mut app = App::default();
    app.set_input("def f(x) = x ^ 3");
    app.submit();
    app.submit_graph("f(x)", &Localizer::resolve(None, &[]))
        .expect("graph should sample");
    assert_eq!(app.graph().len(), 1);
    assert_eq!(app.graph()[0].samples.len(), 120);
}

#[test]
fn a_wrong_variable_graph_shows_the_error_and_keeps_the_control_curve() {
    // `graph sin(s)` never references x: the result line names the
    // plot variable (ticket #430) and the pane keeps the control
    // curve and its interest points.
    let localizer = Localizer::resolve(None, &[]);
    let mut app = App::default();
    app.submit_graph("sin(x)", &localizer)
        .expect("the control plots");
    assert_eq!(app.graph().len(), 1);
    assert!(
        !app.pois().is_empty(),
        "the control keeps its interest points"
    );

    app.submit_graph("sin(s)", &localizer)
        .expect_err("the wrong-variable plot is rejected");
    // the localized line carries fluent's bidi isolates around the
    // interpolated names; strip them to assert on the visible text
    let stripped: String = app
        .result()
        .chars()
        .filter(|c| *c != '\u{2068}' && *c != '\u{2069}')
        .collect();
    assert!(
        stripped.contains("free variable(s) x"),
        "the error names x: {stripped}"
    );
    assert_eq!(app.graph().len(), 1, "a rejected plot stores nothing");
    assert!(!app.pois().is_empty());
}

#[test]
fn graph_command_records_source_for_caption() {
    let mut app = App::default();
    assert_eq!(app.graph().len(), 0);
    app.submit_graph("x ^ 2", &Localizer::resolve(None, &[]))
        .expect("graph should sample");
    assert_eq!(app.graph()[0].source, "x ^ 2");
}

#[test]
fn graph_clear_empties_the_plot() {
    let mut app = App::default();
    app.submit_graph("x ^ 2", &Localizer::resolve(None, &[]))
        .expect("graph should sample");
    app.submit_graph("clear", &Localizer::resolve(None, &[]))
        .expect("clear should work");
    assert!(app.graph().is_empty());
    assert!(app.pois().is_empty());
}

#[test]
fn data_plots_own_the_pane_and_render_ascii() {
    let mut app = App::default();
    app.submit_graph(
        "scatter({1, 2, 3}, {2, 4, 6})",
        &Localizer::resolve(None, &[]),
    )
    .expect("scatter should plot");
    let data = app.data().expect("a data plot");
    assert_eq!(data.points, vec![(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)]);
    let fit = data.fit.expect("fit");
    assert!((fit.fit.a - 2.0).abs() < 1e-9 && (fit.fit.b).abs() < 1e-9);
    // the scatter draws glyphs
    let ascii = render_ascii_data(data, 40, 12);
    assert!(ascii.contains('o'), "{ascii}");
    // a plain curve command displaces the data plot
    app.submit_graph("x", &Localizer::resolve(None, &[]))
        .expect("curve should sample");
    assert!(app.data().is_none());
    assert_eq!(app.graph().len(), 1);
    // and a data plot displaces the curves back
    app.submit_graph(
        "histogram({1, 2, 2, 3, 3, 3, 4}, 4)",
        &Localizer::resolve(None, &[]),
    )
    .expect("histogram should plot");
    assert!(app.graph().is_empty());
    let hist = app.data().expect("a histogram");
    let counts: Vec<f64> = hist.bins.iter().map(|(_, _, c)| *c).collect();
    assert_eq!(counts, vec![1.0, 2.0, 3.0, 1.0]);
    let ascii = render_ascii_data(hist, 40, 12);
    assert!(ascii.contains('█'), "{ascii}");
    app.submit_graph(
        "boxplot({1, 2, 2, 3, 3, 3, 9})",
        &Localizer::resolve(None, &[]),
    )
    .expect("boxplot should plot");
    let boxed = app.data().expect("a boxplot");
    assert_eq!(boxed.boxplot, Some([1.0, 2.0, 3.0, 3.0, 9.0]));
    let ascii = render_ascii_data(boxed, 40, 12);
    assert!(ascii.contains('┼'), "{ascii}");
    // clear empties the data plot too
    app.submit_graph("clear", &Localizer::resolve(None, &[]))
        .expect("clear should work");
    assert!(app.data().is_none());
}

#[test]
fn graph_reports_points_of_interest() {
    let mut app = App::default();
    app.submit_graph("x ^ 2 - 1", &Localizer::resolve(None, &[]))
        .expect("graph should sample");
    let pois = app.pois();
    assert!(
        pois.iter()
            .any(|p| p.kind == epher_core::graph::InterestKind::Root && (p.x - 1.0).abs() < 1e-3),
        "root near x=1 in {pois:?}"
    );
    app.submit_graph("2 - x", &Localizer::resolve(None, &[]))
        .expect("graph should sample");
    assert!(app
        .pois()
        .iter()
        .any(|p| p.kind == epher_core::graph::InterestKind::Intersection));
}

#[test]
fn graph_parses_parametric_polar_and_domains() {
    let mut app = App::default();
    app.submit_graph("param t, t ^ 2 from 0 to 3", &Localizer::resolve(None, &[]))
        .expect("parametric should sample");
    app.submit_graph("polar 2", &Localizer::resolve(None, &[]))
        .expect("polar should sample");
    assert_eq!(app.graph().len(), 2);
    assert!(app
        .submit_graph("x from 5 to -5", &Localizer::resolve(None, &[]))
        .is_err());
}

fn curve_of(ys: &[f64]) -> epher_core::graph::SampledCurve {
    let samples = ys
        .iter()
        .enumerate()
        .map(|(i, y)| Sample { x: i as f64, y: *y })
        .collect::<Vec<_>>();
    let expr = epher_core::parse("0").unwrap();
    epher_core::graph::SampledCurve {
        source: "test".to_string(),
        kind: epher_core::graph::CurveKind::Cartesian(expr),
        domain: (0.0, (ys.len() - 1) as f64),
        samples,
        fill: None,
    }
}

#[test]
fn render_ascii_plots_a_diagonal() {
    let samples = vec![
        Sample { x: 0.0, y: 0.0 },
        Sample { x: 1.0, y: 1.0 },
        Sample { x: 2.0, y: 2.0 },
    ];
    let curves = [curve_of(&[0.0, 1.0, 2.0])];
    assert_eq!(render_ascii(&curves, 3, 3, None), "··o\n·o·\no··");
    let _ = samples;
}

#[test]
fn render_ascii_handles_empty_and_non_finite() {
    assert_eq!(render_ascii(&[], 3, 3, None), "");
    let expr = epher_core::parse("0").unwrap();
    let c = epher_core::graph::SampledCurve {
        source: "test".to_string(),
        kind: epher_core::graph::CurveKind::Cartesian(expr),
        domain: (0.0, 1.0),
        samples: vec![
            Sample {
                x: f64::NAN,
                y: 0.0,
            },
            Sample {
                x: 0.0,
                y: f64::INFINITY,
            },
            Sample { x: 1.0, y: 1.0 },
        ],
        fill: None,
    };
    let out = render_ascii(&[c], 3, 3, None);
    assert!(out.contains('o'));
    assert!(!out.contains("NaN"));
}

#[test]
fn render_ascii_marks_axes_when_zero_is_inside() {
    // y = x on [-2, 2]: zero is strictly inside both ranges, so a vertical
    // and a horizontal axis must appear (the curve glyph wins on overlap).
    let expr = epher_core::parse("x").unwrap();
    let c = epher_core::graph::SampledCurve {
        source: "x".to_string(),
        kind: epher_core::graph::CurveKind::Cartesian(expr),
        domain: (-2.0, 2.0),
        samples: vec![
            Sample { x: -2.0, y: -2.0 },
            Sample { x: -1.0, y: -1.0 },
            Sample { x: 0.0, y: 0.0 },
            Sample { x: 1.0, y: 1.0 },
            Sample { x: 2.0, y: 2.0 },
        ],
        fill: None,
    };
    let out = render_ascii(&[c], 5, 5, None);
    assert!(out.contains('|'), "vertical axis: {out}");
    assert!(out.contains('-'), "horizontal axis: {out}");
}

#[test]
fn render_ascii_uses_distinct_glyphs_and_fills() {
    let expr = epher_core::parse("0").unwrap();
    let a = epher_core::graph::SampledCurve {
        source: "a".to_string(),
        kind: epher_core::graph::CurveKind::Cartesian(expr.clone()),
        domain: (0.0, 1.0),
        samples: vec![Sample { x: 0.0, y: 0.0 }, Sample { x: 1.0, y: 1.0 }],
        fill: Some(epher_core::graph::Fill::Below),
    };
    let b = epher_core::graph::SampledCurve {
        source: "b".to_string(),
        kind: epher_core::graph::CurveKind::Cartesian(expr),
        domain: (0.0, 1.0),
        samples: vec![Sample { x: 0.0, y: 1.0 }, Sample { x: 1.0, y: 0.0 }],
        fill: None,
    };
    let out = render_ascii(&[a, b], 4, 4, None);
    assert!(out.contains('o'), "first curve glyph: {out}");
    assert!(out.contains('x'), "second curve glyph: {out}");
    assert!(out.contains('.'), "fill shading: {out}");
}

// --- shell commands through the App seam (ADR-0010) ---

use epher_i18n::Localizer;
use epher_shell::plain;
use epher_store::persist::{history as load_history, load_language};
use epher_store::{DocStore, FsStore};

fn scratch_store() -> (DocStore<FsStore>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let store = DocStore::new(FsStore::new(dir.path()));
    (store, dir)
}

#[test]
fn submit_line_dispatches_save_and_persists() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.set_input("def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)");
    app.submit();
    app.set_input("save fib");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &Localizer::resolve(Some("en"), &[]));
    assert_eq!(app.result(), "saved fib");
    assert_eq!(store.list_functions().unwrap().len(), 1);
    // commands must not enter history
    assert_eq!(app.history().len(), 1);
    assert!(app.input().is_empty());
}

#[test]
fn submit_line_evaluates_and_persists_history() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.set_input("2 + 3");
    app.submit_line("2 + 3", &store, &Localizer::resolve(Some("en"), &[]));
    assert_eq!(app.result(), "= 5");
    assert_eq!(
        load_history(&store).unwrap(),
        vec!["2 + 3  = 5".to_string()]
    );
}

// The display preferences are subscribed like the language and the theme
// (ADR-0010 amendment, 2026-11-28): a reload re-reads what another
// frontend's Settings menu saved, and the next submit renders by it.
// A repeating float is what the exact toggle shows (ADR-0051).
#[test]
fn a_foreign_display_preference_change_reaches_the_app_at_its_reload() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    let mut localizer = Localizer::resolve(Some("en"), &[]);
    app.set_input("2 / 3.0");
    app.submit();
    assert_eq!(app.result(), "= 2/3", "exact fractions are on by default");

    // The desktop app's Settings menu turned them off, picked a notation,
    // and switched the separators on (ADR-0043).
    epher_store::persist::save_exact(&store, false).unwrap();
    epher_store::persist::save_format(&store, "engineering").unwrap();
    epher_store::persist::save_separators(&store, true).unwrap();

    epher_tui::reload_preferences(&store, &mut app, &mut localizer);
    assert_eq!(
        app.display_prefs(),
        epher_core::DisplayPrefs {
            exact_fractions: false,
            notation: epher_core::Notation::Engineering,
            separators: true,
        }
    );
    app.set_input("2 / 3.0");
    app.submit();
    assert_eq!(app.result(), "= 666.6666666666666e-3", "the notation wins");

    epher_store::persist::save_format(&store, "auto").unwrap();
    epher_tui::reload_preferences(&store, &mut app, &mut localizer);
    app.set_input("12345678.5");
    app.submit();
    assert_eq!(
        app.result(),
        "= 12\u{2009}345\u{2009}678.5",
        "separators on"
    );
    app.set_input("2 / 3.0");
    app.submit();
    assert_eq!(app.result(), "= 0.666666666667", "exact fractions off");
}

#[test]
fn submit_line_keeps_multi_statement_scripts_as_one_history_entry() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.submit_line(
        "x = 10; x + 5",
        &store,
        &Localizer::resolve(Some("en"), &[]),
    );
    // One entry, semicolons intact, with the last answer appended;
    // the result area shows every answer in order (ADR-0052).
    assert_eq!(app.result(), "= 10\n= 15");
    assert_eq!(
        load_history(&store).unwrap(),
        vec!["x = 10; x + 5  = 15".to_string()]
    );
    // `save script` persists the whole script the user entered.
    app.submit_line(
        "save script demo",
        &store,
        &Localizer::resolve(Some("en"), &[]),
    );
    let saved = store.list_scripts().unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].name, "demo");
    assert_eq!(saved[0].source, "x = 10; x + 5");
}

#[test]
fn submit_line_keeps_mixed_graph_scripts_as_one_history_entry() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.submit_line(
        "graph x ^ 2; 2 + 2",
        &store,
        &Localizer::resolve(Some("en"), &[]),
    );
    assert_eq!(app.result(), "= 4");
    assert_eq!(
        load_history(&store).unwrap(),
        vec!["graph x ^ 2; 2 + 2  = 4".to_string()]
    );
}

#[test]
fn submit_line_reports_the_new_language() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    let new_lang = app.submit_line("language fr", &store, &Localizer::resolve(Some("en"), &[]));
    assert_eq!(new_lang, Some("fr".to_string()));
    assert_eq!(plain(app.result().to_string()), "language set to fr");
    assert_eq!(load_language(&store).unwrap(), Some("fr".to_string()));
}

#[test]
fn submit_line_keeps_graph_special_case() {
    let mut app = App::default();
    let (store, _keep) = scratch_store();
    app.submit_line("graph x ^ 2", &store, &Localizer::resolve(Some("en"), &[]));
    // ADR-0027: graphing prints nothing to the answer line.
    assert_eq!(app.result(), "");
    assert_eq!(app.graph().len(), 1);
    // Graph commands join the history list like every submitted line.
    assert_eq!(app.history(), ["graph x ^ 2".to_string()]);
}

#[test]
fn submit_line_records_a_table_in_history() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.submit_line(
        "table sin(x) from 0 to 3",
        &store,
        &Localizer::resolve(Some("en"), &[]),
    );
    // The table itself lands in the result area (multi-line text).
    assert!(
        app.result().contains("x"),
        "the table renders: {}",
        app.result()
    );
    // The command joins the history list like every submitted line (the
    // graph precedent, ADR-0027): picking it loads the command, and
    // re-running it regenerates the table.
    assert_eq!(app.history(), ["table sin(x) from 0 to 3".to_string()]);
    assert_eq!(
        load_history(&store).unwrap(),
        vec!["table sin(x) from 0 to 3".to_string()]
    );
}

// ===== 3D surfaces and animation (ADR-0015) =====

#[test]
fn graph3d_samples_and_clears() {
    let (store, _keep) = scratch_store();
    let mut app = App::with_session(epher_core::Session::new());
    app.submit_line(
        "graph3d x ^ 2 + y ^ 2",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    assert_eq!(app.result(), "");
    assert_eq!(app.surfaces().len(), 1);
    assert_eq!(app.history(), ["graph3d x ^ 2 + y ^ 2".to_string()]);

    // A second surface overlays.
    app.submit_line(
        "graph3d x - y",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    assert_eq!(app.surfaces().len(), 2);

    app.submit_line(
        "graph3d clear",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    assert!(app.surfaces().is_empty());
}

#[test]
fn graph3d_rejects_nonsense() {
    let (store, _keep) = scratch_store();
    let mut app = App::with_session(epher_core::Session::new());
    app.submit_line(
        "graph3d x +",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    assert!(app.result().starts_with("error"), "got: {:?}", app.result());
    assert!(app.surfaces().is_empty());
}

#[test]
fn arrows_rotate_the_view_and_pitch_is_clamped() {
    let (store, _keep) = scratch_store();
    let mut app = App::with_session(epher_core::Session::new());
    app.submit_line(
        "graph3d x ^ 2 + y ^ 2",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    let before = *app.view();
    app.rotate_view(0.15, 0.0);
    assert!((app.view().yaw - before.yaw - 0.15).abs() < 1e-9);
    for _ in 0..50 {
        app.rotate_view(0.0, 0.3);
    }
    assert!(app.view().pitch <= 1.4 + 1e-9);
}

#[test]
fn space_toggles_play_and_tick_animates_the_constant() {
    let (store, _keep) = scratch_store();
    // A constant referenced by a curve is the animation target.
    let mut s = epher_core::Session::new();
    s.submit("const a = 1");
    let mut app = App::with_session(s);
    app.submit_line(
        "graph a * x ^ 2",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    assert!(app.toggle_play());
    let play = app.play().unwrap().clone();
    assert_eq!(play.name, "a");
    assert_eq!(play.step, 0.1);

    // Each tick advances the constant and re-samples the curve.
    let before = app.graph()[0].samples.clone();
    app.tick();
    let after = app.graph()[0].samples.clone();
    let v: f64 = match app_session_constant(&app, "a") {
        epher_core::Value::Float(f) => f,
        _ => panic!("constant a must be a float"),
    };
    assert!((v - 1.1).abs() < 1e-9);
    // The curve resampled: samples at a=1.1 differ from a=1.
    assert!(before
        .iter()
        .zip(&after)
        .any(|(x, y)| (x.y - y.y).abs() > 1e-9));

    // Toggling again stops.
    assert!(!app.toggle_play());
    assert!(app.play().is_none());
}

#[test]
fn tick_wraps_the_constant_within_its_play_bounds() {
    let (store, _keep) = scratch_store();
    let mut s = epher_core::Session::new();
    s.submit("const a = 1");
    let mut app = App::with_session(s);
    app.submit_line(
        "graph a * x",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    assert!(app.toggle_play());
    let lo = app.play().unwrap().lo;
    // 40 ticks of 0.1 from 1.0 with hi = 3.0: wrap back to lo = -1.0.
    for _ in 0..40 {
        app.tick();
    }
    let v = app_session_constant(&app, "a");
    let v = match v {
        epher_core::Value::Float(f) => f,
        _ => panic!(),
    };
    let hi = app.play().unwrap().hi;
    assert!(v >= lo && v <= hi);
}

#[test]
fn render_ascii3d_draws_the_wireframe() {
    use epher_core::graph::{sample_surface, View3D};
    let env = epher_core::Env::default();
    let s = sample_surface("x ^ 2 - y ^ 2", 20, &env).unwrap();
    let out = render_ascii3d(&[s], &View3D::default(), 40, 12);
    assert!(!out.is_empty());
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 12);
    assert!(lines.iter().all(|l| l.chars().count() <= 40));
    // Depth glyphs and the frame are present.
    assert!(out.contains('*') || out.contains('+') || out.contains('.'));
    assert!(out.contains('o'));
}

#[test]
fn render_ascii3d_is_empty_without_surfaces() {
    assert_eq!(
        render_ascii3d(&[], &epher_core::graph::View3D::default(), 40, 12),
        ""
    );
}

#[test]
fn submit_line_splits_semicolon_statements() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.set_input("graph sin(x); graph cos(x)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &Localizer::resolve(Some("en"), &[]));
    // both curves overlay the plot, each a separate statement (the event
    // loop, not submit_line, clears the input after Enter)
    assert_eq!(app.graph().len(), 2);
}

#[test]
fn submit_line_skips_empty_semicolon_pieces() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.set_input("2 + 3;;;");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &Localizer::resolve(Some("en"), &[]));
    assert_eq!(app.result(), "= 5");
    assert_eq!(app.history().len(), 1);
}

// --- keypad mode (ADR-0016) ---

#[test]
fn keypad_insert_appends_token() {
    let mut app = App::default();
    assert!(!app.keypad_focused());
    app.keypad_open();
    assert!(app.keypad_focused());
    // The digits bank is first, like the web's "123" tab.
    assert_eq!(app.keypad_bank(), "123");
    app.keypad_insert(); // (0,0) = C clears the input
    assert_eq!(app.input(), "");
    app.keypad_move(1, 0); // (1,0) = 7
    app.keypad_insert();
    assert_eq!(app.input(), "7");
    app.keypad_move(-1, 1); // (0,1) = ⌫
    app.keypad_insert();
    assert_eq!(app.input(), "");
}

#[test]
fn keypad_digits_bank_mirrors_the_web_tab() {
    let mut app = App::default();
    app.keypad_open();
    // The digits bank is frozen at its five rows (ADR-0042 amendment):
    // changes need the project owner's explicit approval.
    let digits = epher_tui::banks()[0].1;
    assert_eq!(digits.len(), 5);
    let flats: Vec<&str> = digits
        .iter()
        .flat_map(|r| r.iter())
        .map(|(d, _)| *d)
        .collect();
    assert_eq!(
        flats,
        [
            "C", "⌫", "(", ")", "÷", "7", "8", "9", "×", "−", "4", "5", "6", "+", "^", "1", "2",
            "3", ";", ",", "0", ".", "\u{23CE}", "="
        ]
    );
    // The newline key inserts a real newline (ADR-0016 amendment): the
    // entry composes multi-line scripts, and submit splits on them.
    app.keypad_set(4, 2);
    app.keypad_insert();
    assert_eq!(app.input(), "\n");
    app.clear_input();
    // % lives on the num bank (ADR-0042 amendment - the digits bank is
    // exactly full), and on an empty entry the auto-ans kicks in: an
    // operator continues from the answer.
    app.keypad_cycle(3); // 123 -> trig -> fn -> num
    assert_eq!(app.keypad_bank(), "num");
    app.keypad_set(2, 2); // % sits mid-grid now that random keys joined
    app.keypad_insert();
    assert_eq!(app.input(), "ans%");
    app.clear_input();
    app.keypad_cycle(-3); // back to digits for the keys below
                          // ÷/×/− display the glyphs but insert the language's ASCII tokens.
    assert_eq!(digits[0][4].1, "/");
    assert_eq!(digits[1][3].1, "*");
    assert_eq!(digits[1][4].1, "-");
    // ÷ on an empty entry continues from the answer (ADR-0042 auto-ans).
    app.keypad_set(0, 4);
    app.keypad_insert();
    assert_eq!(app.input(), "ans/");
    app.clear_input();
    app.push_char('x');
    app.keypad_set(0, 4);
    app.keypad_insert();
    assert_eq!(app.input(), "x/");
    // "=" marks the submit; C and ⌫ act, not insert.
    app.keypad_set(4, 3);
    assert!(app.keypad_is_submit());
    app.keypad_set(0, 0);
    app.keypad_insert();
    assert_eq!(app.input(), "");
}

#[test]
fn keypad_move_wraps_around_edges() {
    let mut app = App::default();
    app.keypad_open();
    app.keypad_move(0, -1); // from col 0 → col 4
    assert_eq!(app.keypad_col(), 4);
    app.keypad_move(-1, 0); // from row 0 → the digits bank's last row
    assert_eq!(app.keypad_row(), 4);
    assert_eq!(app.keypad_col(), 3, "the frozen last row has four keys");
    app.keypad_move(1, 0); // wraps back to row 0
    assert_eq!(app.keypad_row(), 0);
}

#[test]
fn keypad_banks_cycle_and_reset_the_highlight() {
    let mut app = App::default();
    app.keypad_open();
    assert_eq!(app.keypad_bank(), "123");
    app.keypad_move(2, 4); // somewhere inside
    app.keypad_cycle(1);
    assert_eq!(app.keypad_bank(), "trig");
    assert_eq!((app.keypad_row(), app.keypad_col()), (0, 0));
    app.keypad_cycle(-1); // back to digits, wrapping through the front
    assert_eq!(app.keypad_bank(), "123");
    app.keypad_cycle(-1); // …and on to the last bank
    assert_eq!(app.keypad_bank(), "astro");
    app.keypad_insert(); // (0,0) of astro = jd
    assert_eq!(app.input(), "jd(");
    // var keeps its spot in the middle of the pack (web tab order)
    app.keypad_select_bank(8);
    assert_eq!(app.keypad_bank(), "var");
    app.keypad_insert(); // (0,0) of var = pi
    assert_eq!(app.input(), "jd(pi");
}

#[test]
fn keypad_close_clears_focus_state() {
    let mut app = App::default();
    app.keypad_open();
    assert!(app.keypad_focused());
    app.keypad_close();
    assert!(!app.keypad_focused());
}

#[test]
fn bank_tabs_reach_every_bank_without_the_old_cycle_key() {
    // The ADR-0033 amendment: the bank tabs wrap over two rows of five,
    // the arrows climb into them and Enter selects, so Shift+Tab is
    // free to walk the area focus in reverse. Astro is reachable by
    // arrows alone: Right wraps the half, Down swaps it.
    let mut app = App::default();
    app.keypad_navigate(-1, 0);
    assert!(app.keypad_tab_active());
    app.keypad_tab_select(); // tab (0, 0) = 123
    assert_eq!(app.keypad_bank(), "123");
    app.keypad_navigate(-1, 0); // climb again at 123's tab
    app.keypad_navigate(1, 0); // lower half
    for _ in 0..4 {
        app.keypad_navigate(0, 1);
    }
    assert_eq!(app.keypad_tab_pos(), (1, 4));
    app.keypad_tab_select();
    assert_eq!(app.keypad_bank(), "astro");
    assert_eq!(app.keypad_scroll_offset(), 0);
    assert!(!app.keypad_tab_active());
}

#[test]
fn keypad_scrolls_follow_the_highlight_and_reset_with_the_bank() {
    // ADR-0016 amendment: tall banks scroll inside the panel's five key
    // rows; arrow travel scrolls the highlight into view, and the
    // offset resets when the bank changes.
    let mut app = App::default();
    app.keypad_select_bank(9); // astro, twelve rows
    for _ in 0..6 {
        app.keypad_move(1, 0);
    }
    assert_eq!(app.keypad_row(), 6);
    assert_eq!(
        app.keypad_scroll_offset(),
        2,
        "row six needs the view scrolled two rows down"
    );
    app.keypad_move(-1, 0);
    assert_eq!(app.keypad_scroll_offset(), 2, "up inside the view holds");
    app.keypad_move(-1, 0);
    assert_eq!(app.keypad_scroll_offset(), 2);
    app.keypad_move(-1, 0);
    assert_eq!(app.keypad_scroll_offset(), 2);
    app.keypad_move(-1, 0);
    assert_eq!(app.keypad_scroll_offset(), 2, "row two is still in view");
    app.keypad_move(-1, 0);
    assert_eq!(
        app.keypad_scroll_offset(),
        1,
        "crossing the top edge scrolls the view up"
    );
    // A bank change starts that bank from its top.
    app.keypad_cycle(1); // astro wraps to 123
    assert_eq!(app.keypad_scroll_offset(), 0);
    // The wheel clamps at the top instead of going negative.
    app.keypad_select_bank(9);
    app.keypad_scroll(-3);
    assert_eq!(app.keypad_scroll_offset(), 0, "saturating at the top");
    app.keypad_scroll(2);
    assert_eq!(app.keypad_scroll_offset(), 2);
}

#[test]
fn keypad_has_the_graph_commands() {
    let mut app = App::default();
    app.keypad_open();
    app.keypad_select_bank(8); // var: web tab order puts it after 0x
    app.keypad_move(1, 2); // row 1, col 2 of the var bank
    app.keypad_insert();
    assert_eq!(app.input(), "graph ");
}

#[test]
fn keypad_covers_every_function_that_was_missing() {
    // The banks grew to the full language (ADR-0019): every function,
    // constant, and command from the guide's reference must be
    // reachable from the keypad.
    let mut tokens = Vec::new();
    for bank in epher_tui::banks() {
        for row in bank.1 {
            for (disp, token) in *row {
                let _ = disp;
                tokens.push(token.trim_end_matches('(').trim());
            }
        }
    }
    for name in [
        "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "deg", "rad",
        "atan2", "exp", "log2", "logb", "cbrt", "root", "hypot", "trunc", "sign", "min", "max",
        "gcd", "lcm", "mod", "fact", "ncr", "npr", "sum", "product", "mean", "median", "variance",
        "stdev", "frac", "dec", "big", "bin", "oct", "hex", "phi", "x", "t", "ans", "graph",
        "graph3d", "table", "sin", "cos", "tan", "ln", "log", "sqrt", "abs", "floor", "ceil",
        "round", "pi", "e", "tau",
        // the keypad's clear/history KEYS are gone (ADR-0016 amendment);
        // the commands stay in the language, tested in submit tests
        // the condensed astro bank (ADR-0037; the full set lives on the
        // web keypad's Astro tab)
        "jd", "now", "lst", "kepler", "ra", "decl", "dist", "alt", "mag", "rise", "set", "illum",
        "diam", "delta_t", "airmass", "dawes", "dist_mod", "mag2jy", "hms2deg", "solar3d", "az",
        "transit", "phase", "mjd", "deg2hms",
    ] {
        assert!(tokens.contains(&name), "the keypad is missing {name}");
    }
}

/// The keypad and the core catalog must agree on what is a function
/// (ADR-0016 amendment, the `now` bug): a key that inserts a bare
/// catalog function name - `deg`, `now`, `bin` - hands the parser an
/// unbound name, never a call, so such a key must insert `name(`
/// instead. The reverse guards typos: a token ending in `(` must name
/// a real catalog function, or the key inserts a dead token.
#[test]
fn keypad_function_keys_match_the_core_catalog() {
    let functions: std::collections::HashSet<&str> = epher_core::catalog()
        .iter()
        .chain(epher_core::supplementary_catalog().iter())
        .filter(|e| e.kind == epher_core::CatalogKind::Function)
        .map(|e| e.name)
        .collect();
    for bank in epher_tui::banks() {
        for row in bank.1 {
            for &(display, token) in *row {
                assert!(
                    !functions.contains(token),
                    "bank {}: key {display} inserts the bare function \
                     {token}; it must insert {token}( so the entry parses \
                     as a call",
                    bank.0
                );
                if let Some(name) = token.strip_suffix('(') {
                    if !name.is_empty()
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
                        assert!(
                            functions.contains(name),
                            "bank {}: key {display} calls {name}, which the \
                             catalog does not declare",
                            bank.0
                        );
                    }
                }
            }
        }
    }
}

// ===== menus, themes, and file prompts (ADR-0017) =====

#[test]
fn poi_list_setting_toggles_and_persists() {
    let mut app = App::with_session(epher_core::Session::new());
    let (store, _keep) = scratch_store();
    assert!(app.poi_list(), "shown by default");
    app.toggle_pois();
    assert!(!app.poi_list());
    epher_store::persist::save_pois(&store, app.poi_list()).unwrap();
    assert_eq!(
        epher_store::persist::load_pois(&store).unwrap(),
        Some(false)
    );
    app.set_pois(true);
    assert!(app.poi_list());
}

#[test]
fn theme_command_sets_and_persists_the_theme() {
    let mut app = App::with_session(epher_core::Session::new());
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    app.submit_line("theme night", &store, &localizer);
    assert_eq!(app.theme(), epher_tui::Theme::Night);
    assert_eq!(
        epher_store::persist::load_theme(&store).unwrap().as_deref(),
        Some("night")
    );
    app.submit_line("theme bogus", &store, &localizer);
    assert_eq!(
        app.theme(),
        epher_tui::Theme::Night,
        "bad theme must not change the palette"
    );
}

#[test]
fn menu_navigation_and_actions() {
    let mut app = App::with_session(epher_core::Session::new());
    app.menu_open(0);
    assert_eq!(app.menu_active(), Some((0, 0)));
    // File leads with the examples browser (ADR-0077).
    assert_eq!(
        app.menu_activate(),
        Some(epher_tui::MenuAction::BrowseExamples)
    );
    app.menu_open(0);
    app.menu_move(0, 1);
    assert_eq!(app.menu_activate(), Some(epher_tui::MenuAction::OpenScript));
    app.menu_open(0);
    app.menu_move(0, 2);
    assert_eq!(app.menu_activate(), Some(epher_tui::MenuAction::SaveScript));
    assert_eq!(app.menu_active(), None);

    // File ends with Quit (ADR-0023, ADR-0025): four items now: example
    // scripts, open script, save script, quit. History has no file
    // items: the share icon moves it between devices (ADR-0027
    // amendment).
    assert_eq!(app.menu_len(0), 4);
    app.menu_open(0);
    app.menu_move(0, 3);
    assert_eq!(app.menu_activate(), Some(epher_tui::MenuAction::Quit));
    assert_eq!(app.menu_active(), None);

    // Right arrow from the last menu (Settings) wraps to the first.
    app.menu_open(4);
    app.menu_move(1, 0);
    assert_eq!(app.menu_active(), Some((0, 0)));
    // Graph menu: clear graph, then copy points of interest (ADR-0038
    // amendment - the menu spelling of the web heading's copy button).
    app.menu_open(2);
    assert_eq!(app.menu_len(2), 2);
    assert_eq!(app.menu_activate(), Some(epher_tui::MenuAction::ClearGraph));
    app.menu_open(2);
    app.menu_move(0, 1);
    assert_eq!(app.menu_activate(), Some(epher_tui::MenuAction::CopyPois));
    // Help sits ABOVE Settings (ADR-0038 amendment): slot 3 is the
    // guide plus the keypad key help (ADR-0039), slot 4 the settings.
    app.menu_open(3);
    assert_eq!(app.menu_len(3), 3);
    assert_eq!(app.menu_activate(), Some(epher_tui::MenuAction::OpenGuide));
    // Settings moved to slot 4: the POI-list checkbox (ADR-0019), then
    // theme radios, then languages, then the result-display rows
    // (ADR-0043).
    app.menu_open(4);
    assert_eq!(app.menu_len(4), 15);
    assert_eq!(app.menu_activate(), Some(epher_tui::MenuAction::TogglePois));
    app.menu_open(4);
    app.menu_move(0, 1);
    assert_eq!(
        app.menu_activate(),
        Some(epher_tui::MenuAction::SetTheme("light"))
    );
    app.menu_open(4);
    for _ in 0..5 {
        app.menu_move(0, 1);
    }
    assert_eq!(
        app.menu_activate(),
        Some(epher_tui::MenuAction::SetLanguage("zh-CN"))
    );

    // Typing a character dismisses the menu (the event loop calls
    // menu_close before push_char; here we check the state transitions
    // the loop relies on).
    app.menu_open(0);
    app.menu_close();
    assert_eq!(app.menu_active(), None);
}

#[test]
fn clear_graph_empties_the_pane() {
    let dir = std::env::temp_dir().join(format!("epher-tui-clear-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let store = epher_store::DocStore::new(epher_store::FsStore::new(&dir));
    let localizer = epher_i18n::Localizer::resolve(None, &[]);
    let mut app = App::with_session(epher_core::Session::new());
    app.submit_line("graph x ^ 2", &store, &localizer);
    assert!(!app.graph().is_empty());
    app.clear_graph();
    assert!(app.graph().is_empty());
    assert!(app.surfaces().is_empty());
    // The menu spelling and the typed commands agree.
    app.submit_line("graph x ^ 3", &store, &localizer);
    assert!(!app.graph().is_empty());
    app.submit_line("graph clear", &store, &localizer);
    assert!(app.graph().is_empty());
}

#[test]
fn guide_loads_from_disk_when_opened_and_miss_reports_paths() {
    // The guide text comes from the installed files at open (ADR-0053);
    // the binary carries none of it. EPHER_GUIDE_DIR points the loader
    // at the repo's site/guide for the test.
    let src = guide_source_dir();
    std::env::set_var("EPHER_GUIDE_DIR", &src);
    let mut app = App::with_session(epher_core::Session::new());
    app.guide_open();
    app.guide_load("en");
    let (_, md) = app.guide_text().expect("guide text loaded");
    assert!(md.as_deref().unwrap().contains("epher user guide"));
    // A language change reloads from that locale's file.
    app.guide_load("de");
    let (locale, md) = app.guide_text().expect("german guide loaded");
    assert_eq!(locale, "de");
    assert!(!md.as_deref().unwrap().is_empty());
    // No installed files: the pager can say where it looked.
    let empty = std::env::temp_dir().join(format!("epher-tui-guide-miss-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&empty);
    std::env::set_var("EPHER_GUIDE_DIR", &empty);
    let mut app = App::with_session(epher_core::Session::new());
    app.guide_open();
    app.guide_load("en");
    let (_, md) = app.guide_text().expect("the miss is recorded, not a panic");
    assert!(md.is_err());
    std::env::remove_var("EPHER_GUIDE_DIR");
}

#[test]
fn guide_view_opens_scrolls_and_closes() {
    let mut app = App::with_session(epher_core::Session::new());
    assert!(!app.guide_active());
    app.guide_open();
    assert!(app.guide_active());
    assert_eq!(app.guide_offset(), Some(0));
    app.guide_scroll(5);
    assert_eq!(app.guide_offset(), Some(5));
    app.guide_scroll(-20); // clamps at zero
    assert_eq!(app.guide_offset(), Some(0));
    app.guide_scroll_to(usize::MAX); // End: clamped to content at draw time
    assert_eq!(app.guide_offset(), Some(usize::MAX));
    app.guide_close();
    assert!(!app.guide_active());
    // The installed guide renders in every interface language: the
    // loader reads the repo's site/guide/*.md when EPHER_GUIDE_DIR
    // points at it (the content is not compiled in, ADR-0053).
    let src = guide_source_dir();
    for l in epher_i18n::SUPPORTED_LOCALES {
        let md = std::fs::read_to_string(src.join(epher_guide::file_name(l)))
            .expect("guide source next to the repo");
        let lines = epher_guide::render_text(&md);
        assert!(!lines.is_empty());
        assert!(lines
            .iter()
            .any(|t| matches!(t, epher_guide::TLine::Heading(1, _))));
    }
}

/// The repo's site/guide directory from the test's working directory
/// (crates/tui during cargo test).
fn guide_source_dir() -> std::path::PathBuf {
    let mut p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("../../site/guide");
    p
}

#[test]
fn prompt_prefill_edits_at_the_caret() {
    // ADR-0017 amendment: the save prompt's prefill is editable text,
    // the caret moves (arrows/click), Backspace deletes before it,
    // typed characters insert at it, Delete removes under it.
    let mut app = App::default();
    app.prompt_start(epher_tui::PromptKind::SaveScript);
    // The caret starts at HOME (the audit's prefill trap): the prefill
    // stays fully editable, but a typed name lands in front of it
    // where the eye is, instead of appending past an unnoticed
    // `epher-script.epher`.
    assert_eq!(app.prompt_caret(), 0);
    // A typed character prefixes the prefill.
    app.prompt_push('x');
    assert_eq!(
        app.prompt_active(),
        Some((epher_tui::PromptKind::SaveScript, "xepher-script.epher"))
    );
    // Right moves through the prefill; Backspace deletes before the
    // caret, Delete removes under it.
    app.prompt_edge(1);
    app.prompt_pop();
    assert_eq!(
        app.prompt_active(),
        Some((epher_tui::PromptKind::SaveScript, "xepher-script.ephe"))
    );
    // Left, then a typed character inserts mid-word, not at the end.
    app.prompt_nudge(-1);
    app.prompt_push('H');
    assert_eq!(
        app.prompt_active(),
        Some((epher_tui::PromptKind::SaveScript, "xepher-script.ephHe"))
    );
    // Home jumps to the start; typing prefixes the whole path.
    app.prompt_edge(-1);
    app.prompt_push('/');
    assert!(app
        .prompt_active()
        .is_some_and(|(_, b)| b.starts_with("/xepher-script.ephHe")));
    // End, one step back, then Delete removes the character the caret
    // sits on (at the very end there is nothing under it).
    app.prompt_edge(1);
    app.prompt_nudge(-1);
    app.prompt_delete();
    assert!(app
        .prompt_active()
        .is_some_and(|(_, b)| b.ends_with("ephH")));
    // A click (display column) places the caret, and Backspace deletes
    // before it: the path now starts "/xepher…", so a click on column 2
    // (past the leading "/" and "x") drops the "x".
    app.prompt_click(2);
    app.prompt_pop();
    assert!(app
        .prompt_active()
        .is_some_and(|(_, b)| b.starts_with("/epher-script.ephH")));
}

#[test]
fn file_prompt_saves_and_opens() {
    let mut app = App::with_session(epher_core::Session::new());
    app.set_input("1+1");
    let dir = std::env::temp_dir().join(format!("epher-tui-menu-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("script.epher");

    let localizer = epher_i18n::Localizer::resolve(None, &[]);
    app.prompt_start(epher_tui::PromptKind::SaveScript);
    // ADR-0027: the save prompt pre-fills the default file name; the
    // buffer stays fully editable.
    assert_eq!(
        app.prompt_active(),
        Some((epher_tui::PromptKind::SaveScript, "epher-script.epher"))
    );
    // The caret starts at home (the audit's prefill fix), so the
    // prefill clears under the caret: Delete, not Backspace.
    while app.prompt_active().is_some_and(|(_, b)| !b.is_empty()) {
        app.prompt_delete();
    }
    for c in path.to_string_lossy().chars() {
        app.prompt_push(c);
    }
    assert_eq!(
        app.prompt_submit(&localizer),
        None,
        "save must succeed and close the prompt"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "1+1");

    // Opening a script loads the file into the input.
    app.set_input("");
    app.prompt_start(epher_tui::PromptKind::OpenScript);
    for c in path.to_string_lossy().chars() {
        app.prompt_push(c);
    }
    assert_eq!(app.prompt_submit(&localizer), None);
    assert_eq!(app.input(), "1+1");

    // A missing path fails and keeps the prompt (with its text) open.
    app.prompt_start(epher_tui::PromptKind::OpenScript);
    for c in "/nonexistent/nope.epher".chars() {
        app.prompt_push(c);
    }
    assert_eq!(
        app.prompt_submit(&localizer),
        Some(epher_tui::PromptKind::OpenScript)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn osc52_copy_frames_base64() {
    let encoded = epher_tui::base64_for_osc52(b"graph x ^ 2");
    // RFC 4648 of that payload, sanity-checked against the known value.
    assert_eq!(encoded, "Z3JhcGggeCBeIDI=");
}

// ===== The history file prompts are gone (ADR-0027 amendment): the
// share icon moves history between devices, so Load/Save history no
// longer exist as file operations anywhere. =====

#[test]
fn multiline_history_entries_pick_as_one_semicolon_joined_line() {
    // A multi-line script is ONE history entry (ADR-0027 amendment);
    // record it exactly as the web submit path does.
    let script = "x = 10\ny  =  x + 5\ny ^ 2";
    let mut session = epher_core::Session::new();
    session.record(script);
    let mut app = App::with_session(session);
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    app.submit_line("1+1", &store, &localizer);
    assert_eq!(app.history(), &[script, "1+1  = 2"]);

    // The pick loads the whole script as one `; `-joined line (the TUI
    // input is one row; `;` is the same separator).
    let picked = app.history_pick_display(1).expect("multi-line entry");
    assert_eq!(picked, "x = 10; y  =  x + 5; y ^ 2");
}

// ===== SVG export from the TUI (ADR-0020) =====

#[test]
fn graph_save_writes_the_same_document_as_the_web_app() {
    let mut app = App::default();
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    app.submit_line("graph x ^ 2 - 1", &store, &en);
    let svg = _keep.path().join("tui.svg");
    app.submit_line(&format!("graph save {}", svg.display()), &store, &en);
    assert!(
        app.result().contains(svg.display().to_string().as_str()),
        "{}",
        app.result()
    );
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.starts_with("<svg "), "{doc}");
    assert!(doc.contains("y = x ^ 2 - 1"), "{doc}");
    // the shared renderer, self-contained like the copy button's output
    assert!(doc.contains("<style>"), "{doc}");
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
}

#[test]
fn graph_save_without_a_plot_or_path_names_the_problem() {
    let mut app = App::default();
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    app.submit_line("graph save", &store, &en);
    assert_eq!(app.result(), "Name a file to save to");
    let svg = _keep.path().join("empty.svg");
    app.submit_line(&format!("graph save {}", svg.display()), &store, &en);
    assert_eq!(app.result(), "Nothing is plotted");
    assert!(!svg.exists());
}

#[test]
fn graph3d_save_writes_the_orbit_pose() {
    let mut app = App::default();
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    app.submit_line("graph3d x ^ 2 - y ^ 2", &store, &en);
    app.rotate_view(0.5, 0.2);
    let svg = _keep.path().join("tui3d.svg");
    app.submit_line(&format!("graph3d save {}", svg.display()), &store, &en);
    assert!(
        app.result().contains(svg.display().to_string().as_str()),
        "{}",
        app.result()
    );
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
    assert!(doc.contains("transform=\"translate("), "{doc}");
}

// ===== History focus (ADR-0027) =====

#[test]
fn history_focus_moves_and_picks_without_running() {
    let mut app = App::with_session(epher_core::Session::with_history(vec![
        "1 + 1".to_string(),
        "2 + 2".to_string(),
        "graph x ^ 2".to_string(),
    ]));
    // Not focused by default; Tab's first stop is the keypad, and the
    // second opens the history list.
    assert!(!app.history_focused());
    app.history_open();
    assert!(app.history_focused());
    assert_eq!(app.history_sel(), 0);
    // Display order is newest-first; the selection clamps at its ends
    // (the ADR-0033 amendment: focus selections stop at their ends
    // instead of wrapping; menu popups and the bank-tab rows keep
    // wrap, the rule menu bars use).
    app.history_move(-1);
    assert_eq!(app.history_sel(), 0, "Up from the newest stops");
    app.history_move(1);
    assert_eq!(app.history_sel(), 1);
    app.history_move(1);
    assert_eq!(app.history_sel(), 2);
    app.history_move(1);
    assert_eq!(app.history_sel(), 2, "Down from the oldest stops");
    app.history_move(-1);
    assert_eq!(app.history_sel(), 1);
    // Picking loads the line into the input (replacing), leaves focus,
    // and does NOT evaluate it.
    app.set_input("leftover");
    let picked = app.history_pick().unwrap();
    assert_eq!(picked, "2 + 2");
    // The event loop applies the pick to the input.
    app.set_input(&picked);
    assert_eq!(app.input(), "2 + 2");
    assert!(!app.history_focused());
    assert!(app.result().is_empty(), "picking must not run the line");

    // Empty history: picking is None and focus ends.
    app.clear_history();
    app.history_open();
    assert!(app.history_pick().is_none());
    assert!(!app.history_focused());
}

/// ADR-0031: the Settings menu grows the three 3D fine-control rows only
/// while surfaces are displayed, and the rows are adjusted with
/// Left/Right ±0.1, clamped to −1..1 (the web sliders' range and step).
#[test]
fn view_fine_controls_appear_with_3d_and_nudge_within_range() {
    let (store, _keep) = scratch_store();
    let mut app = App::with_session(epher_core::Session::new());
    assert_eq!(app.menu_len(4), 15);
    app.submit_line(
        "graph3d x ^ 2 - y ^ 2",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    // a 3D surface, the fine controls add three rows
    assert_eq!(app.menu_len(4), 18);
    app.menu_open(4);
    app.menu_move(0, 15);
    assert_eq!(app.menu_view_item(), Some(15));
    assert_eq!(app.view_offsets(), (0.0, 0.0, 0.0));
    app.nudge_view_offset(epher_tui::ViewAxis::Horizontal, 0.1);
    assert_eq!(app.view_offsets(), (0.1, 0.0, 0.0));
    // The effective pose folds the offsets into the orbit base: +1
    // horizontal = a full π of yaw, +1 zoom halves the camera distance.
    let eff = app.effective_view();
    let base = epher_core::graph::View3D::default();
    assert!((eff.yaw - (base.yaw + 0.1 * std::f64::consts::PI)).abs() < 1e-12);
    // Clamp at both ends.
    for _ in 0..30 {
        app.nudge_view_offset(epher_tui::ViewAxis::Zoom, 0.1);
    }
    assert_eq!(app.view_offsets().2, 1.0);
    for _ in 0..30 {
        app.nudge_view_offset(epher_tui::ViewAxis::Zoom, -0.1);
    }
    assert_eq!(app.view_offsets().2, -1.0);
    // Activating a fine-control row keeps the menu open (Enter is not an
    // action for these rows; Left/Right is the gesture).
    app.menu_open(4);
    app.menu_move(0, 15);
    assert_eq!(app.menu_activate(), None);
    assert_eq!(app.menu_active(), Some((4, 15)));
    // A fresh 3D graph drawn into an empty pane resets the controls.
    app.reset_view_offsets();
    assert_eq!(app.view_offsets(), (0.0, 0.0, 0.0));
    // Clearing the graph resets them too.
    app.nudge_view_offset(epher_tui::ViewAxis::Vertical, 0.5);
    app.clear_graph();
    assert_eq!(app.view_offsets(), (0.0, 0.0, 0.0));
}

/// ADR-0031: a history pick loads the expression, without the recorded
/// answer suffix; the user can edit and re-run it directly.
#[test]
fn history_pick_drops_the_answer_suffix() {
    let mut app = App::with_session(Session::with_history(vec![
        "2 + 2  = 4".to_string(),
        "x = 10; x + 5  = 15".to_string(),
        "graph x ^ 2".to_string(),
    ]));
    app.history_open();
    // Newest first: the graph line, then the script, then 2 + 2.
    app.history_move(1);
    assert_eq!(app.history_pick(), Some("x = 10; x + 5".to_string()));
    app.history_open();
    app.history_move(2);
    assert_eq!(app.history_pick(), Some("2 + 2".to_string()));
    app.history_open();
    assert_eq!(app.history_pick(), Some("graph x ^ 2".to_string()));
}

/// ADR-0093: on an empty entry, the arrows recall history lines and
/// then walk the list the way it renders (newest on top): Down older,
/// Up newer, and either arrow starts the walk (the 2026-11-25
/// amendment: Up on a fresh entry recalls the newest line too). The
/// recalled line is the expression only (a multi-line script
/// `;`-joined like a pick), the walk's row is what the panel
/// highlights, Up from the newest returns the entry to empty, and
/// Down from the oldest stays put. Nothing runs.
#[test]
fn history_walk_recalls_lines_from_an_empty_entry_with_the_arrows() {
    let mut app = App::with_session(Session::with_history(vec![
        "1 + 1  = 2".to_string(),
        "2 + 2  = 4".to_string(),
        // Multi-line scripts are recorded verbatim, newlines intact
        // (ADR-0027 amendment); the recall `;`-joins them like a pick.
        "x = 10\nx + 5".to_string(),
    ]));
    assert_eq!(app.history_recall(), None);
    // Either arrow starts the walk (the ADR-0093 amendment): Up from a
    // fresh entry recalls the newest line too, the gesture every shell
    // teaches.
    assert!(app.history_recall_step(-1));
    assert_eq!(app.input(), "x = 10; x + 5");
    assert_eq!(app.history_recall(), Some(0));
    // Up again leaves: the entry goes back to empty, the walk ends.
    assert!(app.history_recall_step(-1));
    assert_eq!(app.input(), "");
    assert_eq!(app.history_recall(), None);
    // Down recalls the newest line first, then walks older.
    assert!(app.history_recall_step(1));
    assert_eq!(app.input(), "x = 10; x + 5");
    assert_eq!(app.cursor(), app.input().len(), "the caret sits at the end");
    assert_eq!(app.history_recall(), Some(0));
    assert!(app.history_recall_step(1));
    assert_eq!(app.input(), "2 + 2");
    assert_eq!(app.history_recall(), Some(1));
    // Down from the oldest stays put.
    assert!(app.history_recall_step(1));
    assert_eq!(app.input(), "1 + 1");
    assert_eq!(app.history_recall(), Some(2));
    assert!(!app.history_recall_step(1));
    assert_eq!(app.history_recall(), Some(2));
    // Up walks back toward newer, and from the newest returns the entry
    // to empty, ending the walk.
    assert!(app.history_recall_step(-1));
    assert_eq!(app.input(), "2 + 2");
    assert!(app.history_recall_step(-1));
    assert_eq!(app.input(), "x = 10; x + 5");
    assert!(app.history_recall_step(-1));
    assert_eq!(app.input(), "");
    assert_eq!(app.history_recall(), None);
    // Nothing runs: the result line stays empty throughout.
    assert!(app.result().is_empty(), "recalling must not run the line");

    // An empty history recalls nothing.
    let mut empty = App::with_session(Session::new());
    assert!(!empty.history_recall_step(1));
    assert_eq!(empty.input(), "");
}

/// ADR-0093: the walk outlives the first recall but ends when the entry's
/// text changes by any other hand (typing, deleting, a paste, a pick, a
/// submit, Esc, a cleared history); Tab hands the list's own arrows the
/// row the walk was on.
#[test]
fn history_walk_ends_when_the_recalled_text_changes() {
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::with_session(Session::with_history(vec![
        "1 + 1  = 2".to_string(),
        "2 + 2  = 4".to_string(),
    ]));
    app.history_recall_step(1);
    assert_eq!(app.history_recall(), Some(0));
    // Typing ends the walk: the arrows are the caret's again.
    app.push_char(' ');
    assert_eq!(app.history_recall(), None);
    app.clear_input();
    app.history_recall_step(1);
    app.pop_char();
    assert_eq!(app.history_recall(), None);
    app.clear_input();
    app.history_recall_step(1);
    app.paste_text("7");
    assert_eq!(app.history_recall(), None);
    app.clear_input();
    app.history_recall_step(1);
    // A pick (the mouse, the examples browser) replaces the entry.
    app.set_input("graph x");
    assert_eq!(app.history_recall(), None);
    // Esc ends it with the entry empty.
    app.clear_input();
    app.history_recall_step(1);
    assert!(app.history_recall().is_some());
    app.clear_input();
    assert_eq!(app.history_recall(), None);
    // A submit ends it: the entry is empty and the walk is over.
    app.history_recall_step(1);
    assert!(app.history_recall().is_some());
    app.submit_line("3 + 3", &store, &localizer);
    assert_eq!(app.input(), "");
    assert_eq!(app.history_recall(), None);
    // Clearing the history ends it too, and nothing is left to recall.
    app.history_recall_step(1);
    assert_eq!(app.history_recall(), Some(0));
    app.clear_history();
    assert_eq!(app.history_recall(), None);
    assert!(!app.history_recall_step(1));

    // Tab from a recalled row continues the list's own arrows there: the
    // highlight stays where the entry shows it.
    let mut app = App::with_session(Session::with_history(vec![
        "1 + 1  = 2".to_string(),
        "2 + 2  = 4".to_string(),
        "3 + 3  = 6".to_string(),
    ]));
    app.history_recall_step(1);
    app.history_recall_step(1);
    assert_eq!(app.history_recall(), Some(1));
    app.history_open();
    assert!(app.history_focused());
    assert_eq!(app.history_sel(), 1);
    assert_eq!(app.history_recall(), None);
    assert_eq!(app.history_pick(), Some("2 + 2".to_string()));
}

// --- mouse support (ADR-0034) ---

#[test]
fn mouse_2d_pan_zoom_and_reset_follow_the_viewport() {
    let mut app = App::default();
    app.submit_graph("x", &Localizer::resolve(None, &[]))
        .expect("graph x");
    let auto = app.graph2d_effective().expect("auto ranges");
    assert_eq!(app.graph2d_view(), None);
    // Panning right by one cell moves the window left through the data:
    // the span is unchanged, both bounds shift by -span / width.
    let (x_min, x_max, y_min, y_max) = auto;
    app.graph2d_pan(1.0, 0.0, 30, 10);
    let panned = app.graph2d_view().expect("panned view");
    let dx = -(x_max - x_min) / 30.0;
    assert!((panned.0 - (x_min + dx)).abs() < 1e-9);
    assert!((panned.1 - (x_max + dx)).abs() < 1e-9);
    assert_eq!(panned.2, y_min);
    assert_eq!(panned.3, y_max);
    // Zooming halves the spans around the center.
    let (px_min, px_max, py_min, py_max) = panned;
    app.graph2d_zoom(0.5);
    let zoomed = app.graph2d_view().expect("zoomed view");
    let cx = (px_min + px_max) / 2.0;
    let cy = (py_min + py_max) / 2.0;
    assert!((zoomed.0 - (cx - (px_max - px_min) / 4.0)).abs() < 1e-9);
    assert!((zoomed.2 - (cy - (py_max - py_min) / 4.0)).abs() < 1e-9);
    // Reset drops the override; a new graph re-fits too.
    app.graph2d_reset();
    assert_eq!(app.graph2d_view(), None);
    app.graph2d_pan(1.0, 0.0, 30, 10);
    assert!(app.graph2d_view().is_some());
    app.submit_graph("x + 1", &Localizer::resolve(None, &[]))
        .expect("graph x + 1");
    assert_eq!(app.graph2d_view(), None);
    // Clearing the graph drops the override as well.
    app.graph2d_pan(1.0, 0.0, 30, 10);
    app.submit_graph("clear", &Localizer::resolve(None, &[]))
        .expect("clear");
    assert_eq!(app.graph2d_view(), None);
}

#[test]
fn mouse_keypad_clicks_select_banks_and_cells() {
    let mut app = App::default();
    app.keypad_select_bank(8);
    assert_eq!(app.keypad_bank(), "var");
    assert_eq!((app.keypad_row(), app.keypad_col()), (0, 0));
    // A click on (1, 2) of the var bank inserts exactly that token.
    let expected = epher_tui::banks()[8].1[1][2].1;
    app.keypad_set(1, 2);
    app.keypad_insert();
    assert_eq!(app.input(), expected);
    // Clicks clamp to the clicked bank's grid: row 99 lands on the last
    // row, column 99 on that row's last cell.
    app.keypad_set(99, 99);
    let bank = epher_tui::banks()[8].1;
    assert_eq!(app.keypad_row(), bank.len() - 1);
    let last_len = bank[bank.len() - 1].len();
    assert_eq!(app.keypad_col(), last_len - 1);
}

#[test]
fn mouse_history_click_picks_the_expression_only() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    app.submit_line("1/0", &store, &Localizer::resolve(Some("en"), &[]));
    app.submit_line("2 + 2", &store, &Localizer::resolve(Some("en"), &[]));
    // Display row 0 is the newest line; its answer suffix must stay out
    // of the input (ADR-0031 + ADR-0034).
    let picked = app.history_pick_display(0).expect("newest line");
    assert_eq!(picked, "2 + 2");
    // The older line (display row 1) keeps its suffix stripped too.
    let older = app.history_pick_display(1).expect("older line");
    assert!(!older.contains("error"));
    // Out of range: nothing picked, input unchanged.
    assert_eq!(app.history_pick_display(99), None);
}

#[test]
fn mouse_double_click_resets_the_3d_pose() {
    let mut app = App::default();
    use epher_core::graph::View3D;
    app.submit_surface("x ^ 2 - y ^ 2", &Localizer::resolve(None, &[]))
        .expect("surface");
    app.rotate_view(1.0, -0.5);
    app.view_set_camera(12.0);
    assert_ne!(app.view(), &View3D::default());
    app.view_reset_pose();
    assert_eq!(app.view(), &View3D::default());
}

/// ADR-0034: panning/zooming moves samples outside the window; the
/// renderer must clip them instead of indexing out of bounds.
#[test]
fn render_ascii_clips_samples_outside_the_viewport() {
    let expr = epher_core::parse("x").unwrap();
    let c = epher_core::graph::SampledCurve {
        source: "x".to_string(),
        kind: epher_core::graph::CurveKind::Cartesian(expr),
        domain: (0.0, 2.0),
        samples: vec![
            Sample { x: 0.0, y: 0.0 },
            Sample { x: 1.0, y: 1.0 },
            Sample { x: 2.0, y: 2.0 },
        ],
        fill: None,
    };
    // A viewport far from the data draws an empty grid, no panic.
    let far = render_ascii(
        std::slice::from_ref(&c),
        5,
        5,
        Some((100.0, 101.0, 100.0, 101.0)),
    );
    assert!(!far.is_empty());
    // A zoomed window around the middle draws the curve inside it.
    let near = render_ascii(&[c], 5, 5, Some((0.8, 1.2, 0.8, 1.2)));
    assert!(near.contains('o'), "zoomed window: {near}");
}

// ===== The pane shows one kind at a time (ADR-0015 amendment) =====

#[test]
fn the_pane_shows_one_kind_at_a_time() {
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::with_session(epher_core::Session::new());

    // 2D first, then 3D: the surface replaces the curves.
    app.submit_line("graph x ^ 2", &store, &localizer);
    assert_eq!(app.graph().len(), 1);
    app.submit_line("graph3d x ^ 2 + y ^ 2", &store, &localizer);
    assert!(app.graph().is_empty(), "drawing 3D clears the 2D curves");
    assert!(app.pois().is_empty());
    assert_eq!(app.surfaces().len(), 1);

    // and back: a 2D curve replaces the surfaces.
    app.submit_line("graph sin(x)", &store, &localizer);
    assert!(app.surfaces().is_empty(), "drawing 2D clears the surfaces");
    assert_eq!(app.graph().len(), 1);

    // same-kind overlays still accumulate.
    app.submit_line("graph cos(x)", &store, &localizer);
    assert_eq!(app.graph().len(), 2);
    app.submit_line("graph3d x - y", &store, &localizer);
    assert_eq!(app.surfaces().len(), 1);
    app.submit_line("graph3d x + y", &store, &localizer);
    assert_eq!(app.surfaces().len(), 2, "3D overlays still accumulate");

    // explicit clears stay kind-specific.
    app.submit_line("graph3d clear", &store, &localizer);
    assert!(app.surfaces().is_empty());
    app.submit_line("graph3d x - y", &store, &localizer);
    app.submit_line("graph clear", &store, &localizer);
    assert!(app.graph().is_empty());
    assert_eq!(app.surfaces().len(), 1, "graph clear leaves the 3D alone");
}

#[test]
fn a_failed_switch_keeps_the_previous_kind() {
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::with_session(epher_core::Session::new());
    app.submit_line("graph x ^ 2", &store, &localizer);
    assert_eq!(app.graph().len(), 1);
    // a broken graph3d must not clear the 2D curves
    app.submit_line("graph3d x +", &store, &localizer);
    assert!(app.result().starts_with("error"), "got: {:?}", app.result());
    assert_eq!(app.graph().len(), 1, "a failed 3D keeps the curves");
}

// ===== The shared session snapshot (ADR-0010 amendment) =====

#[test]
fn session_bindings_persist_to_the_shared_store() {
    use epher_store::persist::session_bindings;
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::with_session(epher_core::Session::new());
    app.set_input("x = 5");
    app.submit_line("x = 5", &store, &localizer);
    assert_eq!(app.result(), "= 5");
    let saved = session_bindings(&store).unwrap().unwrap();
    assert_eq!(saved.len(), 2, "x and ans: {saved:?}");
    assert_eq!(saved["x"], epher_core::Value::float(5.0));
    assert_eq!(saved["ans"], epher_core::Value::float(5.0));
}

// --- the entry's caret (ADR-0035 amendment, TUI) ----------------------

#[test]
fn set_input_puts_the_caret_at_the_end() {
    let mut app = App::default();
    app.set_input("2 + 3");
    assert_eq!(app.cursor(), 5);
}

#[test]
fn arrows_move_the_caret_without_touching_the_text() {
    let mut app = App::default();
    app.set_input("abc");
    app.cursor_move(-1);
    assert_eq!(app.cursor(), 2);
    app.cursor_move(-1);
    assert_eq!(app.cursor(), 1);
    app.cursor_move(1);
    assert_eq!(app.cursor(), 2);
    app.cursor_move(1);
    app.cursor_move(1);
    assert_eq!(app.cursor(), 3);
    app.cursor_move(-1);
    app.cursor_move(-1);
    app.cursor_move(-1);
    assert_eq!(app.cursor(), 0);
}

#[test]
fn typed_characters_insert_at_the_caret() {
    let mut app = App::default();
    app.set_input("ab");
    app.cursor_move(-1);
    app.push_char('X');
    assert_eq!(app.input(), "aXb");
    assert_eq!(app.cursor(), 2);
    // a selected-range press is not a TUI concept; the caret just moves on
    app.cursor_move(1);
    app.push_char('!');
    assert_eq!(app.input(), "aXb!");
}

#[test]
fn backspace_deletes_before_the_caret() {
    let mut app = App::default();
    app.set_input("abc");
    app.cursor_move(-1);
    app.pop_char();
    assert_eq!(app.input(), "ac");
    assert_eq!(app.cursor(), 1);
    // at the very start there is nothing to delete
    app.cursor_move(-1);
    app.pop_char();
    assert_eq!(app.input(), "ac");
}

#[test]
fn shift_enter_composes_a_multiline_script_in_the_entry() {
    let mut app = App::default();
    app.set_input("x = 1");
    app.push_char('\n');
    app.push_char('y');
    app.push_char(' ');
    app.push_char('=');
    app.push_char(' ');
    app.push_char('2');
    assert_eq!(app.input(), "x = 1\ny = 2");
    assert_eq!(app.cursor(), 11);
    // the caret rides the line structure
    assert_eq!(app.cursor_line_index(), 1);
}

#[test]
fn cursor_lines_move_between_lines_keeping_the_column() {
    let mut app = App::default();
    app.set_input("ab\ncde\nf");
    app.cursor_move(-1); // end of the last line ("f")
    assert_eq!(app.cursor_line_index(), 2);
    app.cursor_line(-1);
    assert_eq!(app.cursor_line_index(), 1);
    assert_eq!(app.cursor(), 3); // "cde" column 0
    app.cursor_line(-1);
    assert_eq!(app.cursor_line_index(), 0);
    assert_eq!(app.cursor(), 0); // "ab" column 0
    app.cursor_line(1);
    assert_eq!(app.cursor_line_index(), 1);
    app.cursor_line(1);
    assert_eq!(app.cursor_line_index(), 2);
}

#[test]
fn home_and_end_jump_to_the_lines_edges() {
    let mut app = App::default();
    app.set_input("12\n345");
    app.cursor_move(-1);
    app.cursor_move(-1);
    app.cursor_line_edge(-1);
    assert_eq!(app.cursor(), 3); // start of "345"
    app.cursor_line_edge(1);
    assert_eq!(app.cursor(), 6); // end of the input
    app.cursor_line_edge(-1);
    app.cursor_move(-1);
    app.cursor_line_edge(-1);
    assert_eq!(app.cursor(), 0); // start of "12"
}

#[test]
fn a_mouse_click_places_the_caret_by_line_and_column() {
    let mut app = App::default();
    app.set_input("alpha\nbeta");
    app.cursor_to(0, 2);
    assert_eq!(app.cursor(), 2);
    app.cursor_to(1, 3);
    assert_eq!(app.cursor(), 9);
    app.cursor_to(1, 99); // beyond the line: clamps to its end
    assert_eq!(app.cursor(), 10);
    app.cursor_to(99, 0); // beyond the text: end of the input
    assert_eq!(app.cursor(), 10);
}

#[test]
fn submitting_clears_the_caret_with_the_input() {
    let mut app = App::default();
    app.set_input("1 + 1");
    app.cursor_move(-1);
    app.submit();
    assert_eq!(app.cursor(), 0);
}

// ===== solar3d (ADR-0037 + the ADR-0015 amendment) =====

#[test]
fn solar3d_draws_the_scene_and_clears_other_kinds() {
    let (store, _keep) = scratch_store();
    let localizer = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    // a 2D curve first: drawing the solar system yields the pane
    app.set_input("graph sin(x)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(!app.graph().is_empty());
    app.set_input("solar3d jd(2020, 7, 1)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.graph().is_empty(), "one kind at a time");
    assert!(app.solar().is_some());
    // the scene's positioned dots appear in the ASCII render
    let text =
        epher_tui::render_solar_ascii(app.solar().expect("scene"), &app.effective_view(), 60, 20);
    assert!(text.contains('O'), "a positioned dot is stamped: {text}");
    // clear through the same grammar
    app.set_input("solar3d clear");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.solar().is_none());
}

#[test]
fn solar3d_errors_and_save_follow_the_graph_voice() {
    let (store, _keep) = scratch_store();
    let localizer = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.set_input("solar3d bogus_name");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.result().starts_with("error:"), "{}", app.result());
    app.set_input("solar3d jd(2020, 13, 1)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.result().starts_with("error:"));
    // the save path reports the empty pane before any scene is drawn
    app.set_input("solar3d save /tmp/never-epher-tui-solar.svg");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert_eq!(app.result(), "Nothing is plotted");
}

// ===== keypad key help (ADR-0039) =====

/// The message ids `en.ftl` defines. `crates/i18n/tests/localizer.rs`
/// holds every locale to the same key set, so checking this file covers
/// all eight.
fn catalog_keys() -> std::collections::HashSet<&'static str> {
    const FTL: &str = include_str!("../../i18n/locales/en.ftl");
    FTL.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, _)| key.trim())
        .filter(|key| !key.is_empty() && !key.starts_with('#'))
        .collect()
}

#[test]
fn every_bank_token_has_a_hint_or_speaks_for_itself() {
    // Every non-digit key in every bank maps to a key-hint FTL message;
    // the digit keys 0-9 and "." are the self-evident exceptions.
    for (_label, rows) in epher_tui::banks() {
        for row in rows.iter() {
            for (disp, _insert) in row.iter() {
                let hint = epher_tui::keypad_hint_key(disp);
                if disp.chars().all(|c| c.is_ascii_digit()) || *disp == "." {
                    assert!(hint.is_none(), "{disp} needs no hint");
                } else {
                    assert!(hint.is_some(), "{disp} is missing a hint");
                    let key = hint.unwrap();
                    assert!(key.starts_with("key-hint-"), "{key}");
                    assert!(
                        catalog_keys().contains(key),
                        "{disp} names {key}, which no catalog defines; the id \
                         must match en.ftl exactly, underscores included"
                    );
                }
            }
        }
    }
}

#[test]
fn key_help_opens_scrolls_and_closes() {
    let mut app = App::default();
    app.keypad_open();
    app.keypad_cycle(1); // move off the digits bank
    assert_eq!(app.keypad_bank(), "trig");
    assert!(!app.key_help_active());
    app.key_help_open();
    assert!(app.key_help_active());
    assert_eq!(app.key_help_offset(), Some(0));
    app.key_help_scroll(3);
    assert_eq!(app.key_help_offset(), Some(3));
    app.key_help_scroll(-10);
    assert_eq!(app.key_help_offset(), Some(0));
    app.key_help_close();
    assert!(!app.key_help_active());
    assert_eq!(app.key_help_offset(), None);
}

#[test]
fn help_menu_lists_guide_and_key_help() {
    let mut app = App::default();
    assert_eq!(app.menu_len(3), 3);
    app.menu_open(3);
    app.menu_move(0, 1);
    // The activation runs through the loop's perform step; here the
    // action itself is the contract.
    assert_eq!(
        app.menu_activate(),
        Some(epher_tui::MenuAction::OpenKeyHelp)
    );
    app.key_help_open();
    assert!(app.key_help_active());
}

// --- the examples browser (ADR-0077) ---

#[test]
fn examples_browser_opens_selects_and_loads() {
    let mut app = App::default();
    assert!(!app.examples_active());
    app.examples_open();
    assert!(app.examples_active());
    // The whole fleet is listed, in catalog order.
    assert_eq!(app.examples_rows_len(), epher_scripts_catalog::count());
    // The first group is algebra/complex, so the first row is the
    // alphabetically first script there.
    assert_eq!(
        app.examples_row_path(0),
        Some("algebra/complex/complex-argument.epher")
    );
    // Selection moves over the rows and clamps.
    app.examples_select(-5);
    assert_eq!(app.examples_selection(), Some(0));
    app.examples_select(1);
    assert_eq!(app.examples_selection(), Some(1));
    // Enter replaces the input with the script's text (the Load-script
    // semantics) and closes the browser.
    app.examples_load();
    assert!(!app.examples_active(), "loading closes the browser");
    assert!(
        app.input().starts_with("/* ===="),
        "the script's text lands in the entry"
    );
}

#[test]
fn file_menu_leads_with_the_examples_browser() {
    let mut app = App::default();
    assert_eq!(app.menu_len(0), 4, "File: examples, load, save, quit");
    app.menu_open(0);
    assert_eq!(
        app.menu_activate(),
        Some(epher_tui::MenuAction::BrowseExamples)
    );
    // Activation returns the action; performing it opens the browser.
    app.examples_open();
    assert!(app.examples_active(), "activation opens the browser");
}

// --- the constants browser (ADR-0045) ---

#[test]
fn constants_browser_opens_selects_and_inserts() {
    let mut app = App::default();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    assert!(!app.constants_active());
    app.constants_open(&localizer);
    assert!(app.constants_active());
    // The first group is Math, so the first row is the alphabetically
    // first builtin: e (Euler's number, groups are ordered, not the
    // byte-sorted catalog order).
    assert_eq!(app.constants_row_name(0), Some("e"));
    // Selection moves over the constant rows and clamps.
    app.constants_select(-5);
    assert_eq!(app.constants_selection(), Some(0));
    app.constants_select(1);
    assert_eq!(app.constants_selection(), Some(1));
    // Enter inserts the selected name into the input line.
    app.set_input("2 * ");
    for _ in 0..app.constants_selection().unwrap() {
        app.constants_select(-1);
    }
    app.constants_insert();
    assert_eq!(app.input(), "2 * e");
    assert!(!app.constants_active(), "inserting closes the browser");
}

#[test]
fn help_menu_lists_constants_browser() {
    let mut app = App::default();
    assert_eq!(app.menu_len(3), 3, "Help: guide, key help, constants");
    app.menu_open(3);
    app.menu_move(0, 2);
    assert_eq!(
        app.menu_activate(),
        Some(epher_tui::MenuAction::BrowseConstants)
    );
}

#[test]
fn paste_lands_whole_text_in_the_entry_as_one_unit() {
    let mut app = App::default();
    app.paste_text("1 +\n2");
    assert_eq!(app.input(), "1 +\n2");
    // The cursor sits after what was pasted, so a follow-up paste
    // appends at the caret like typing would.
    app.paste_text(" + 3");
    assert_eq!(app.input(), "1 +\n2 + 3");
}

#[test]
fn paste_normalizes_windows_line_endings() {
    let mut app = App::default();
    app.paste_text("2 + 2\r\n3 * 3\r4 ^ 2");
    assert_eq!(app.input(), "2 + 2\n3 * 3\n4 ^ 2");
}

#[test]
fn paste_does_not_inject_ans_for_a_leading_operator() {
    let mut app = App::default();
    // Typing "+" into an empty entry means "continue from the previous
    // answer" (ADR-0042); a paste is verbatim.
    app.paste_text("+1");
    assert_eq!(app.input(), "+1");
}

#[test]
fn pasted_script_runs_on_one_enter_like_the_gui_entry() {
    let (store, _keep) = scratch_store();
    let mut app = App::default();
    // A miniature of the website's script text: banner comment, line
    // comment, blank lines, a print group. Pasted whole, one Enter
    // (the entry's submit path) runs it like the desktop and web
    // entries do, not line by line, which would die on the opening
    // unterminated `/*`.
    let script = "/* === banner ===\n   a comment block, newlines and all\n   === */\n\n// a line comment\nprint(\"half of ten:\", 10 / 2)\nprint(\"double of three:\", 3 * 2)\n";
    app.paste_text(script);
    let pasted = app.input().to_string();
    app.submit_line(&pasted, &store, &Localizer::resolve(Some("en"), &[]));
    assert!(
        app.result().contains("= half of ten: 5"),
        "{}",
        app.result()
    );
    assert!(
        app.result().contains("= double of three: 6"),
        "{}",
        app.result()
    );
    assert_eq!(
        app.history().len(),
        1,
        "one history entry for the whole paste"
    );
    assert!(app.input().is_empty(), "the entry is clean after the run");
}

#[test]
fn menu_toggle_chord_is_f9() {
    use crossterm::event::{KeyCode, KeyModifiers};
    // ADR-0017 amendment: F9 is the single menu key on every OS, the
    // cross-platform TUI convention. F10 held it until 2026-09-06;
    // Ctrl+O was briefly a macOS workaround and is gone too.
    assert!(epher_tui::is_menu_toggle_key(
        KeyCode::F(9),
        KeyModifiers::NONE
    ));
    assert!(!epher_tui::is_menu_toggle_key(
        KeyCode::F(10),
        KeyModifiers::NONE
    ));
    assert!(!epher_tui::is_menu_toggle_key(
        KeyCode::Char('o'),
        KeyModifiers::CONTROL
    ));
    assert!(!epher_tui::is_menu_toggle_key(
        KeyCode::F(8),
        KeyModifiers::NONE
    ));
}

#[test]
fn menu_toggle_flips_the_menu_open_state() {
    let mut app = App::with_session(epher_core::Session::new());
    assert_eq!(app.menu_active(), None);
    app.menu_toggle();
    assert_eq!(app.menu_active(), Some((0, 0)));
    app.menu_toggle();
    assert_eq!(app.menu_active(), None);
}

#[test]
fn a_pasted_script_can_be_reworded_and_rerun_without_colliding() {
    // the reported UX failure (ADR-0012 amendment): both scripts are
    // valid standalone, and now both also run standalone
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.submit_line(
        "const tax = 0.2; total = 100 * (1 + tax); total",
        &store,
        &en,
    );
    assert!(app.result().contains("= 120"), "{}", app.result());
    app.submit_line(
        "const tax = 0.25; total = 100 * (1 + tax); total",
        &store,
        &en,
    );
    assert!(app.result().contains("= 125"), "{}", app.result());
    // the script's constant did not leak into the session
    app.submit_line("tax", &store, &en);
    assert!(
        app.result().starts_with("error: unknown name"),
        "{}",
        app.result()
    );
}

#[test]
fn share_promotes_a_scripts_constant_to_the_session() {
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.submit_line(
        "const tax = 0.2; total = 100 * (1 + tax); share tax; total",
        &store,
        &en,
    );
    assert!(app.result().contains("= 120"), "{}", app.result());
    app.submit_line("tax", &store, &en);
    assert_eq!(app.result(), "= 0.2");
}

#[test]
fn reset_forgets_the_session_definitions() {
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.submit_line("const tax = 0.2; share tax", &store, &en);
    app.submit_line("reset", &store, &en);
    assert_eq!(
        app.result(),
        "session reset (definitions forgotten, history kept)"
    );
    app.submit_line("tax", &store, &en);
    assert!(
        app.result().starts_with("error: unknown name"),
        "{}",
        app.result()
    );
}

#[test]
fn graph_sees_a_def_from_the_same_submitted_script() {
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.submit_line("def h(x) = sin(x) + 0.1; graph h(x)", &store, &en);
    // the plot sampled: the scope env was live while the graph piece ran
    assert!(!app.result().starts_with("error"), "{}", app.result());
    assert_eq!(app.graph().len(), 1, "{}", app.result());
}

// ===== the guide's solar3d time animation (ADR-0090 + ADR-0091) =====

#[test]
fn solar_script_shaped_submission_animates_the_outermost_orbit() {
    // The guide (§1.x astronomy) hands out `const t = now(); solar3d t`:
    // a multi-piece submission runs in a script scope whose constants
    // evaporate when it closes (ADR-0012 amendment). The pane's knobs
    // must resolve against the draw-time environment — the TUI mirror
    // of the web pane's draw env — and the solar time knob spans the
    // outermost DISPLAYED orbit (ADR-0091; the terminal shows every
    // body, so Pluto's ~248-year orbit sets the sweep), not the ±2-day
    // generic large-constant window over which Earth crosses ~2° and
    // play reads as frozen.
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.submit_line("const t = now(); solar3d t", &store, &en);
    assert!(app.solar().is_some(), "the scene draws: {}", app.result());

    // Space bar starts the animation from the script-scoped constant.
    assert!(app.toggle_play(), "play must start for the script-scoped t");
    let play = app.play().expect("playing");
    let drawn = (play.lo + play.hi) / 2.0; // the span centers on the drawn jd
    let orbits: Vec<epher_core::astro::SolarPath> = app.solar().expect("scene").orbits.clone();
    let want = epher_core::astro::solar_time_span_for(drawn, &orbits);
    assert!(
        (play.lo - want.0).abs() < 1e-9 && (play.hi - want.1).abs() < 1e-9,
        "the play span is the outermost displayed orbit: {:?} vs {want:?}",
        (play.lo, play.hi)
    );
    let width = play.hi - play.lo;
    assert!(
        (88_000.0..94_000.0).contains(&width),
        "one cycle is Pluto's orbit: {width} days"
    );
    // 200 ticks per 24 s cycle (the web play cadence).
    assert!(
        (play.step - width / 200.0).abs() < 1e-9,
        "step {}",
        play.step
    );

    // A tick steps t and rebuilds the scene at the new instant.
    let before = format!("{:?}", app.solar());
    app.tick();
    let after = format!("{:?}", app.solar());
    assert_ne!(before, after, "the tick resamples the scene");

    // Stop.
    assert!(!app.toggle_play());
}

#[test]
fn solar_interactive_submission_still_animates() {
    // `const t = now()` then `solar3d t` as separate submissions: the
    // interactive path kept working and must keep its span/step (the
    // same outermost-orbit sweep as the script shape).
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.submit_line("const t = now()", &store, &en);
    app.submit_line("solar3d t", &store, &en);
    assert!(app.solar().is_some(), "{}", app.result());
    assert!(app.toggle_play());
    let play = app.play().expect("playing");
    let width = play.hi - play.lo;
    assert!(
        (88_000.0..94_000.0).contains(&width),
        "the outermost orbit sweeps: {width} days"
    );
    assert!(
        (play.step - width / 200.0).abs() < 1e-9,
        "step {}",
        play.step
    );
    let before = format!("{:?}", app.solar());
    app.tick();
    assert_ne!(before, format!("{:?}", app.solar()));
    app.toggle_play();
}

#[test]
fn surface_play_keeps_its_historical_span() {
    // Non-solar knobs are untouched: a surface's constant still plays
    // ±2 at 0.1 per tick (ADR-0015 as shipped).
    let (store, _keep) = scratch_store();
    let en = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.submit_line("const a = 1", &store, &en);
    app.submit_line("graph3d sin(a * (x ^ 2 + y ^ 2)) from -3 to 3", &store, &en);
    assert!(!app.surfaces().is_empty(), "{}", app.result());
    assert!(app.toggle_play());
    let play = app.play().expect("playing");
    assert!((play.lo - (-1.0)).abs() < 1e-9, "lo {}", play.lo);
    assert!((play.hi - 3.0).abs() < 1e-9, "hi {}", play.hi);
    assert!((play.step - 0.1).abs() < 1e-9, "step {}", play.step);
    app.toggle_play();
}

/// ADR-0094: the clear-history guard. The first Ctrl+L (or trash
/// click) clears and keeps the entries in a one-slot memory; a second
/// press puts them back in order. The store stays truthful either way
/// (the caller saves after both).
#[test]
fn clear_history_is_guarded_by_a_one_slot_restore() {
    let mut app = App::with_session(Session::with_history(vec![
        "1 + 1  = 2".to_string(),
        "2 + 2  = 4".to_string(),
    ]));
    assert!(!app.history_restore_pending());
    // The first clear: the history empties, the restore is on offer.
    assert!(!app.clear_history_guarded(), "the first press clears");
    assert!(app.history().is_empty());
    assert!(app.history_restore_pending());
    // The second press restores, in order, and the slot empties.
    assert!(app.clear_history_guarded(), "the second press restores");
    assert_eq!(app.history(), &["1 + 1  = 2", "2 + 2  = 4"]);
    assert!(!app.history_restore_pending());
    // A clear after a restore starts a fresh offer with what is there
    // now.
    assert!(!app.clear_history_guarded());
    assert!(app.history_restore_pending());
}

/// ADR-0094: the quit guard lives on the App so the loop stays thin:
/// arming explains in the status tier, disarming clears it, and the
/// loop's pre-match check quits only on the armed second `q`.
#[test]
fn the_quit_guard_arms_and_disarms_with_its_status_line() {
    let mut app = App::default();
    assert!(!app.quit_armed());
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    app.arm_quit(&localizer.lookup("tui-quit-guard"));
    assert!(app.quit_armed());
    assert_eq!(app.status(), Some("Press q again to quit"));
    // Any other key disarms and takes the guard's status line with it.
    app.disarm_quit();
    assert!(!app.quit_armed());
    assert_eq!(app.status(), None);
}

/// The ADR-0034 amendment's view helpers: 2D plots and 3D content are
/// what the Shift+arrows/zoom and orbit arms gate on, and the Shift
/// spelling moves the 2D window in the direction the key points.
#[test]
fn the_view_keys_gate_on_the_displayed_pane_kind() {
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    assert!(!app.has_2d_plot());
    assert!(!app.has_3d_view());
    app.submit_line("graph x ^ 2", &store, &localizer);
    assert!(app.has_2d_plot());
    assert!(!app.has_3d_view(), "a 2D plot is not 3D content");
    // The Shift+Left spelling moves the window toward smaller x (the
    // view travels the way the key points); Shift+Right back.
    let before = app.graph2d_effective().unwrap();
    let (w, h) = (30usize, 10usize);
    app.graph2d_pan(0.1 * w as f64, 0.0, w, h);
    let left = app.graph2d_effective().unwrap();
    assert!(left.0 < before.0, "Shift+Left moves the view left");
    app.graph2d_pan(-0.2 * w as f64, 0.0, w, h);
    let right = app.graph2d_effective().unwrap();
    assert!(right.0 > before.0, "Shift+Right moves the view right");
    // And the zoom keys narrow and widen the span around the center.
    let mid = app.graph2d_effective().unwrap();
    app.graph2d_zoom(0.8);
    let zoomed = app.graph2d_effective().unwrap();
    assert!(
        zoomed.1 - zoomed.0 < mid.1 - mid.0,
        "+ zooms in (a narrower window)"
    );

    let mut app3d = App::default();
    app3d.submit_line("graph3d x ^ 2 - y ^ 2", &store, &localizer);
    assert!(app3d.has_3d_view());
    assert!(!app3d.has_2d_plot(), "the pane shows one kind at a time");
}

/// Issue #296 + the ADR-0031 amendment: a mouse click on a fine-control
/// row selects it (the arrows adjust it) but activates nothing, so the
/// old shared-indices bug can never flip exact fractions or notation
/// again.
#[test]
fn a_click_on_a_fine_control_row_never_toggles_a_results_row() {
    let (store, _keep) = scratch_store();
    let mut app = App::with_session(epher_core::Session::new());
    app.submit_line(
        "graph3d x ^ 2 - y ^ 2",
        &store,
        &epher_i18n::Localizer::resolve(Some("en"), &[]),
    );
    // The mouse spelling of clicking the third View row: the payload
    // index is the row's own (15..=17), not the Results rows' 12..=14.
    app.menu_select(4, 17);
    assert_eq!(app.menu_view_item(), Some(17));
    assert_eq!(app.menu_activate(), None, "the click adjusts nothing");
    assert_eq!(
        app.menu_active(),
        Some((4, 17)),
        "the menu stays open with the row highlighted"
    );
    // Enter on a Results row still toggles: the indices no longer
    // collide.
    app.menu_select(4, 12);
    assert_eq!(
        app.menu_activate(),
        Some(epher_tui::MenuAction::ToggleExact)
    );
}

/// Issue #296: the save prompt's success message quotes the path that
/// was typed, and the status (not an evaluation) clears with the next
/// submit, the ADR-0079 amendment's answer-line lifecycle.
#[test]
fn the_status_tier_clears_with_the_next_submission() {
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.set_status("saved epher-script.epher");
    assert!(app.status().is_some());
    app.submit_line("2 + 2", &store, &localizer);
    assert_eq!(app.status(), None, "the evaluation replaces the line");
    assert!(!app.result_failed());
    assert_eq!(app.result(), "= 4");
    // A prompt failure joins the failure tier by flag (no prefix).
    app.set_failure("Could not write the file");
    assert!(app.result_failed());
    // And a plain result resets the flag.
    app.set_result("= 5");
    assert!(!app.result_failed());
}

// ===== per-body visibility toggles (issue #315, the ADR-0091 amendment,
// the pinned Sun and the numbered planets of ADR-0104) =====

fn a_solar_app() -> (App, tempfile::TempDir) {
    let (store, keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    app.set_input("solar3d jd(2020, 7, 1)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.solar().is_some(), "the solar pane is up");
    // The scene's dot order (ADR-0104): the Sun at the origin, then
    // Mercury..Neptune, then Pluto - ten dots, no Moon (it sat on Earth
    // to sub-pixel distance and only overpainted Earth and the Sun).
    let bodies: Vec<i64> = app
        .solar()
        .expect("scene")
        .dots
        .iter()
        .map(|d| d.body)
        .collect();
    assert_eq!(bodies, vec![10, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    (app, keep)
}

#[test]
fn a_solar_toggle_hides_and_restores_one_planet() {
    let (mut app, _keep) = a_solar_app();
    let all = app.solar_visible().expect("scene").dots.len();
    // Ordinal 1 is Mercury, the first HIDEABLE dot and body number 1;
    // the legend numbers are the toggles' addresses.
    assert!(app.solar_toggle(1));
    let visible = app.solar_visible().expect("scene");
    assert_eq!(visible.dots.len(), all - 1);
    assert!(!visible.dots.iter().any(|d| d.body == 1), "dot gone");
    assert!(
        !visible.orbits.iter().any(|p| p.body == 1),
        "orbit gone with the planet"
    );
    assert!(
        !visible.trails.iter().any(|p| p.body == 1),
        "trail gone with the planet"
    );
    // The legend lists the Sun by name first and drops the hidden
    // planet while every other keeps its number.
    let legend = epher_tui::solar_legend(app.solar().expect("scene"), app.solar_hidden());
    assert_eq!(legend.len(), all - 1);
    assert_eq!(legend[0], "Sun", "the pinned Sun carries no number");
    assert!(!legend.iter().any(|l| l.contains("Mercury")));
    assert!(
        legend[1].starts_with("2 "),
        "Venus keeps its number 2: {legend:?}"
    );
    // Toggling again restores the whole scene.
    assert!(app.solar_toggle(1));
    let visible = app.solar_visible().expect("scene");
    assert_eq!(visible.dots.len(), all);
    let legend = epher_tui::solar_legend(app.solar().expect("scene"), app.solar_hidden());
    assert_eq!(legend.len(), all);
    assert_eq!(legend[1], "1 Mercury");
    assert_eq!(legend[9], "9 Pluto");
}

#[test]
fn earth_is_an_ordinary_planet() {
    let (mut app, _keep) = a_solar_app();
    // Body 3 is Earth: unchecking it drops its orbit, trail and dot
    // and leaves no orphan behind at its place (the Moon used to stay
    // behind as a lone dot when Earth went - ADR-0104).
    assert!(app.solar_toggle(3));
    let visible = app.solar_visible().expect("scene");
    assert!(!visible.dots.iter().any(|d| d.body == 3));
    assert_eq!(visible.dots.len(), 9);
    assert!(
        !visible.dots.iter().any(|d| d.body == 11),
        "no Moon dot lingering where Earth was"
    );
    assert!(app.solar_toggle(3));
    assert_eq!(app.solar_visible().expect("scene").dots.len(), 10);
}

#[test]
fn the_sun_is_pinned_and_never_leaves_the_pane() {
    let (mut app, _keep) = a_solar_app();
    // No ordinal names the Sun: 0 is not an address, and the ordinals
    // run 1..9 over the planets only.
    assert!(!app.solar_toggle(0));
    // Hide every planet: the Sun alone remains, and the pane still
    // draws it (the ADR-0039 empty pane is gone for solar).
    for ordinal in 1..=9 {
        assert!(app.solar_toggle(ordinal), "planet {ordinal} toggles");
    }
    let visible = app.solar_visible().expect("scene");
    assert_eq!(visible.dots.len(), 1);
    assert_eq!(visible.dots[0].body, 10);
    assert!(visible.orbits.is_empty());
    assert!(visible.trails.is_empty());
    let legend = epher_tui::solar_legend(app.solar().expect("scene"), app.solar_hidden());
    assert_eq!(legend, vec!["Sun".to_string()]);
    let rendered = epher_tui::render_solar_ascii(&visible, &app.effective_view(), 60, 20);
    assert!(rendered.contains('O'), "the Sun draws alone:\n{rendered}");
    assert!(rendered.contains('S'), "and is lettered:\n{rendered}");
    // Nothing left to hide; every toggle comes back.
    assert!(!app.solar_toggle(10), "past the last planet");
    for ordinal in 1..=9 {
        assert!(app.solar_toggle(ordinal));
    }
    assert_eq!(app.solar_visible().expect("scene").dots.len(), 10);
}

#[test]
fn solar_toggles_are_independent_and_one_planet_can_remain_alone() {
    let (mut app, _keep) = a_solar_app();
    // Pluto (9) and the Moon's old key are gone; Jupiter (5) stays.
    assert!(app.solar_toggle(9), "Pluto, body 9");
    assert!(app.solar_toggle(1));
    assert!(app.solar_toggle(2));
    assert!(app.solar_toggle(3));
    assert!(app.solar_toggle(4));
    assert!(app.solar_toggle(6));
    assert!(app.solar_toggle(7));
    assert!(app.solar_toggle(8));
    let visible = app.solar_visible().expect("scene");
    assert_eq!(visible.dots.len(), 2);
    assert_eq!(visible.dots[0].body, 10);
    assert_eq!(visible.dots[1].body, 5);
    let legend = epher_tui::solar_legend(app.solar().expect("scene"), app.solar_hidden());
    assert_eq!(legend, vec!["Sun".to_string(), "5 Jupiter".to_string()]);
    // And every toggle comes back.
    for ordinal in [1, 2, 3, 4, 6, 7, 8, 9] {
        assert!(app.solar_toggle(ordinal));
    }
    assert_eq!(app.solar_visible().expect("scene").dots.len(), 10);
}

#[test]
fn the_chooser_digits_are_the_planet_numbers() {
    // `1`..`9` address Mercury..Pluto; `0` and `-` (Pluto and the Moon
    // before ADR-0104) and anything else name nothing.
    assert_eq!(epher_tui::solar_toggle_ordinal('1'), Some(1));
    assert_eq!(epher_tui::solar_toggle_ordinal('9'), Some(9));
    assert_eq!(epher_tui::solar_toggle_ordinal('0'), None);
    assert_eq!(epher_tui::solar_toggle_ordinal('-'), None);
    assert_eq!(epher_tui::solar_toggle_ordinal('v'), None);
}

#[test]
fn a_new_solar_expression_resets_the_hidden_set() {
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let (mut app, _keep2) = a_solar_app();
    assert!(app.solar_toggle(1));
    assert_eq!(app.solar_visible().expect("scene").dots.len(), 9);
    // The web's rule (issue #315): a fresh plot checks every box again.
    app.set_input("solar3d jd(2021, 3, 14)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert_eq!(
        app.solar_visible().expect("scene").dots.len(),
        app.solar().expect("scene").dots.len()
    );
    assert!(app.solar_hidden().is_empty());
}

#[test]
fn a_toggle_out_of_range_is_a_noop() {
    let (store, _keep) = scratch_store();
    let localizer = epher_i18n::Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    assert!(!app.solar_toggle(1), "no solar pane, nothing to toggle");
    app.set_input("solar3d jd(2020, 7, 1)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    let count = app.solar_visible().expect("scene").dots.len();
    assert!(!app.solar_toggle(10), "past the last planet (9)");
    assert!(!app.solar_toggle(0), "0 is no planet's number");
    assert_eq!(app.solar_visible().expect("scene").dots.len(), count);
    // The `clear` spelling empties the pane; toggles stay harmless.
    app.set_input("solar3d clear");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.solar().is_none());
    assert!(!app.solar_toggle(1));
}

// ===== solar3d save writes what the pane shows (issue #456: the
// ADR-0091 frame rule, the pinned Sun of ADR-0104) =====

/// Drive `solar3d save <dir>/<name>` through the TUI's own command path
/// and return the document it wrote.
fn save_solar(
    app: &mut App,
    store: &DocStore<FsStore>,
    dir: &std::path::Path,
    name: &str,
) -> String {
    let localizer = Localizer::resolve(Some("en"), &[]);
    let svg = dir.join(name);
    app.set_input(&format!("solar3d save {}", svg.display()));
    let line = app.input().to_string();
    app.submit_line(&line, store, &localizer);
    assert!(
        app.result().contains(svg.display().to_string().as_str()),
        "the result names the saved file: {}",
        app.result()
    );
    std::fs::read_to_string(&svg).unwrap()
}

/// The frame a solar export drew in: the transform that maps the scene
/// group's view box onto the 640×400 canvas. Two documents with the same
/// frame share it.
fn solar_frame(doc: &str) -> &str {
    const KEY: &str = "<g transform=\"";
    let at = doc.find(KEY).expect("a framed scene group");
    doc[at + KEY.len()..]
        .split('"')
        .next()
        .expect("the transform")
}

/// Story #456/1: the file the TUI saves matches the pane - a planet the
/// legend has unchecked loses its orbit, trail, dot and caption in the
/// document too, while the Sun and every other shown planet remain.
#[test]
fn solar3d_save_writes_only_the_planets_the_pane_shows() {
    let (mut app, keep) = a_solar_app();
    let (store, _keep2) = scratch_store();
    // Earth (3) and Mars (4) unchecked, as the pane's `v` chooser leaves
    // them.
    assert!(app.solar_toggle(3));
    assert!(app.solar_toggle(4));
    assert_eq!(app.solar_visible().expect("scene").dots.len(), 8);
    let doc = save_solar(&mut app, &store, keep.path(), "solar.svg");
    // neither Earth nor Mars is named or drawn
    assert!(!doc.contains("Earth"), "{doc}");
    assert!(!doc.contains("Mars"), "{doc}");
    assert_eq!(doc.matches("<circle").count(), 8, "{doc}");
    // the Sun and every other shown planet remain
    for name in [
        "Sun", "Mercury", "Venus", "Jupiter", "Saturn", "Uranus", "Neptune", "Pluto",
    ] {
        assert!(
            doc.contains(&format!("<title>{name}</title>")),
            "{name} stays: {doc}"
        );
    }
    assert!(
        doc.contains("aria-label=\"Solar system: Sun, Mercury, Venus, Jupiter, Saturn, Uranus, Neptune, Pluto\""),
        "the accessible name lists the shown bodies only: {doc}"
    );
    // the same plain, unthemed document the TUI has always written
    assert!(doc.starts_with("<svg "), "{doc}");
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
    assert!(doc.contains("<style>"), "{doc}");
}

/// Story #456/2: with every planet unchecked the file holds the pinned
/// Sun alone in the full frame - the frame of an all-shown export, as
/// the pane and the web export draw it.
#[test]
fn solar3d_save_keeps_the_full_frame_for_the_sun_alone() {
    let (mut app, keep) = a_solar_app();
    let (store, _keep2) = scratch_store();
    let all_shown = save_solar(&mut app, &store, keep.path(), "all.svg");
    assert_eq!(all_shown.matches("<circle").count(), 10, "{all_shown}");
    // every planet unchecked: the pane shows the Sun alone
    for ordinal in 1..=9 {
        assert!(app.solar_toggle(ordinal), "planet {ordinal} toggles");
    }
    assert_eq!(app.solar_visible().expect("scene").dots.len(), 1);
    let doc = save_solar(&mut app, &store, keep.path(), "sun.svg");
    assert_eq!(doc.matches("<circle").count(), 1, "{doc}");
    assert!(doc.contains("<title>Sun</title>"), "{doc}");
    assert!(
        doc.contains("aria-label=\"Solar system: Sun\""),
        "the accessible name: {doc}"
    );
    assert!(!doc.contains("<polyline"), "no orbit lines: {doc}");
    assert_eq!(
        solar_frame(&doc),
        solar_frame(&all_shown),
        "the Sun sits in the all-shown frame"
    );
}

/// Story #456/3: with no solar scene - before one is drawn, and after
/// `solar3d clear` - the save says the graph is empty and writes
/// nothing, as it always has.
#[test]
fn solar3d_save_with_no_scene_reports_the_empty_graph_and_writes_nothing() {
    let (store, keep) = scratch_store();
    let localizer = Localizer::resolve(Some("en"), &[]);
    let mut app = App::default();
    let svg = keep.path().join("never.svg");
    let save = |app: &mut App| {
        app.set_input(&format!("solar3d save {}", svg.display()));
        let line = app.input().to_string();
        app.submit_line(&line, &store, &localizer);
    };
    // before any scene is drawn
    assert!(app.solar().is_none());
    save(&mut app);
    assert_eq!(app.result(), "Nothing is plotted");
    assert!(!svg.exists(), "nothing is written");
    // and once a scene was drawn and cleared again
    app.set_input("solar3d jd(2020, 7, 1)");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.solar().is_some());
    app.set_input("solar3d clear");
    let line = app.input().to_string();
    app.submit_line(&line, &store, &localizer);
    assert!(app.solar().is_none());
    save(&mut app);
    assert_eq!(app.result(), "Nothing is plotted");
    assert!(!svg.exists(), "nothing is written");
}
