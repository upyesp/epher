//! epher-shell policy tests: classification, preparation (validation and
//! source resolution), and the native persist path.

use epher_core::Session;
use epher_i18n::Localizer;
use epher_shell::{classify, plain, prepare, run_command, Command, Prepared};
use epher_store::{DocStore, MemoryStore};

fn en() -> Localizer {
    Localizer::resolve(Some("en"), &[])
}

#[test]
fn classifies_the_three_commands() {
    assert_eq!(
        classify("save fib"),
        Some(Command::Save { name: "fib".into() })
    );
    assert_eq!(
        classify("  save script   count  "),
        Some(Command::SaveScript {
            name: "count".into()
        })
    );
    // "save script" must win over the shorter "save " prefix
    assert_eq!(
        classify("save script foo"),
        Some(Command::SaveScript { name: "foo".into() })
    );
    assert_eq!(
        classify("language fr"),
        Some(Command::Language { code: "fr".into() })
    );
}

#[test]
fn non_command_lines_are_none() {
    assert_eq!(classify("1 + 1"), None);
    assert_eq!(classify("saving"), None);
    assert_eq!(classify("save"), None);
    assert_eq!(classify("language"), None);
    assert_eq!(classify("def f(x) = x"), None);
    assert_eq!(classify(""), None);
}

#[test]
fn prepare_resolves_function_source_from_the_session() {
    let mut s = Session::new();
    s.submit("def f(x) = x ^ 2");
    let p = prepare(&Command::Save { name: "f".into() }, &s, &en()).unwrap();
    assert_eq!(
        p,
        epher_shell::Prepared::SaveFunction {
            name: "f".into(),
            source: "def f(x) = x ^ 2".into()
        }
    );
}

#[test]
fn prepare_resolves_constant_source_from_the_session() {
    let mut s = Session::new();
    s.submit("const tax = 0.2");
    let p = prepare(&Command::Save { name: "tax".into() }, &s, &en()).unwrap();
    assert_eq!(
        p,
        epher_shell::Prepared::SaveConstant {
            name: "tax".into(),
            source: "const tax = 0.2".into()
        }
    );
}

#[test]
fn run_command_persists_a_constant() {
    let mut s = Session::new();
    s.submit("const g = 9.81");
    let store = DocStore::new(MemoryStore::default());
    let out =
        plain(run_command(&Command::Save { name: "g".into() }, &mut s, &store, &en()).message);
    assert_eq!(out, "saved g");
    let docs = store.list_constants().unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].name, "g");
    assert_eq!(docs[0].source, "const g = 9.81");
}

#[test]
fn replay_lines_put_constants_between_functions_and_scripts() {
    use epher_store::persist::{replay_lines, save_constant, save_function, save_script};
    let store = DocStore::new(MemoryStore::default());
    save_function(&store, "f", "def f(x) = x + k").unwrap();
    save_script(&store, "use", "f(1)").unwrap();
    save_constant(&store, "k", "const k = 41").unwrap();
    let lines = replay_lines(&store).unwrap();
    assert_eq!(lines, vec!["def f(x) = x + k", "const k = 41", "f(1)"]);
}

#[test]
fn prepare_reports_missing_definition() {
    let s = Session::new();
    let err = plain(prepare(&Command::Save { name: "g".into() }, &s, &en()).unwrap_err());
    assert_eq!(err, "no definition for g in this session");
}

#[test]
fn prepare_uses_the_last_submitted_line_for_scripts() {
    let mut s = Session::new();
    s.submit("x = 0; while x < 5 do x = x + 1; x");
    let p = prepare(
        &Command::SaveScript {
            name: "count".into(),
        },
        &s,
        &en(),
    )
    .unwrap();
    assert!(matches!(p, epher_shell::Prepared::SaveScript { .. }));
}

#[test]
fn prepare_rejects_scripts_when_nothing_qualifies() {
    let s = Session::new();
    let err = plain(prepare(&Command::SaveScript { name: "x".into() }, &s, &en()).unwrap_err());
    assert_eq!(err, "nothing to save (no preceding script line)");

    let mut s = Session::new();
    s.submit("save fib"); // a previous command line is not a script
    let err = plain(prepare(&Command::SaveScript { name: "x".into() }, &s, &en()).unwrap_err());
    assert_eq!(err, "nothing to save (no preceding script line)");
}

