//! The LSP wire is the seam (ADR-0066): a client drives the server
//! over an in-memory connection and asserts on the messages that come
//! back, exactly as an extension would.

use std::error::Error;
use std::str::FromStr;

use crossbeam_channel::Receiver;
use lsp_server::{Connection, Message, Notification, Request, Response};
use lsp_types::{
    DidOpenTextDocumentParams, InitializeParams, Position, PublishDiagnosticsParams,
    TextDocumentIdentifier, TextDocumentItem, TextDocumentPositionParams, Uri,
};
use serde_json::{json, Value};

struct Client {
    connection: Connection,
    next_id: i32,
    /// The initialize result, kept so tests can assert capabilities.
    capabilities: Value,
}

impl Client {
    fn send(&self, message: Message) {
        self.connection.sender.send(message).expect("send");
    }

    fn request(&mut self, method: &str, params: Value) -> i32 {
        let id = self.next_id;
        self.next_id += 1;
        self.send(Message::Request(Request::new(
            id.into(),
            method.to_string(),
            params,
        )));
        id
    }

    fn notify(&self, method: &str, params: Value) {
        self.send(Message::Notification(Notification::new(
            method.to_string(),
            params,
        )));
    }

    /// The response with the given id, skipping notifications.
    fn response(&self, id: i32) -> Response {
        loop {
            let message = self.connection.receiver.recv().expect("server answers");
            if let Message::Response(response) = message {
                if response.id == id.into() {
                    return response;
                }
            }
        }
    }

    /// The next publishDiagnostics notification.
    fn diagnostics(&self) -> PublishDiagnosticsParams {
        loop {
            let message = self.connection.receiver.recv().expect("server publishes");
            if let Message::Notification(notification) = message {
                if notification.method == "textDocument/publishDiagnostics" {
                    return serde_json::from_value(notification.params).expect("params");
                }
            }
        }
    }

    /// The next publishDiagnostics within `millis`, or None: how the
    /// tests wait out the debounce without flaking.
    fn diagnostics_within(&self, millis: u64) -> Option<PublishDiagnosticsParams> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(millis);
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let message = self.connection.receiver.recv_timeout(left).ok()?;
            if let Message::Notification(notification) = message {
                if notification.method == "textDocument/publishDiagnostics" {
                    return Some(serde_json::from_value(notification.params).expect("params"));
                }
            }
        }
    }
}

fn uri(text: &str) -> Uri {
    Uri::from_str(text).expect("uri")
}

fn start() -> Result<Client, Box<dyn Error>> {
    let (server, client_connection) = Connection::memory();
    // The server thread is never joined: it ends on shutdown, and a
    // failing test must not hang the harness on a thread parked in
    // recv().
    std::thread::spawn(move || {
        let _ = epher_lsp::run(server);
    });
    let mut client = Client {
        connection: client_connection,
        next_id: 1,
        capabilities: Value::Null,
    };
    let id = client.request(
        "initialize",
        serde_json::to_value(InitializeParams::default())?,
    );
    let response = client.response(id);
    assert!(response.error.is_none(), "initialize succeeds");
    client.capabilities = response.result.expect("initialize result");
    client.notify("initialized", json!({}));
    Ok(client)
}

fn open(client: &mut Client, name: &str, text: &str) -> Uri {
    let uri = uri(name);
    client.notify(
        "textDocument/didOpen",
        serde_json::to_value(DidOpenTextDocumentParams {
            text_document: TextDocumentItem {
                uri: uri.clone(),
                language_id: "epher".to_string(),
                version: 1,
                text: text.to_string(),
            },
        })
        .expect("params"),
    );
    uri
}

