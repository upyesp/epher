//! The analysis contract (ADR-0100, ticket #357): one note's markdown
//! in, one JSON payload out, every coordinate relative to the fence it
//! came from.

use serde_json::Value;
use std::path::{Path, PathBuf};

fn analyze(markdown: &str) -> Value {
    serde_json::from_str(&epher_hosted::analyze(markdown)).expect("the payload is JSON")
}

#[test]
fn the_engine_version_is_the_crate_version() {
    assert_eq!(epher_hosted::engine_version(), env!("CARGO_PKG_VERSION"));
    assert!(
        !epher_hosted::engine_version().is_empty(),
        "the smoke test has a version to compare against"
    );
}

#[test]
fn the_payload_carries_no_engine_version() {
    // The plugin pins the engine build when it vendors the wasm; a
    // version inside the payload would only move the fixtures on every
    // train bump.
    let payload = analyze("```epher\nx = 1\n```\n");
    assert!(!payload
        .as_object()
        .expect("an object")
        .contains_key("version"));
}

#[test]
fn a_note_without_epher_fences_carries_no_fences() {
    let payload = analyze("# Notes\n\n```rust\nfn main() {}\n```\n\nprose");
    assert_eq!(payload["fences"], serde_json::json!([]));
}

/// The keys of a JSON object, in the order serde_json stores them
/// (sorted), so the assertion pins the contract's shape and not its
/// spelling order.
fn keys(value: &Value) -> Vec<String> {
    value
        .as_object()
        .expect("an object")
        .keys()
        .cloned()
        .collect()
}

#[test]
fn the_payload_keeps_the_contract_shape() {
    let payload = analyze(
        "```epher\nx = 6 * 7\n```\n\n```epher\n1 / 0\n```\n\n```epher\ngraph sin(x) from 0 to 1\n```\n",
    );
    assert_eq!(keys(&payload), ["fences"]);
    let fences = payload["fences"].as_array().expect("fences");
    assert_eq!(
        keys(&fences[0]),
        ["content", "diagnostics", "graphs", "values"]
    );
    assert_eq!(
        keys(&fences[0]["values"][0]),
        ["character", "label", "line"]
    );
    assert_eq!(
        keys(&fences[1]["diagnostics"][0]),
        [
            "character",
            "endCharacter",
            "endLine",
            "line",
            "message",
            "severity"
        ]
    );
    assert!(fences[1]["diagnostics"][0]["severity"].is_number());
    assert_eq!(keys(&fences[2]["graphs"][0]), ["line", "svgs"]);
}

#[test]
fn fences_appear_in_document_order_with_their_verbatim_content() {
    let payload = analyze("intro\n\n```epher\nx = 1\n```\n\nbetween\n\n```epher\ny = 2\n```\n");
    let fences = payload["fences"].as_array().expect("an array of fences");
    assert_eq!(fences.len(), 2);
    assert_eq!(fences[0]["content"], "x = 1");
    assert_eq!(fences[1]["content"], "y = 2");
    assert_eq!(fences[0]["diagnostics"], serde_json::json!([]));
    assert_eq!(fences[0]["graphs"], serde_json::json!([]));
    assert_eq!(fences[0]["values"][0]["label"], "= 1");
    assert_eq!(fences[1]["values"][0]["label"], "= 2");
}

#[test]
fn an_empty_fence_is_not_a_fence() {
    let payload = analyze("```epher\n```\n\ntext\n\n```epher\n\n```\n");
    assert_eq!(payload["fences"], serde_json::json!([]));
}

#[test]
fn a_value_sits_at_the_end_of_its_statement_relative_to_the_fence() {
    // The fence's first content line is markdown line 4; the payload
    // counts from 0 at that line.
    let payload = analyze("# Title\n\nintro\n\n```epher\nx = 6 * 7\n```\n");
    assert_eq!(
        payload["fences"][0]["values"],
        serde_json::json!([{ "line": 0, "character": 9, "label": "= 42" }])
    );
}

#[test]
fn a_multiline_statement_anchors_its_value_on_its_last_line() {
    let payload = analyze("```epher\ndef twice(x) do\n  x * 2\nend\ntwice(4)\n```\n");
    let values = payload["fences"][0]["values"].as_array().expect("values");
    assert_eq!(values.len(), 1);
    assert_eq!(values[0]["line"], 3);
    assert_eq!(values[0]["label"], "= 8");
}