#[test]
fn prepare_validates_language_codes() {
    let s = Session::new();
    let p = prepare(&Command::Language { code: "fr".into() }, &s, &en()).unwrap();
    assert_eq!(p, epher_shell::Prepared::Language { code: "fr".into() });

    let err = plain(prepare(&Command::Language { code: "xx".into() }, &s, &en()).unwrap_err());
    assert!(err.starts_with("unsupported language xx"));
}

#[test]
fn run_command_persists_a_function() {
    let mut s = Session::new();
    s.submit("def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)");
    let store = DocStore::new(MemoryStore::default());
    let out =
        plain(run_command(&Command::Save { name: "fib".into() }, &mut s, &store, &en()).message);
    assert_eq!(out, "saved fib");
    let docs = store.list_functions().unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].name, "fib");
    assert!(docs[0].source.starts_with("def fib(n)"));
}

#[test]
fn run_command_persists_language_and_answers() {
    let mut s = Session::new();
    let store = DocStore::new(MemoryStore::default());
    let handled = run_command(
        &Command::Language { code: "es".into() },
        &mut s,
        &store,
        &en(),
    );
    let out = plain(handled.message);
    assert_eq!(handled.language, Some("es".into()));
    assert_eq!(out, "language set to es");
    assert_eq!(
        epher_store::persist::load_language(&store).unwrap(),
        Some("es".into())
    );
}

// ADR-0096: `clear history` is a shell command, spelled exactly (the
// TUI's bare `clear` is the graph, not the history), and it empties the
// transcript while the definitions stay: `reset`'s mirror image.
#[test]
fn clear_history_classifies_exactly_and_empties_only_the_history() {
    assert_eq!(classify("clear history"), Some(Command::ClearHistory));
    assert_eq!(classify("  clear history  "), Some(Command::ClearHistory));
    // Not the command: the graph `clear`, or a history with anything else.
    assert_eq!(classify("clear"), None);
    assert_eq!(classify("clear history now"), None);
    assert_eq!(classify("clearhistory"), None);

    let mut s = Session::new();
    s.submit("6+3");
    s.submit("def f(x) = x * 2");
    s.record("graph x ^ 2");
    assert_eq!(s.history().len(), 3);
    let store = DocStore::new(MemoryStore::default());
    let handled = run_command(&Command::ClearHistory, &mut s, &store, &en());
    assert!(!handled.error);
    assert_eq!(plain(handled.message), "history cleared (definitions kept)");
    assert!(s.history().is_empty(), "the transcript is gone");
    assert_eq!(s.submit("f(4)"), "= 8", "the definition survived");
    // Contrast: reset forgets the definition and keeps the history.
    let handled = run_command(&Command::Reset, &mut s, &store, &en());
    assert!(!handled.error);
    assert_eq!(s.history(), ["f(4)  = 8"], "reset keeps history");
    assert!(s.submit("f(4)").starts_with("error:"), "reset forgot f");
}

#[test]
fn run_command_surfaces_prepare_errors_without_persisting() {
    let mut s = Session::new();
    let store = DocStore::new(MemoryStore::default());
    let out = plain(
        run_command(
            &Command::Save {
                name: "nope".into(),
            },
            &mut s,
            &store,
            &en(),
        )
        .message,
    );
    assert_eq!(out, "no definition for nope in this session");
    assert!(store.list_functions().unwrap().is_empty());
}

#[test]
fn classify_recognizes_table() {
    assert_eq!(
        classify("table x ^ 2 from -2 to 2 points 5"),
        Some(Command::Table {
            source: "x ^ 2 from -2 to 2 points 5".into()
        })
    );
    assert_eq!(classify("table"), None);
}