#[test]
fn a_document_evaluates_and_reports_inline_results_and_errors() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    // The pass is fail-fast: `y = 3` after the error never runs, so it
    // earns no hint and no diagnostic.
    let uri = open(&mut client, "memo://calc.epher", "x = 40 + 2\n1 / 0\ny = 3");

    let published = client.diagnostics();
    assert_eq!(published.diagnostics.len(), 1, "one error: the division");
    assert!(published.diagnostics[0]
        .message
        .contains("division by zero"));
    assert_eq!(published.diagnostics[0].range.start.line, 1);
    assert_eq!(published.version, Some(1));

    // inline results: two value-producing statements get hints
    let id = client.request(
        "textDocument/inlayHint",
        json!({
            "textDocument": { "uri": uri.to_string() },
            "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 2, "character": 5 } }
        }),
    );
    let response = client.response(id);
    let hints = response
        .result
        .expect("hints")
        .as_array()
        .expect("array")
        .clone();
    let labels: Vec<&str> = hints
        .iter()
        .map(|h| h["label"].as_str().expect("label"))
        .collect();
    assert_eq!(labels, vec!["= 42"]);
    assert_eq!(hints[0]["position"]["line"], 0);

    Ok(())
}

#[test]
fn hover_and_completion_answer_from_the_catalog() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(&mut client, "memo://pi.epher", "pi");
    let _ = client.diagnostics();

    // hover over `pi` (position 0..2 on line 0)
    let id = client.request(
        "textDocument/hover",
        serde_json::to_value(TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            position: Position {
                line: 0,
                character: 1,
            },
        })?,
    );
    let response = client.response(id);
    let hover = response.result.expect("hover");
    let value = hover["contents"]["value"].as_str().expect("markdown");
    assert!(
        value.contains("circle constant"),
        "hover says what pi is: {value}"
    );
    assert!(
        value.contains("3.14159"),
        "hover shows the live value: {value}"
    );

    // completion lists builtins and keywords
    let id = client.request(
        "textDocument/completion",
        serde_json::to_value(TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri },
            position: Position {
                line: 0,
                character: 0,
            },
        })?,
    );
    let response = client.response(id);
    let items = response
        .result
        .expect("items")
        .as_array()
        .expect("array")
        .clone();
    let labels: Vec<&str> = items
        .iter()
        .map(|i| i["label"].as_str().expect("label"))
        .collect();
    assert!(labels.contains(&"sin"), "functions: {labels:?}");
    assert!(labels.contains(&"pi"), "constants: {labels:?}");
    assert!(labels.contains(&"def"), "keywords: {labels:?}");
    assert!(labels.contains(&"satphen"), "supplementary: {labels:?}");

    Ok(())
}

#[test]
fn an_edit_reanalyzes_and_republishes() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(&mut client, "memo://edit.epher", "1 / 0");
    let published = client.diagnostics();
    assert_eq!(published.diagnostics.len(), 1);

    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": { "uri": uri.to_string(), "version": 2 },
            "contentChanges": [ { "text": "2 ^ 10" } ]
        }),
    );
    let published = client.diagnostics();
    assert!(published.diagnostics.is_empty(), "the fix clears the error");
    assert_eq!(published.version, Some(2));

    Ok(())
}

/// Keep the receiver type named for the client struct: the in-memory
/// connection's receiver is read through `recv`, never polled.
#[allow(dead_code)]
fn _receiver_is_drained(_rx: &Receiver<Message>) {}

#[test]
fn snippets_arrive_as_snippet_completion_items() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(&mut client, "memo://snip.epher", "1");
    let _ = client.diagnostics();
    let id = client.request(
        "textDocument/completion",
        serde_json::to_value(TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri },
            position: Position {
                line: 0,
                character: 0,
            },
        })?,
    );
    let response = client.response(id);
    let items = response
        .result
        .expect("items")
        .as_array()
        .expect("array")
        .clone();
    let def = items
        .iter()
        .find(|i| i["label"] == "def")
        .expect("a def snippet");
    assert_eq!(def["insertTextFormat"], 2, "snippet format");
    assert!(def["insertText"]
        .as_str()
        .expect("body")
        .contains("def ${1:"));
    Ok(())
}