#[test]
fn a_diagnostic_carries_a_relative_range_severity_and_message() {
    // The failing statement sits on the fence's second content line.
    let payload = analyze("# Title\n\n```epher\nx = 1\n1 / 0\n```\n");
    let diagnostics = payload["fences"][0]["diagnostics"]
        .as_array()
        .expect("diagnostics");
    assert_eq!(diagnostics.len(), 1);
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["line"], 1);
    assert_eq!(diagnostic["character"], 0);
    assert_eq!(diagnostic["endLine"], 1);
    assert_eq!(diagnostic["endCharacter"], 5);
    assert_eq!(diagnostic["severity"], 1, "an error");
    assert!(diagnostic["message"]
        .as_str()
        .is_some_and(|m| !m.is_empty()));
}

#[test]
fn a_failure_mid_note_keeps_the_values_before_it() {
    let payload = analyze("intro\n\n```epher\nx = 6 * 7\n```\n\n```epher\n1 / 0\n```\n");
    let fences = payload["fences"].as_array().expect("fences");
    assert_eq!(fences[0]["values"][0]["label"], "= 42");
    assert_eq!(fences[0]["diagnostics"], serde_json::json!([]));
    assert_eq!(fences[1]["values"], serde_json::json!([]));
    assert_eq!(fences[1]["diagnostics"].as_array().unwrap().len(), 1);
}

/// How many curves an SVG document draws: one polyline per curve.
fn curves(svg: &str) -> usize {
    svg.matches("<polyline class=\"curve curve-").count()
}

#[test]
fn a_graph_statement_carries_its_snapshot_at_its_start_line() {
    let payload = analyze("# Plot\n\nintro\n\n```epher\ngraph sin(x) from 0 to 3\n```\n");
    let graphs = payload["fences"][0]["graphs"].as_array().expect("graphs");
    assert_eq!(graphs.len(), 1);
    assert_eq!(graphs[0]["line"], 0);
    let svgs = graphs[0]["svgs"].as_array().expect("svgs");
    assert_eq!(svgs.len(), 1);
    assert_eq!(curves(svgs[0].as_str().unwrap()), 1);
}

#[test]
fn two_graph_statements_each_carry_the_plot_state_at_that_point() {
    let payload = analyze("```epher\ngraph sin(x) from 0 to 3\ngraph cos(x) from 0 to 3\n```\n");
    let graphs = payload["fences"][0]["graphs"].as_array().expect("graphs");
    assert_eq!(graphs.len(), 2);
    assert_eq!(graphs[0]["line"], 0);
    assert_eq!(graphs[1]["line"], 1);
    let first = graphs[0]["svgs"].as_array().expect("svgs");
    let second = graphs[1]["svgs"].as_array().expect("svgs");
    assert_eq!(curves(first[0].as_str().unwrap()), 1);
    assert_eq!(curves(second[0].as_str().unwrap()), 2, "cumulative");
}

#[test]
fn a_failed_graph_statement_is_left_out_even_with_a_snapshot() {
    // `graph save` names no path, so the statement fails; its snapshot
    // still holds the first curve, and the payload leaves it out. The
    // statement is shell-dispatched, so it draws no diagnostic either.
    let payload = analyze("```epher\ngraph sin(x) from 0 to 3\ngraph save\n```\n");
    let fence = &payload["fences"][0];
    assert_eq!(fence["diagnostics"], serde_json::json!([]));
    let graphs = fence["graphs"].as_array().expect("graphs");
    assert_eq!(graphs.len(), 1, "only the successful statement");
    assert_eq!(graphs[0]["line"], 0);
}

#[test]
fn a_definition_in_one_fence_serves_a_later_fence() {
    let payload = analyze(
        "```epher\nconst answer = 42\n```\n\nprose between the fences\n\n```epher\nanswer + 1\n```\n",
    );
    let fences = payload["fences"].as_array().expect("fences");
    assert_eq!(fences[0]["values"], serde_json::json!([]));
    assert_eq!(fences[0]["diagnostics"], serde_json::json!([]));
    assert_eq!(fences[1]["diagnostics"], serde_json::json!([]));
    assert_eq!(fences[1]["values"][0]["label"], "= 43");
    assert_eq!(fences[1]["values"][0]["line"], 0);
}

#[test]
fn shell_dispatched_statements_draw_no_diagnostic() {
    let payload = analyze("```epher\ngraph sin(x) from 0 to 3\nsave answer\n```\n");
    assert_eq!(
        payload["fences"][0]["diagnostics"],
        serde_json::json!([]),
        "the analysis masks what the shell dispatches"
    );
}

#[test]
fn a_graph3d_statement_carries_its_snapshot() {
    let payload = analyze("```epher\ngraph3d sin(x)*cos(y)\n```\n");
    let graphs = payload["fences"][0]["graphs"].as_array().expect("graphs");
    assert_eq!(graphs.len(), 1);
    assert_eq!(graphs[0]["line"], 0);
    assert!(!graphs[0]["svgs"].as_array().expect("svgs").is_empty());
}