#[test]
fn prepare_formats_a_table_with_blank_rows() {
    let mut s = Session::new();
    let out = prepare(
        &Command::Table {
            source: "x ^ 2 from -1 to 1 points 3".into(),
        },
        &s,
        &en(),
    )
    .unwrap();
    let Prepared::Table { text } = out else {
        panic!("expected a table");
    };
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "header + 3 rows");
    assert!(lines[0].contains('x') && lines[0].contains('y'));
    assert!(lines[1].contains("-1") && lines[1].contains('1'));
    assert!(lines[3].contains('1'));

    // Undefined rows show the n/a marker, not a crash or a number.
    s.submit("const k = 2");
    let out = prepare(
        &Command::Table {
            source: "1 / x from -1 to 1 points 5".into(),
        },
        &s,
        &en(),
    )
    .unwrap();
    let Prepared::Table { text } = out else {
        panic!("expected a table");
    };
    assert!(text.lines().nth(3).unwrap().contains("n/a"));
}

#[test]
fn prepare_formats_a_derivative_column_with_exact_cells() {
    let mut s = Session::new();
    let out = prepare(
        &Command::Table {
            source: "x ^ 2 from -1 to 1 points 3 derivative x ^ 2".into(),
        },
        &s,
        &en(),
    )
    .unwrap();
    let Prepared::Table { text } = out else {
        panic!("expected a table");
    };
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines[0].contains("y'"),
        "the derivative column has a header: {}",
        lines[0]
    );
    // x = -1: y = 1, y' = -2
    assert!(
        lines[1].contains('1') && lines[1].contains("-2"),
        "{}",
        lines[1]
    );
    // exact-fraction cells follow the session's display preference
    let out = prepare(
        &Command::Table {
            source: "x / 3 from 0 to 1 points 4".into(),
        },
        &s,
        &en(),
    )
    .unwrap();
    let Prepared::Table { text } = out else {
        panic!("expected a table");
    };
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines.iter().any(|l| l.contains("1/9")),
        "exact cells: {text}"
    );
    assert!(
        lines.iter().any(|l| l.contains("1/3")),
        "exact cells: {text}"
    );
    // and the toggle off returns decimals
    let mut prefs = s.display();
    prefs.exact_fractions = false;
    s.set_display(prefs);
    let out = prepare(
        &Command::Table {
            source: "x / 3 from 0 to 1 points 4".into(),
        },
        &s,
        &en(),
    )
    .unwrap();
    let Prepared::Table { text } = out else {
        panic!("expected a table");
    };
    assert!(!text.contains('/'), "decimal cells: {text}");
}

#[test]
fn prepare_reports_table_errors() {
    let s = Session::new();
    assert!(prepare(
        &Command::Table {
            source: "x from 5 to 2".into()
        },
        &s,
        &en(),
    )
    .is_err());
    assert!(prepare(
        &Command::Table {
            source: "x points 0".into()
        },
        &s,
        &en(),
    )
    .is_err());
    assert!(prepare(
        &Command::Table {
            source: "x points 1.5".into()
        },
        &s,
        &en(),
    )
    .is_err());
}

// --- plot state and SVG export (ADR-0020) ---

use epher_shell::plots::Plots;
use std::io::Write;