#[test]
fn rapid_edits_coalesce_into_one_pass() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(&mut client, "memo://burst.epher", "1");
    let first = client.diagnostics();
    assert_eq!(first.version, Some(1));

    // Two keystrokes inside the quiet gap: one pass for the newest text.
    for (version, text) in [(2, "2"), (3, "3")] {
        client.notify(
            "textDocument/didChange",
            json!({
                "textDocument": { "uri": uri.to_string(), "version": version },
                "contentChanges": [ { "text": text } ]
            }),
        );
    }
    let coalesced = client
        .diagnostics_within(2000)
        .expect("the quiet gap ends with one publish");
    assert_eq!(coalesced.version, Some(3), "the newest text wins");
    assert!(
        client.diagnostics_within(500).is_none(),
        "no second pass for the intermediate version"
    );
    Ok(())
}

#[test]
fn unit_suffixes_color_as_units() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    // 2 m is a quantity (the m is a unit); y is a variable; f(1) a call.
    let uri = open(&mut client, "memo://units.epher", "2 m + y\nf(1)");
    let _ = client.diagnostics();
    let id = client.request(
        "textDocument/semanticTokens/full",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    let data = response.result.expect("tokens")["data"]
        .as_array()
        .expect("array")
        .clone();
    // legend: 0 number, 1 variable, 2 function, 3 keyword, 4 operator, 5 string, 6 unit
    let types: Vec<u64> = data
        .chunks(5)
        .map(|t| t[3].as_u64().expect("token type"))
        .collect();
    assert_eq!(
        types,
        vec![0, 6, 4, 1, 2, 4, 0, 4],
        "the m in 2 m is a unit"
    );
    Ok(())
}

#[test]
fn run_reports_lines_and_graphs() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    // One value statement, one statement with no value, one plot: the
    // run's report mirrors what the calculator would print, and the
    // plot renders as an in-memory SVG document (ADR-0069).
    let uri = open(
        &mut client,
        "memo://run.epher",
        "x = 40 + 2\ndef double(n) = n * 2\ngraph sin(x) from 0 to 6\n",
    );
    let _ = client.diagnostics();
    let id = client.request(
        "epher/run",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    assert!(
        response.error.is_none(),
        "run succeeds: {:?}",
        response.error
    );
    let result = response.result.expect("run report");
    let statements = result["statements"].as_array().expect("statements");
    assert_eq!(statements.len(), 3, "one entry per statement");
    assert_eq!(statements[0]["line"], json!(0));
    assert!(
        statements[0]["display"]
            .as_str()
            .unwrap_or("")
            .contains("42"),
        "the assignment's answer shows: {:?}",
        statements[0]["display"]
    );
    assert_eq!(
        statements[1]["display"],
        json!(null),
        "a def produces no value"
    );
    assert!(
        !statements[2]["error"].as_bool().unwrap_or(true),
        "the graph line plots"
    );
    let svgs = result["svgs"].as_array().expect("svgs");
    assert_eq!(svgs.len(), 1, "one 2D graph document");
    assert!(
        svgs[0].as_str().unwrap().contains("<svg"),
        "an SVG document"
    );
    Ok(())
}

#[test]
fn run_reports_a_wrong_variable_graph_as_an_error_not_empty_svgs() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    // `graph sin(s)` never references x: the statement reports the
    // diagnostic instead of succeeding with empty svgs (ticket #430),
    // so every svgs-consuming client shows the error.
    let uri = open(
        &mut client,
        "memo://wrong-var.epher",
        "graph sin(s) from -6 to 6\n",
    );
    let _ = client.diagnostics();
    let id = client.request(
        "epher/run",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    assert!(
        response.error.is_none(),
        "run succeeds: {:?}",
        response.error
    );
    let result = response.result.expect("run report");
    let statements = result["statements"].as_array().expect("statements");
    assert!(
        statements[0]["error"].as_bool().unwrap_or(false),
        "the wrong-variable plot is an error: {:?}",
        statements[0]
    );
    let display = statements[0]["display"].as_str().unwrap_or_default();
    assert!(display.contains("x"), "names the plot variable: {display}");
    let svgs = result["svgs"].as_array().expect("svgs");
    assert!(svgs.is_empty(), "a rejected plot carries no document");
    Ok(())
}

