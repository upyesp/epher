//! The analysis contract (ADR-0100, ticket #357): one note's markdown
//! in, one JSON payload out, every rendered coordinate relative to the
//! fence it came from and one identity line absolute.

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
        ["content", "diagnostics", "graphs", "startLine", "values"]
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
    // The fence's first content line is markdown line 5; the payload
    // counts from 0 at that line, and only startLine is absolute.
    let payload = analyze("# Title\n\nintro\n\n```epher\nx = 6 * 7\n```\n");
    assert_eq!(payload["fences"][0]["startLine"], 5);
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
fn a_wrong_variable_graph_carries_a_diagnostic_instead_of_a_graph() {
    // `graph sin(s)` never references x: the fence carries the
    // diagnostic so Obsidian renders it (ticket #430), and the empty
    // plot contributes no graphs entry.
    let payload = analyze("```epher\ngraph sin(s) from -6 to 6\n```\n");
    let fence = &payload["fences"][0];
    assert_eq!(fence["graphs"], serde_json::json!([]));
    let diagnostics = fence["diagnostics"].as_array().expect("diagnostics");
    assert_eq!(diagnostics.len(), 1, "{:?}", diagnostics);
    let message = diagnostics[0]["message"].as_str().expect("message");
    assert!(message.contains("x"), "names the plot variable: {message}");
    assert_eq!(diagnostics[0]["line"], 0);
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
fn a_failed_graph_statement_carries_its_error_as_a_diagnostic() {
    // `graph3d sn(x)` names an unknown function, so the run fails it.
    // The statement is shell-dispatched and therefore masked from the
    // analysis, so the run's own error is the only report of it; its
    // snapshot is left out of the graphs.
    let payload = analyze("```epher\ngraph sin(x) from 0 to 3\ngraph3d sn(x)\n```\n");
    let fence = &payload["fences"][0];
    let diagnostics = fence["diagnostics"].as_array().expect("diagnostics");
    assert_eq!(diagnostics.len(), 1);
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["line"], 1);
    assert_eq!(diagnostic["character"], 0);
    assert_eq!(diagnostic["endLine"], 1);
    assert_eq!(
        diagnostic["endCharacter"], 13,
        "the end of the statement's last source line"
    );
    assert_eq!(diagnostic["severity"], 1, "an error");
    assert_eq!(diagnostic["message"], "unknown name: sn");
    let graphs = fence["graphs"].as_array().expect("graphs");
    assert_eq!(graphs.len(), 1, "only the successful statement");
    assert_eq!(graphs[0]["line"], 0);
}

#[test]
fn a_failure_after_the_analysis_stopped_is_still_reported() {
    // The analysis is fail-fast, so it never saw `foo()`; the run did,
    // and its error joins the payload in statement order.
    let payload = analyze("```epher\ngraph sin(x) from 0 to 3\n1 / 0\nfoo()\n```\n");
    let diagnostics = payload["fences"][0]["diagnostics"]
        .as_array()
        .expect("diagnostics");
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0]["line"], 1);
    assert_eq!(diagnostics[0]["message"], "division by zero");
    assert_eq!(diagnostics[1]["line"], 2);
    assert_eq!(diagnostics[1]["endCharacter"], 5);
    assert_eq!(diagnostics[1]["message"], "unknown name: foo");
}

#[test]
fn a_failed_graph_in_an_indented_fence_spans_the_whole_line() {
    // The run hands back a trimmed statement; the range still covers
    // the fence's line, indentation included.
    let payload = analyze("intro\n\n   ```epher\n   graph3d sn(x)\n   ```\n");
    let diagnostic = &payload["fences"][0]["diagnostics"][0];
    assert_eq!(diagnostic["line"], 0);
    assert_eq!(diagnostic["character"], 0);
    assert_eq!(diagnostic["endLine"], 0);
    assert_eq!(diagnostic["endCharacter"], 16);
    assert_eq!(diagnostic["message"], "unknown name: sn");
}

#[test]
fn a_failed_graph_after_an_analysis_error_still_reports_in_order() {
    // The analysis is fail-fast, so `1 / 0` stops it; the run carries
    // on, and the later plot's failure still reaches the payload. The
    // diagnostics are listed in statement order whatever order the two
    // sources produced them in.
    let payload = analyze("```epher\n1 / 0\ngraph sin(x) from 0 to 3\ngraph3d sn(x)\n```\n");
    let diagnostics = payload["fences"][0]["diagnostics"]
        .as_array()
        .expect("diagnostics");
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0]["line"], 0);
    assert_eq!(diagnostics[0]["message"], "division by zero");
    assert_eq!(diagnostics[1]["line"], 2);
    assert_eq!(diagnostics[1]["message"], "unknown name: sn");
}

#[test]
fn an_analysis_error_is_not_reported_twice_by_the_run() {
    // The run fails `1 / 0` too, but the analysis already squiggled
    // the statement; a second diagnostic would repeat it.
    let payload = analyze("```epher\ngraph sin(x) from 0 to 3\n1 / 0\n```\n");
    let diagnostics = payload["fences"][0]["diagnostics"]
        .as_array()
        .expect("diagnostics");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["message"], "division by zero");
}

#[test]
fn a_diagnostic_clamped_to_its_fence_stops_at_the_line_end() {
    // A block comment carries the statement across two fences, so its
    // range starts in the first fence and the end is clamped there.
    // The first fence's line is "1 / /* caf\u{e9}" (11 UTF-16 units);
    // the second fence's longer line must not set the column.
    let payload = analyze("```epher\n1 / /* caf\u{e9}\n```\n\n```epher\n*/ 0 + 123456789\n```\n");
    let diagnostic = &payload["fences"][0]["diagnostics"][0];
    assert_eq!(diagnostic["line"], 0);
    assert_eq!(diagnostic["character"], 0);
    assert_eq!(diagnostic["endLine"], 0);
    assert_eq!(diagnostic["endCharacter"], 11);
    assert_eq!(diagnostic["message"], "division by zero");
}