fn temp_svg(name: &str) -> String {
    let p = std::env::temp_dir().join(format!(
        "epher-shell-test-{name}-{}.svg",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&p);
    p.to_string_lossy().into_owned()
}

#[test]
fn graph_lines_accumulate_and_clear() {
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    assert_eq!(
        plots.submit_graph("sin(x)", &env, &en()).message,
        "graph: sin(x)"
    );
    assert_eq!(
        plots.submit_graph("x ^ 2", &env, &en()).message,
        "graph: x ^ 2"
    );
    assert_eq!(plots.curves().len(), 2);
    let out = plots.submit_graph("clear", &env, &en());
    assert_eq!(out.message, "Graph cleared");
    assert!(plots.curves().is_empty());
}

#[test]
fn a_wrong_variable_plot_errors_at_submit_and_save_stays_graph_empty() {
    // `graph sin(s)` never references x: the statement errors at once
    // (ticket #430), nothing is stored, so a later `graph save` keeps
    // the generic graph-empty message for the genuinely empty pane.
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    let out = plots.submit_graph("sin(s) from -6 to 6", &env, &en());
    assert!(out.error, "{}", out.message);
    assert!(
        out.message.contains("x"),
        "names the plot variable: {}",
        out.message
    );
    assert!(plots.curves().is_empty(), "a rejected plot stores nothing");
    let path = temp_svg("wrong-var");
    let out = plots.submit_graph(&format!("save {path}"), &env, &en());
    assert!(out.error);
    assert_eq!(out.message, "Nothing is plotted");
    // the control still plots
    let out = plots.submit_graph("sin(x)", &env, &en());
    assert!(!out.error, "{}", out.message);
    assert_eq!(plots.curves().len(), 1);
}

#[test]
fn graph_save_writes_the_same_document_the_web_app_copies() {
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    plots.submit_graph("x ^ 2 - 1", &env, &en());
    let path = temp_svg("2d");
    let out = plots.submit_graph(&format!("save {path}"), &env, &en());
    assert!(!out.error, "{}", out.message);
    let doc = std::fs::read_to_string(&path).unwrap();
    assert!(doc.starts_with("<svg "), "{doc}");
    assert!(doc.contains("viewBox=\"0 0 640 400\""));
    // self-contained: the embedded style is the app's default palette
    assert!(doc.contains("<style>"));
    assert!(doc.contains("y = x ^ 2 - 1"));
    // the points of interest are labeled in the file
    assert!(doc.contains("root"), "{doc}");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn graph3d_save_writes_a_standalone_document() {
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    plots.submit_surface("x ^ 2 - y ^ 2", &env, &en());
    let path = temp_svg("3d");
    let out = plots.submit_surface(&format!("save {path}"), &env, &en());
    assert!(!out.error, "{}", out.message);
    let doc = std::fs::read_to_string(&path).unwrap();
    assert!(doc.contains("viewBox=\"0 0 640 400\""));
    assert!(doc.contains("transform=\"translate("));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn graph3d_param_saves_the_same_standalone_document() {
    // `graph3d param` (ADR-0054) routes to the space-curve sampler and
    // saves through the same 3D SVG path as surfaces.
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    plots.submit_surface("param cos(t), sin(t), t / 6", &env, &en());
    let path = temp_svg("curve3d");
    let out = plots.submit_surface(&format!("save {path}"), &env, &en());
    assert!(!out.error, "{}", out.message);
    let doc = std::fs::read_to_string(&path).unwrap();
    assert!(doc.contains("viewBox=\"0 0 640 400\""));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn graph3d_param_displaces_a_surface_and_vice_versa() {
    // The newest command owns the pane: a param after a surface saves
    // as the curve; a surface after a param saves as the surface.
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    plots.submit_surface("x ^ 2 - y ^ 2", &env, &en());
    plots.submit_surface("param cos(t), sin(t), t / 6", &env, &en());
    assert!(plots.surfaces().is_empty());
    assert_eq!(plots.curve3ds().len(), 1);
    plots.submit_surface("sin(x) * cos(y)", &env, &en());
    assert!(plots.curve3ds().is_empty());
    assert_eq!(plots.surfaces().len(), 1);
}

#[test]
fn saving_an_empty_plot_is_a_diagnostic() {
    let plots = Plots::new();
    let out = plots.save_svg(
        "/tmp/never-epher.svg",
        true,
        &epher_core::Env::default(),
        &en(),
    );
    assert!(out.error);
    assert_eq!(out.message, "Nothing is plotted");
    // save without a path names the problem too
    let mut plots = Plots::new();
    let out = plots.submit_graph("save", &epher_core::Env::default(), &en());
    assert!(out.error);
    assert_eq!(out.message, "Name a file to save to");
}

#[test]
fn a_bad_expression_is_a_diagnostic_not_a_crash() {
    let mut plots = Plots::new();
    let out = plots.submit_graph("sin(", &epher_core::Env::default(), &en());
    assert!(out.error);
    assert!(
        !out.message.is_empty(),
        "the diagnostic names the parse error"
    );
    let _ = std::io::stdout().flush();
}

// ===== solar3d (ADR-0037 + the ADR-0015 amendment) =====

#[test]
fn solar3d_builds_a_scene_and_save_writes_it() {
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    let out = plots.submit_solar3d("jd(2020, 7, 1)", &env, &en());
    assert!(!out.error, "{}", out.message);
    let path = temp_svg("solar");
    let out = plots.submit_solar3d(&format!("save {path}"), &env, &en());
    assert!(!out.error, "{}", out.message);
    let doc = std::fs::read_to_string(&path).unwrap();
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
    // ten labelled dots (the Sun and nine planets, no Moon - ADR-0104),
    // orbit polylines
    assert_eq!(doc.matches("<circle").count(), 10, "{doc}");
    assert!(doc.contains("<title>Jupiter</title>"));
    assert!(doc.contains("<title>Sun</title>"));
    assert!(!doc.contains("<title>Moon</title>"), "{doc}");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn solar3d_clear_and_errors_follow_the_graph_grammar() {
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    let out = plots.submit_solar3d("now()", &env, &en());
    assert!(!out.error);
    let out = plots.submit_solar3d("clear", &env, &en());
    assert!(!out.error);
    // saving after a clear is the empty-plot diagnostic
    let out = plots.submit_solar3d("save /tmp/never-epher-solar.svg", &env, &en());
    assert!(out.error);
    // a time expression that does not evaluate is the engine's error voice
    let out = plots.submit_solar3d("nope", &env, &en());
    assert!(out.error);
    // a jd with a bad month is a domain error
    let out = plots.submit_solar3d("jd(2020, 13, 1)", &env, &en());
    assert!(out.error);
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

/// The filtered export (issue #456): what the pane shows, and only
/// that - a hidden planet's orbit, trail, dot and name stay out of the
/// file - in the pane's frame: the shown orbits', or the full scene's
/// around the pinned Sun when every planet is hidden. The full-scene
/// export beside it keeps writing every body for its callers.
#[test]
fn solar3d_save_shown_writes_the_shown_bodies_and_falls_back_to_the_full_frame() {
    let mut plots = Plots::new();
    let env = epher_core::Env::default();
    let out = plots.submit_solar3d("jd(2020, 7, 1)", &env, &en());
    assert!(!out.error, "{}", out.message);
    let view = epher_core::graph::View3D::default();

    // Earth (3) and Mars (4) unchecked: neither is named nor drawn,
    // the Sun and every other shown planet remain.
    let shown_path = temp_svg("solar-shown");
    let out = plots.save_solar_svg_shown(&shown_path, &view, &[3, 4], &en());
    assert!(!out.error, "{}", out.message);
    let shown = std::fs::read_to_string(&shown_path).unwrap();
    assert_eq!(shown.matches("<circle").count(), 8, "{shown}");
    assert!(shown.contains("<title>Sun</title>"), "{shown}");
    assert!(shown.contains("<title>Jupiter</title>"), "{shown}");
    assert!(!shown.contains("Earth"), "{shown}");
    assert!(!shown.contains("Mars"), "{shown}");
    assert!(
        shown.contains(
            "aria-label=\"Solar system: Sun, Mercury, Venus, Jupiter, Saturn, Uranus, Neptune, Pluto\""
        ),
        "the accessible name lists the shown bodies only: {shown}"
    );

    // The full-scene export is untouched: the hidden set leaves no
    // trace in the plot state.
    let full_path = temp_svg("solar-full");
    let out = plots.save_solar_svg(&full_path, &view, &en());
    assert!(!out.error, "{}", out.message);
    let full = std::fs::read_to_string(&full_path).unwrap();
    assert_eq!(full.matches("<circle").count(), 10, "{full}");
    assert!(full.contains("<title>Earth</title>"), "{full}");

    // Every planet unchecked: the Sun alone, in the full frame - the
    // same frame as the all-shown export, where the bare Sun-only scene
    // has no frame of its own.
    let sun_path = temp_svg("solar-sun");
    let out = plots.save_solar_svg_shown(&sun_path, &view, &[1, 2, 3, 4, 5, 6, 7, 8, 9], &en());
    assert!(!out.error, "{}", out.message);
    let sun = std::fs::read_to_string(&sun_path).unwrap();
    assert_eq!(sun.matches("<circle").count(), 1, "{sun}");
    assert!(sun.contains("<title>Sun</title>"), "{sun}");
    assert!(sun.contains("aria-label=\"Solar system: Sun\""), "{sun}");
    assert_eq!(solar_frame(&sun), solar_frame(&full), "the full frame");

    for path in [shown_path, full_path, sun_path] {
        let _ = std::fs::remove_file(&path);
    }
}

/// With no solar scene the filtered save is the empty-plot diagnostic
/// and writes nothing, like the full-scene save (issue #456).
#[test]
fn solar3d_save_shown_with_no_scene_reports_the_empty_graph_and_writes_nothing() {
    let plots = Plots::new();
    let path = temp_svg("solar-shown-never");
    let out = plots.save_solar_svg_shown(&path, &epher_core::graph::View3D::default(), &[], &en());
    assert!(out.error);
    assert_eq!(out.message, "Nothing is plotted");
    assert!(!std::path::Path::new(&path).exists());
}

#[test]
fn prepare_formats_a_table_with_forced_exact_cells() {
    let s = Session::new();
    let cmd = classify("table x / 3 from 1 to 2 points 2 exact").expect("a table command");
    let out = prepare(&cmd, &s, &en()).expect("prepares");
    match &out {
        Prepared::Table { text } => {
            assert!(text.contains("1/3"), "exact cells: {text}");
        }
        other => panic!("expected a table, got {other:?}"),
    }
}

#[test]
fn split_statements_respects_strings_and_comments() {
    use epher_shell::split_statements;
    // Plain separators behave as before.
    assert_eq!(split_statements("1; 2; 3"), vec!["1", "2", "3"]);
    assert_eq!(split_statements("1\n2; 3"), vec!["1", "2", "3"]);
    assert_eq!(split_statements("1 ;; 2"), vec!["1", "2"]);
    // A semicolon inside a string literal is text (the parser errors on
    // a fragment of the literal, so splitting there was a phantom error).
    assert_eq!(split_statements("print(\"a; b\")"), vec!["print(\"a; b\")"]);
    assert_eq!(split_statements("\"x;y\" + \"z\""), vec!["\"x;y\" + \"z\""]);
    // Semicolons inside line comments are comment text, not separators.
    assert_eq!(
        split_statements("1 + 1 // note; still a note"),
        vec!["1 + 1 // note; still a note"]
    );
    assert_eq!(split_statements("// a; b"), vec!["// a; b"]);
    assert_eq!(split_statements("# c; d"), vec!["# c; d"]);
    assert_eq!(
        split_statements("1; 2 // tail; x"),
        vec!["1", "2 // tail; x"]
    );
    // A semicolon inside a same-line block comment is comment text.
    assert_eq!(
        split_statements("1 /* x; y */ + 2; 3"),
        vec!["1 /* x; y */ + 2", "3"]
    );
    // In whole-script input (the CLI one-shot) a block comment's
    // newlines are comment text, not statement ends (ADR-0040).
    assert_eq!(
        split_statements("1 + /* a\nthat spans */ 2\n3"),
        vec!["1 + /* a\nthat spans */ 2", "3"]
    );
    // An unterminated string or block comment stays one piece: the
    // parser reports the unterminated construct itself.
    assert_eq!(
        split_statements("\"open; still open"),
        vec!["\"open; still open"]
    );
    assert_eq!(
        split_statements("1 /* open; still open"),
        vec!["1 /* open; still open"]
    );
    // Comments and blanks between statements split like the tokenizer.
    assert_eq!(
        split_statements("1\n// mid; comment\n2"),
        vec!["1", "// mid; comment", "2"]
    );
    // Graph commands with semicolons of their own keep working.
    assert_eq!(
        split_statements("graph x^2; graph save /tmp/p.svg"),
        vec!["graph x^2", "graph save /tmp/p.svg"]
    );
    // A quote inside a comment does not open a string.
    assert_eq!(
        split_statements("x = 1 // he said \"hi\"; x"),
        vec!["x = 1 // he said \"hi\"; x"]
    );
    // Empty and whitespace-only input yields nothing.
    assert!(split_statements("").is_empty());
    assert!(split_statements("   \n  ").is_empty());
}