#[test]
fn run_renders_a_graph_over_the_documents_own_variables() -> Result<(), Box<dyn Error>> {
    const GOLDEN_POINTS: &str = "48.0,348.9 52.9,346.3 57.8,343.6 62.7,340.9 67.6,338.2 72.5,335.6 77.4,332.9 82.4,330.2 87.3,327.6 92.2,324.9 97.1,322.2 102.0,319.5 106.9,316.9 111.8,314.2 116.7,311.5 121.6,308.9 126.5,306.2 131.4,303.5 136.3,300.8 141.2,298.2 146.2,295.5 151.1,292.8 156.0,290.2 160.9,287.5 165.8,284.8 170.7,282.2 175.6,279.5 180.5,276.8 185.4,274.1 190.3,271.5 195.2,268.8 200.1,266.1 205.0,263.5 209.9,260.8 214.9,258.1 219.8,255.4 224.7,252.8 229.6,250.1 234.5,247.4 239.4,244.8 244.3,242.1 249.2,239.4 254.1,236.7 259.0,234.1 263.9,231.4 268.8,228.7 273.7,226.1 278.7,223.4 283.6,220.7 288.5,218.0 293.4,215.4 298.3,212.7 303.2,210.0 308.1,207.4 313.0,204.7 317.9,202.0 322.8,199.3 327.7,196.7 332.6,194.0 337.5,191.3 342.5,188.7 347.4,186.0 352.3,183.3 357.2,180.7 362.1,178.0 367.0,175.3 371.9,172.6 376.8,170.0 381.7,167.3 386.6,164.6 391.5,162.0 396.4,159.3 401.3,156.6 406.3,153.9 411.2,151.3 416.1,148.6 421.0,145.9 425.9,143.3 430.8,140.6 435.7,137.9 440.6,135.2 445.5,132.6 450.4,129.9 455.3,127.2 460.2,124.6 465.1,121.9 470.1,119.2 475.0,116.5 479.9,113.9 484.8,111.2 489.7,108.5 494.6,105.9 499.5,103.2 504.4,100.5 509.3,97.8 514.2,95.2 519.1,92.5 524.0,89.8 528.9,87.2 533.8,84.5 538.8,81.8 543.7,79.2 548.6,76.5 553.5,73.8 558.4,71.1 563.3,68.5 568.2,65.8 573.1,63.1 578.0,60.5 582.9,57.8 587.8,55.1 592.7,52.4 597.6,49.8 602.6,47.1 607.5,44.4 612.4,41.8 617.3,39.1 622.2,36.4 627.1,33.7 632.0,31.1";
    let mut client = start()?;
    // The fresh-user shape (#402): an assignment feeding the graph's
    // source. The run report must carry a real SVG document - never an
    // empty string, which the client would save as a 0-byte file - and
    // the samples must land on drawn coordinates: the polyline's
    // points are the mini-golden, pinned vertex for vertex. The source
    // is linear (`amp * x` over 0 to 6) so every coordinate is plain
    // IEEE arithmetic, bit-exact on every platform; a transcendental
    // source would pin libm's last ulp instead of the sampler's
    // contract. First and last vertices at the plot edges (48.0 and
    // 632.0) prove the domain maps onto the full frame.
    let uri = open(
        &mut client,
        "memo://graph-var.epher",
        "# graph demo\namp = 3\ngraph amp * x from 0 to 6\n",
    );
    let _ = client.diagnostics();
    let id = client.request(
        "epher/run",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    assert!(
        response.error.is_none(),
        "run succeeds: {:?}",
        response.error
    );
    let result = response.result.expect("run report");
    let svgs = result["svgs"].as_array().expect("svgs");
    assert_eq!(svgs.len(), 1, "one svg per graph, got: {svgs:?}");
    let svg = svgs[0].as_str().expect("svg document");
    assert!(
        svg.starts_with("<svg "),
        "a standalone document, got {svg:?}"
    );
    const POLYLINE: &str = "<polyline class=\"curve curve-0\" points=\"";
    let start = svg
        .find(POLYLINE)
        .unwrap_or_else(|| panic!("the sampled data is drawn as the curve polyline: {svg:?}"));
    let start = start + POLYLINE.len();
    let end = start
        + svg[start..]
            .find("\" />")
            .unwrap_or_else(|| panic!("the polyline closes: {svg:?}"));
    assert_eq!(
        &svg[start..end],
        GOLDEN_POINTS,
        "samples map to drawn coordinates"
    );
    Ok(())
}

#[test]
fn run_survives_a_failing_statement() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(
        &mut client,
        "memo://run-error.epher",
        "x = 40 + 2\nnope + 1\ny = 1 + 1\n",
    );
    let _ = client.diagnostics();
    let id = client.request(
        "epher/run",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    assert!(response.error.is_none(), "the run itself succeeds");
    let result = response.result.expect("run report");
    let statements = result["statements"].as_array().expect("statements");
    assert!(
        statements[1]["error"].as_bool().unwrap_or(false),
        "the bad statement is marked"
    );
    assert!(
        statements[2]["display"]
            .as_str()
            .unwrap_or("")
            .contains("2"),
        "evaluation continues past the failure"
    );
    // A failure is its own tier (ADR-0079): the pane presentation
    // marks the failed statement's lines as errors, never answers.
    let failed = &statements[1]["presentation"]["lines"];
    assert_eq!(failed[0]["kind"], json!("error"), "the failure tier");
    assert_eq!(statements[1]["presentation"]["answer"], json!(false));
    Ok(())
}

#[test]
fn run_carries_the_pane_presentation() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    // One knob echo, one labeled answer, a data loop that grids, a
    // long list that folds, and a trailing check: the run carries the
    // result pane's presentation (ADR-0078) beside the verbatim
    // display (ADR-0069 amendment). The silent const (ADR-0080)
    // produces no display at all, so it cannot reach the pane.
    let uri = open(
        &mut client,
        "memo://present.epher",
        "const r = 5\nr\nprint(\"area:\", pi * r^2)\ndef row(k) = {k, 2 * k}\nfor k in 1 to 3 do row(k)\nbig = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24}\nbig\nprint(\"symmetric:\", 1 == 1)\n",
    );
    let _ = client.diagnostics();
    let id = client.request(
        "epher/run",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    assert!(
        response.error.is_none(),
        "run succeeds: {:?}",
        response.error
    );
    let result = response.result.expect("run report");
    let statements = result["statements"].as_array().expect("statements");
    assert_eq!(statements.len(), 8, "one entry per statement");

    // The silent const binds without a display, and carries no
    // presentation: nothing for a pane to draw.
    assert_eq!(statements[0]["display"], json!(null));
    assert!(statements[0].get("presentation").is_none());

    // The knob echo is setup: dim, value voice, no answer.
    assert_eq!(
        statements[1]["presentation"]["lines"][0]["kind"],
        json!("setup")
    );
    assert_eq!(
        statements[1]["presentation"]["lines"][0]["text"],
        json!("= 5")
    );
    assert_eq!(statements[1]["presentation"]["answer"], json!(false));

    // The labeled result carries the answer (the trailing check
    // points above itself), and the run names its source line.
    assert_eq!(
        statements[2]["presentation"]["lines"][0]["kind"],
        json!("labeled")
    );
    assert_eq!(statements[2]["presentation"]["answer"], json!(true));
    assert_eq!(result["answerLine"], json!(2));

    // The data loop's matrix grids: cells, column widths, `= ` prefix.
    let grid = &statements[4]["presentation"]["lines"][0]["grid"];
    assert_eq!(grid["cells"], json!([["1", "2"], ["2", "4"], ["3", "6"]]));
    assert_eq!(grid["widths"], json!([1, 1]));
    assert_eq!(grid["prefix"], json!("= "));

    // The 24-element list folds at 20 shown, 4 hidden.
    let list = &statements[6]["presentation"]["lines"][0]["list"];
    assert_eq!(list["elements"].as_array().map(Vec::len), Some(24));
    assert_eq!(list["hidden"], json!(4));

    // The trailing check reads as a verdict, never the answer.
    let check = &statements[7]["presentation"]["lines"][0];
    assert_eq!(check["kind"], json!("labeled"));
    assert_eq!(check["verdict"], json!(true));
    assert_eq!(statements[7]["presentation"]["answer"], json!(false));
    Ok(())
}

#[test]
fn run_reflects_the_debounced_text() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(&mut client, "memo://run-debounce.epher", "x = 1");
    let _ = client.diagnostics_within(2000);
    // An edit inside the quiet gap: the run must see the held text,
    // not the stale analyzed one.
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": { "uri": uri.to_string(), "version": 2 },
            "contentChanges": [ { "text": "x = 40 + 2" } ]
        }),
    );
    let id = client.request(
        "epher/run",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    let result = response.result.expect("run report");
    assert!(
        result["statements"][0]["display"]
            .as_str()
            .unwrap_or("")
            .contains("42"),
        "the held text runs: {:?}",
        result["statements"][0]["display"]
    );
    Ok(())
}