#[test]
fn every_fence_keeps_its_own_coordinates_across_many_fences() {
    // The payload asks "which fence holds this line?" once per value,
    // diagnostic and graph. The lookup is indexed, so a long note
    // stays linear, and every value still lands in its own fence. This
    // is the largest note the statement cap allows.
    let mut markdown = String::new();
    for i in 0..200 {
        markdown.push_str(&format!("```epher\nx = {i}\n```\n\nprose\n\n"));
    }
    let payload = analyze(&markdown);
    assert!(
        payload.get("capped").is_none(),
        "200 statements are allowed"
    );
    let fences = payload["fences"].as_array().expect("fences");
    assert_eq!(fences.len(), 200);
    for (i, fence) in fences.iter().enumerate() {
        assert_eq!(fence["values"][0]["label"], format!("= {i}"), "fence {i}");
        assert_eq!(fence["values"][0]["line"], 0);
        assert_eq!(fence["diagnostics"], serde_json::json!([]));
        assert_eq!(fence["graphs"], serde_json::json!([]));
    }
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
fn a_successful_dispatched_statement_draws_no_diagnostic() {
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
fn two_identical_fences_carry_distinct_identity_lines_and_their_own_values() {
    let payload = analyze("```epher\nx = 1\n```\n\nbetween\n\n```epher\nx = 1\n```\n");
    let fences = payload["fences"].as_array().expect("fences");
    assert_eq!(fences.len(), 2);
    assert_eq!(fences[0]["content"], fences[1]["content"]);
    assert_eq!(
        fences[0]["startLine"], 1,
        "the identity line tells the two apart"
    );
    assert_eq!(fences[1]["startLine"], 7);
    assert_eq!(fences[0]["values"], fences[1]["values"]);
    assert_eq!(fences[0]["values"][0]["line"], 0);
}

#[test]
fn only_the_identity_line_is_absolute() {
    // The fence's first content line is markdown line 9. `startLine`
    // is that absolute line; every rendered coordinate still counts
    // from the fence, so a leaked absolute position would show up as
    // a number this test rejects.
    let payload =
        analyze("# Title\n\nline\n\nline\n\nline\n\n```epher\nx = 6 * 7\ny = 1 / 0\n```\n");
    let fence = &payload["fences"][0];
    assert_eq!(fence["startLine"], 9);
    assert_eq!(fence["values"][0]["line"], 0);
    assert_eq!(fence["values"][0]["character"], 9);
    assert_eq!(fence["diagnostics"][0]["line"], 1);
    assert_eq!(fence["diagnostics"][0]["endLine"], 1);
    assert_eq!(fence["diagnostics"][0]["endCharacter"], 9);
}

/// A note holding one epher fence around `script`.
fn note(script: &str) -> String {
    format!("```epher\n{script}\n```\n")
}

/// One statement of exactly `bytes`: `x = 1` followed by a block
/// comment, so the byte cap is the only cap in play.
fn padded_script(bytes: usize) -> String {
    let padding = bytes - "x = 1 /**/".len();
    format!("x = 1 /*{}*/", "a".repeat(padding))
}

#[test]
fn the_statement_cap_allows_200_and_refuses_201() {
    let allowed: String = (0..200)
        .map(|i| format!("x = {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let payload = analyze(&note(&allowed));
    assert!(
        payload.get("capped").is_none(),
        "200 statements are under the cap"
    );
    assert_eq!(
        payload["fences"][0]["values"]
            .as_array()
            .expect("values")
            .len(),
        200
    );

    let over: String = (0..201)
        .map(|i| format!("x = {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let payload = analyze(&note(&over));
    assert_eq!(keys(&payload), ["capped", "fences"]);
    assert_eq!(
        keys(&payload["capped"]),
        ["bytes", "bytesLimit", "statements", "statementsLimit"]
    );
    assert_eq!(
        payload["capped"],
        serde_json::json!({
            "statements": 201,
            "bytes": over.len(),
            "statementsLimit": 200,
            "bytesLimit": 131_072
        })
    );
    let fence = &payload["fences"][0];
    assert_eq!(fence["content"], over);
    assert_eq!(fence["startLine"], 1);
    assert_eq!(fence["values"], serde_json::json!([]));
    assert_eq!(fence["diagnostics"], serde_json::json!([]));
    assert_eq!(fence["graphs"], serde_json::json!([]));
}

#[test]
fn the_byte_cap_allows_131072_and_refuses_131073() {
    let allowed = padded_script(131_072);
    assert_eq!(allowed.len(), 131_072);
    let payload = analyze(&note(&allowed));
    assert!(payload.get("capped").is_none(), "128 KiB is under the cap");
    assert_eq!(payload["fences"][0]["values"][0]["label"], "= 1");

    let over = padded_script(131_073);
    assert_eq!(over.len(), 131_073);
    let payload = analyze(&note(&over));
    assert_eq!(payload["capped"]["statements"], 1);
    assert_eq!(payload["capped"]["bytes"], 131_073);
    assert_eq!(payload["capped"]["bytesLimit"], 131_072);
    assert_eq!(payload["fences"][0]["content"], over);
    assert_eq!(payload["fences"][0]["startLine"], 1);
    assert_eq!(payload["fences"][0]["values"], serde_json::json!([]));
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
        "graph-unknown-name.md",
        "capped-statements.md",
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
