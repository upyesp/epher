//! The shells dispatch plot prefixes and store commands before the
//! evaluator; the language server masks exactly these (ADR-0069
//! command lines).

use epher_shell::{
    dispatched_piece_ranges, is_dispatched_piece, is_plot_piece, plot_kind, run_script, PlotKind,
    ScriptRun,
};

fn run(text: &str) -> ScriptRun {
    let localizer = epher_i18n::Localizer::resolve(None, &[]);
    run_script(text, &localizer)
}

#[test]
fn dispatch_table() {
    assert!(is_dispatched_piece("graph sin(x) from 0 to 6"));
    assert!(is_dispatched_piece("graph3d sin(x)*cos(y)"));
    assert!(is_dispatched_piece("solar3d"));
    assert!(is_dispatched_piece("solar3d 2 days"));
    assert!(is_dispatched_piece("save radius"));
    assert!(is_dispatched_piece("save script myscript"));
    assert!(is_dispatched_piece("language en"));
    // `graph = 42` is dispatched too: the run reads it as a broken
    // graph source, so the analysis mirrors that instead of seeing an
    // assignment the language would never run.
    assert!(is_dispatched_piece("graph = 42"));
    assert!(!is_dispatched_piece("x = graph"));
    assert!(!is_dispatched_piece("speed in km/hr"));
}

#[test]
fn the_plot_predicate_covers_every_prefix_and_the_bare_form() {
    assert!(is_plot_piece("graph sin(x) from 0 to 6"));
    assert!(is_plot_piece("graph3d sin(x)*cos(y)"));
    assert!(is_plot_piece("solar3d"), "the bare form plots too");
    assert!(is_plot_piece("solar3d 2 days"));
    assert!(!is_plot_piece("graph"), "a keyword alone is no statement");
    assert!(!is_plot_piece("graph3d"));
    assert!(!is_plot_piece("x = graph"));
    assert!(!is_plot_piece("graphed = 42"));
}

#[test]
fn plot_kind_names_the_prefix_and_carries_the_source() {
    assert_eq!(plot_kind("graph sin(x)"), Some(PlotKind::Graph("sin(x)")));
    assert_eq!(
        plot_kind("graph3d sin(x)*cos(y)"),
        Some(PlotKind::Surface("sin(x)*cos(y)"))
    );
    assert_eq!(
        plot_kind("solar3d"),
        Some(PlotKind::Solar3d("now()")),
        "the bare form plots the system as of now"
    );
    assert_eq!(
        plot_kind("solar3d 2 days"),
        Some(PlotKind::Solar3d("2 days"))
    );
    assert_eq!(plot_kind("x = 1"), None);
}

#[test]
fn dispatched_pieces_are_plots_plus_store_commands() {
    for plot in [
        "graph sin(x)",
        "graph3d sin(x)",
        "solar3d",
        "solar3d 2 days",
    ] {
        assert!(is_plot_piece(plot), "{plot} is a plot");
        assert!(is_dispatched_piece(plot), "{plot} is dispatched");
    }
    for command in ["save radius", "language en", "theme dark", "reset"] {
        assert!(!is_plot_piece(command), "{command} is not a plot");
        assert!(is_dispatched_piece(command), "{command} is dispatched");
    }
}

#[test]
fn ranges_land_on_the_command_pieces() {
    let text = "x = 1\ngraph sin(x) from 0 to 6\ny = x * 2";
    let ranges = dispatched_piece_ranges(text);
    assert_eq!(ranges.len(), 1);
    assert_eq!(&text[ranges[0].clone()], "graph sin(x) from 0 to 6");
}

#[test]
fn bare_solar3d_plots_the_default_scene() {
    let localizer = epher_i18n::Localizer::resolve(None, &[]);
    let run = run_script("solar3d", &localizer);
    assert_eq!(run.lines.len(), 1);
    assert!(!run.lines[0].error, "bare solar3d must plot, not error");
    assert!(!run.svgs.is_empty(), "the default scene renders an svg");
}