#[test]
fn run_shows_tables_multiline() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    // The table is the long, multi-line answer the results pane exists
    // for: its rendering keeps its newlines (ADR-0069).
    let uri = open(
        &mut client,
        "memo://table.epher",
        "table sin(x) from 0 to 3",
    );
    let _ = client.diagnostics();
    let id = client.request(
        "epher/run",
        json!({ "textDocument": { "uri": uri.to_string() } }),
    );
    let response = client.response(id);
    assert!(
        response.error.is_none(),
        "run succeeds: {:?}",
        response.error
    );
    let result = response.result.expect("run report");
    let statements = result["statements"].as_array().expect("statements");
    assert_eq!(statements.len(), 1);
    let display = statements[0]["display"].as_str().expect("table rendered");
    assert!(
        display.contains('\n'),
        "the table keeps its newlines: {display:?}"
    );
    assert!(!statements[0]["error"].as_bool().unwrap_or(true));
    Ok(())
}

#[test]
fn definition_jumps_from_a_use_to_its_def_and_builtins_answer_null() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    // The capability itself: eglot refuses M-. without it.
    assert_eq!(
        client.capabilities["capabilities"]["definitionProvider"],
        serde_json::Value::Bool(true),
        "the server advertises definitionProvider"
    );

    let script = "\
def gem(a) = a * 2
const base = 10
total = gem(base)
total + base";
    let uri = open(&mut client, "memo://defs.epher", script);
    let _ = client.diagnostics();

    // M-. on the use of `gem` (line 2, character 9) lands on the def's name.
    let id = client.request(
        "textDocument/definition",
        serde_json::to_value(TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            position: Position {
                line: 2,
                character: 9,
            },
        })?,
    );
    let response = client.response(id);
    let location = response
        .result
        .expect("a location for a user-defined function");
    assert_eq!(location["uri"], json!(uri.to_string()));
    assert_eq!(location["range"]["start"]["line"], 0);
    assert_eq!(location["range"]["start"]["character"], 4);
    assert_eq!(location["range"]["end"]["character"], 7);

    // M-. on the use of `base` (line 2, character 13) lands on the const's name.
    let id = client.request(
        "textDocument/definition",
        serde_json::to_value(TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            position: Position {
                line: 2,
                character: 13,
            },
        })?,
    );
    let response = client.response(id);
    let location = response.result.expect("a location for a user constant");
    assert_eq!(location["range"]["start"]["line"], 1);
    assert_eq!(location["range"]["start"]["character"], 6);
    assert_eq!(location["range"]["end"]["character"], 10);

    // M-. on a later use of `total` lands on the assignment that bound it.
    let id = client.request(
        "textDocument/definition",
        serde_json::to_value(TextDocumentPositionParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            position: Position {
                line: 3,
                character: 2,
            },
        })?,
    );
    let response = client.response(id);
    let location = response
        .result
        .expect("a location for an assigned variable");
    assert_eq!(location["range"]["start"]["line"], 2);
    assert_eq!(location["range"]["start"]["character"], 0);
    assert_eq!(location["range"]["end"]["character"], 5);

    // Builtins and unknowns have no source location: null, never an
    // error (null is LSP-legal; the client says so).
    let builtin = open(&mut client, "memo://builtin.epher", "pi\nnope");
    let _ = client.diagnostics();
    for (line, name) in [(0u32, "pi"), (1, "nope")] {
        let id = client.request(
            "textDocument/definition",
            serde_json::to_value(TextDocumentPositionParams {
                text_document: TextDocumentIdentifier {
                    uri: builtin.clone(),
                },
                position: Position { line, character: 1 },
            })?,
        );
        let response = client.response(id);
        assert!(
            response.error.is_none(),
            "{name} answers null, not an error: {:?}",
            response.error
        );
        assert_eq!(response.result, Some(serde_json::Value::Null), "{name}");
    }

    Ok(())
}