#[test]
fn crlf_fences_project_with_relative_coordinates() {
    let payload = analyze("# Note\r\n\r\n```epher\r\nx = 6 * 7\r\n```\r\n");
    let fence = &payload["fences"][0];
    assert_eq!(fence["content"], "x = 6 * 7\r");
    assert_eq!(fence["values"][0]["line"], 0);
    assert_eq!(fence["values"][0]["character"], 9);
    assert_eq!(fence["values"][0]["label"], "= 42");
}

#[test]
fn a_fence_indented_up_to_three_spaces_projects() {
    let payload = analyze("intro\n\n   ```epher\n   x = 1\n   ```\n");
    let fence = &payload["fences"][0];
    assert_eq!(fence["content"], "   x = 1");
    assert_eq!(fence["values"][0]["character"], 8);
    assert_eq!(fence["values"][0]["label"], "= 1");
}

#[test]
fn a_tilde_fence_projects() {
    let payload = analyze("~~~epher\nx = 2 + 2\n~~~\n");
    assert_eq!(payload["fences"][0]["content"], "x = 2 + 2");
    assert_eq!(payload["fences"][0]["values"][0]["label"], "= 4");
}

#[test]
fn a_leading_blank_content_line_still_counts_from_zero() {
    // The content keeps the blank first line, so the statement sits on
    // content line 1, not 0.
    let payload = analyze("```epher\n\nx = 1\n```\n");
    let fence = &payload["fences"][0];
    assert_eq!(fence["content"], "\nx = 1");
    assert_eq!(fence["values"][0]["line"], 1);
}

#[test]
fn two_identical_fences_each_carry_their_own_values() {
    let payload = analyze("```epher\nx = 1\n```\n\nbetween\n\n```epher\nx = 1\n```\n");
    let fences = payload["fences"].as_array().expect("fences");
    assert_eq!(fences.len(), 2);
    assert_eq!(fences[0]["content"], fences[1]["content"]);
    assert_eq!(fences[0]["values"], fences[1]["values"]);
    assert_eq!(fences[0]["values"][0]["line"], 0);
}

#[test]
fn no_absolute_document_position_appears_in_the_payload() {
    // The fence starts on markdown line 8, so a leaked absolute
    // position would show up as a number this test rejects.
    let payload =
        analyze("# Title\n\nline\n\nline\n\nline\n\n```epher\nx = 6 * 7\ny = 1 / 0\n```\n");
    let fence = &payload["fences"][0];
    assert_eq!(fence["values"][0]["line"], 0);
    assert_eq!(fence["values"][0]["character"], 9);
    assert_eq!(fence["diagnostics"][0]["line"], 1);
    assert_eq!(fence["diagnostics"][0]["endLine"], 1);
    assert_eq!(fence["diagnostics"][0]["endCharacter"], 9);
}

/// The fixture notes, in name order.
fn fixtures() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut notes: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("the fixtures directory reads")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .collect();
    notes.sort();
    notes
}

#[test]
fn every_required_fixture_note_is_committed() {
    let names: Vec<String> = fixtures()
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    for required in [
        "values.md",
        "shared-definition.md",
        "error-mid-note.md",
        "one-graph.md",
        "two-graphs.md",
        "crlf.md",
        "indented-fence.md",
        "tilde-fence.md",
        "empty-fence.md",
        "no-fences.md",
        "identical-fences.md",
    ] {
        assert!(names.contains(&required.to_string()), "missing {required}");
    }
}

#[test]
fn the_committed_fixture_payloads_are_current_and_deterministic() {
    // The writer produces these files for the plugin tests; this test
    // is the drift guard, so the JSON and the analysis cannot move
    // apart silently (the output must be stable enough to hash).
    for note in fixtures() {
        let markdown = std::fs::read_to_string(&note).expect("the fixture note reads");
        let payload = epher_hosted::analyze(&markdown);
        assert_eq!(
            payload,
            epher_hosted::analyze(&markdown),
            "analysis repeats itself"
        );
        let json = note.with_extension("json");
        let committed = std::fs::read_to_string(&json).unwrap_or_else(|_| {
            panic!(
                "{} is missing; run: cargo run -p epher-hosted --example write_fixtures",
                json.display()
            )
        });
        assert_eq!(
            committed,
            format!("{payload}\n"),
            "{} is stale; run: cargo run -p epher-hosted --example write_fixtures",
            json.display()
        );
    }
}