#[test]
fn a_graph_statement_keeps_its_own_snapshot() {
    let run = run("x = 1\ngraph sin(x) from 0 to 6");
    assert_eq!(run.lines.len(), 2);
    assert!(run.lines[0].svgs.is_empty(), "an assignment draws nothing");
    assert_eq!(
        run.lines[1].svgs.len(),
        1,
        "the graph statement draws one document"
    );
    assert!(run.lines[1].svgs[0].contains("<svg"), "an SVG document");
    assert_eq!(
        run.lines[1].svgs, run.svgs,
        "the run's aggregate is the final snapshot"
    );
}

#[test]
fn a_graph_that_samples_to_nothing_drops_no_document() {
    // A curve whose source names nothing the session can bind samples
    // to zero points. The renderer returns the empty string for
    // nothing to draw, and the run report must not carry it: a client
    // saves whatever arrives, and an empty document arrives as a
    // 0-byte file (#402).
    let empty = run("graph nosuch * sin(x) from 0 to 6");
    assert!(
        empty.svgs.iter().all(|doc| !doc.is_empty()),
        "no empty documents in the run report, got {:?}",
        empty.svgs
    );
    let drawn = run("amp = 3\ngraph amp * sin(x) from 0 to 6");
    assert_eq!(drawn.svgs.len(), 1, "the session's variable draws");
    assert!(
        drawn.svgs[0].contains("<polyline"),
        "the sampled curve is drawn"
    );
}

#[test]
fn a_wrong_variable_graph_statement_errors_in_its_run_line() {
    // The rejection happens when the plot statement runs (ticket
    // #430), not only at `graph save`: the line reports the error and
    // the run carries no document for it. The control still draws.
    let rejected = run("graph sin(s) from -6 to 6");
    assert_eq!(rejected.lines.len(), 1);
    assert!(rejected.lines[0].error, "{:?}", rejected.lines[0].display);
    let message = rejected.lines[0].display.clone().unwrap_or_default();
    assert!(message.contains("x"), "names the plot variable: {message}");
    assert!(
        rejected.svgs.is_empty(),
        "a rejected plot drops no document"
    );

    let control = run("graph sin(x) from 0 to 6");
    assert!(!control.lines[0].error);
    assert_eq!(control.svgs.len(), 1);
}

#[test]
fn a_degenerate_data_plot_drops_no_document() {
    // A data plot whose geometry collapses carries no drawable pixel:
    // a single scatter point (x_min == x_max, no fit to widen it), or
    // a boxplot whose five numbers are all equal, render the empty
    // string. The run report must not carry it: a client saves
    // whatever arrives, and an empty document arrives as a 0-byte
    // file (#402), exactly like a curve that samples to nothing.
    let lone_point = run("graph scatter {2}, {3}");
    assert_eq!(lone_point.svgs.len(), 0, "nothing drawable, no document");
    let flat_box = run("graph boxplot {5, 5, 5}");
    assert_eq!(flat_box.svgs.len(), 0, "nothing drawable, no document");
    // A healthy data plot still draws, and stays one document.
    let drawn = run("graph scatter {1, 2}, {3, 4}");
    assert_eq!(drawn.svgs.len(), 1, "the scatter with spread draws");
    assert!(drawn.svgs[0].contains("<svg"), "an SVG document");
    let spread_box = run("graph boxplot {1, 5, 9}");
    assert_eq!(spread_box.svgs.len(), 1, "the boxplot with spread draws");
    assert!(spread_box.svgs[0].contains("<svg"), "an SVG document");
}