// ===== the run documents' palette (ADR-0102) =====

fn run_svgs(client: &mut Client, uri: &Uri, palette: Option<&str>) -> Vec<String> {
    let mut params = json!({ "textDocument": { "uri": uri.to_string() } });
    if let Some(palette) = palette {
        params["palette"] = json!(palette);
    }
    let id = client.request("epher/run", params);
    let response = client.response(id);
    assert!(
        response.error.is_none(),
        "run succeeds: {:?}",
        response.error
    );
    let result = response.result.expect("run report");
    result["svgs"]
        .as_array()
        .expect("svgs")
        .iter()
        .map(|svg| svg.as_str().expect("svg document").to_string())
        .collect()
}

#[test]
fn the_run_paints_the_default_canvas_without_a_palette_parameter() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(
        &mut client,
        "memo://canvas-default.epher",
        "graph sin(x) from 0 to 6\n",
    );
    let _ = client.diagnostics();
    let svgs = run_svgs(&mut client, &uri, None);
    assert_eq!(svgs.len(), 1);
    assert!(
        svgs[0].contains("<rect x=\"0\" y=\"0\" width=\"640\" height=\"400\" fill=\"#141416\""),
        "the dark canvas paints behind the drawing: {}",
        svgs[0]
    );
    Ok(())
}