#[test]
fn two_graph_statements_snapshot_cumulatively() {
    let run = run("graph sin(x) from 0 to 6\ngraph cos(x) from 0 to 6");
    assert_eq!(run.lines.len(), 2);
    let first = &run.lines[0].svgs;
    let second = &run.lines[1].svgs;
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert!(first[0].contains("sin(x)"), "the first keeps its curve");
    assert!(
        !first[0].contains("cos(x)"),
        "the first snapshot predates the second curve"
    );
    assert!(
        second[0].contains("sin(x)") && second[0].contains("cos(x)"),
        "the second snapshot carries both curves"
    );
    assert_eq!(run.svgs, *second, "the aggregate is the final state");
}

#[test]
fn a_run_without_graph_statements_has_no_snapshots() {
    let run = run("x = 1\ny = x + 1\ntable sin(x) from 0 to 3");
    assert!(run.lines.iter().all(|line| line.svgs.is_empty()));
    assert!(run.svgs.is_empty());
}

#[test]
fn the_other_plot_prefixes_snapshot_too() {
    let run = run("graph3d sin(x)*cos(y)\nsolar3d");
    assert_eq!(run.lines.len(), 2);
    assert!(!run.lines[0].svgs.is_empty(), "graph3d draws a surface");
    assert!(!run.lines[1].svgs.is_empty(), "solar3d draws the scene");
    assert!(
        run.lines[1].svgs.len() > run.lines[0].svgs.len(),
        "the second snapshot holds the surface and the solar scene"
    );
}

#[test]
fn a_variable_named_graph_stays_yours() {
    // Not a dispatched piece, so the evaluator sees the assignment.
    assert!(!is_dispatched_piece("graphed = 42"));
}

// ===== the run's pane documents (ADR-0102) =====

#[test]
fn the_plain_run_keeps_transparent_documents() {
    // run_script serves the hosted facade and the exports' byte
    // contract: no canvas rect, the default dark palette.
    let run = run("graph sin(x) from 0 to 6");
    assert_eq!(run.svgs.len(), 1);
    assert!(
        !run.svgs[0].contains("<rect x=\"0\" y=\"0\""),
        "no painted canvas: {}",
        run.svgs[0]
    );
    assert!(run.svgs[0].contains("stroke: #2dd4bf"), "the dark palette");
}

#[test]
fn themed_runs_paint_their_canvas_in_the_requested_palette() {
    let localizer = epher_i18n::Localizer::resolve(None, &[]);
    let light = epher_shell::run_script_themed(
        "graph sin(x) from 0 to 6",
        &localizer,
        epher_core::graph_svg::SvgPalette::Light,
        true,
    );
    assert_eq!(light.svgs.len(), 1);
    assert!(
        light.svgs[0].contains("<rect x=\"0\" y=\"0\""),
        "the canvas"
    );
    assert!(
        light.svgs[0].contains("fill=\"#f7f8f8\""),
        "the light paint"
    );
    assert!(
        light.svgs[0].contains("stroke: #0e8074"),
        "curve-0 wears the light accent: {}",
        light.svgs[0]
    );

    // The 3D document paints too, letterboxed frame included.
    let dark3d = epher_shell::run_script_themed(
        "graph3d sin(x)*cos(y)",
        &localizer,
        epher_core::graph_svg::SvgPalette::Dark,
        true,
    );
    assert_eq!(dark3d.svgs.len(), 1);
    assert!(
        dark3d.svgs[0].contains("<rect x=\"0\" y=\"0\" width=\"640\" height=\"400\""),
        "the 3D canvas: {}",
        dark3d.svgs[0]
    );
}

#[test]
fn themed_runs_without_a_canvas_stay_transparent() {
    let localizer = epher_i18n::Localizer::resolve(None, &[]);
    let run = epher_shell::run_script_themed(
        "graph sin(x) from 0 to 6",
        &localizer,
        epher_core::graph_svg::SvgPalette::Light,
        false,
    );
    assert_eq!(run.svgs.len(), 1);
    assert!(!run.svgs[0].contains("<rect x=\"0\" y=\"0\""));
    assert!(run.svgs[0].contains("stroke: #0e8074"), "the palette holds");
}