#[test]
fn the_run_wears_the_requested_palette() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let light = open(
        &mut client,
        "memo://canvas-light.epher",
        "graph sin(x) from 0 to 6\n",
    );
    let _ = client.diagnostics();
    let svgs = run_svgs(&mut client, &light, Some("light"));
    assert_eq!(svgs.len(), 1);
    assert!(
        svgs[0].contains("fill=\"#f7f8f8\""),
        "the light canvas: {}",
        svgs[0]
    );
    assert!(
        svgs[0].contains("stroke: #0e8074"),
        "the light curve: {}",
        svgs[0]
    );

    // Case-insensitive names, and the night theme reaches the client too.
    let night = open(
        &mut client,
        "memo://canvas-night.epher",
        "graph sin(x) from 0 to 6\n",
    );
    let _ = client.diagnostics();
    let svgs = run_svgs(&mut client, &night, Some("  NIGHT  "));
    assert!(
        svgs[0].contains("fill=\"#0d0000\""),
        "the night canvas: {}",
        svgs[0]
    );
    Ok(())
}

#[test]
fn an_unknown_palette_falls_back_to_dark() -> Result<(), Box<dyn Error>> {
    let mut client = start()?;
    let uri = open(
        &mut client,
        "memo://canvas-bogus.epher",
        "graph sin(x) from 0 to 6\n",
    );
    let _ = client.diagnostics();
    let svgs = run_svgs(&mut client, &uri, Some("solarized"));
    assert_eq!(svgs.len(), 1);
    assert!(
        svgs[0].contains("fill=\"#141416\""),
        "the fallback canvas: {}",
        svgs[0]
    );
    Ok(())
}
