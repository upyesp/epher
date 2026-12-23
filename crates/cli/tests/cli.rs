use std::io::Write;
use std::process::{Command, Stdio};

fn epher_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_epher-cli"))
}

/// Run a REPL session with piped stdin, returning its stdout and stderr.
fn repl_session(store_dir: &str, input: &str) -> (String, String) {
    let mut child = epher_bin()
        .arg("repl")
        .env("EPHER_STORE_DIR", store_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// Run a REPL session with piped stdin, returning its stdout.
fn repl_output(store_dir: &str, input: &str) -> String {
    repl_session(store_dir, input).0
}

/// Run one-shot against an isolated store dir, returning stdout.
fn one_shot_output(expr: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let out = epher_bin()
        .arg(expr)
        .env("EPHER_STORE_DIR", dir.path().to_str().unwrap())
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// Run a piped stdin script (`epher -`) against an isolated store
/// dir, returning its process output.
fn piped_script(input: &str) -> std::process::Output {
    let dir = tempfile::tempdir().unwrap();
    let mut child = epher_bin()
        .arg("-")
        .env("EPHER_STORE_DIR", dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn one_shot_evaluates_and_prints() {
    assert_eq!(one_shot_output("2 + 3 * 4").trim(), "14");
}

#[test]
fn one_shot_accepts_semicolon_scripts() {
    assert_eq!(one_shot_output("x = 10; x + 5").trim(), "10\n15");
}

#[test]
fn one_shot_accepts_newline_separated_scripts() {
    assert_eq!(one_shot_output("x = 3\nx * 10").trim(), "3\n30");
}

#[test]
fn one_shot_accepts_mixed_separators_and_blank_lines() {
    assert_eq!(one_shot_output("x = 3;;\n\ny = x + 1\ny").trim(), "3\n4\n4");
}

#[test]
fn one_shot_runs_the_table_command() {
    // `table` is a shell command, not a grammar statement (#441): the
    // one-shot loop dispatches it like the REPL's step does, instead of
    // parse-erroring on the name `table` followed by junk.
    let out = one_shot_output("table x ^ 2 from -2 to 2 points 5");
    assert!(out.contains("x           y"), "stdout was: {out}");
    assert!(out.contains("0           0"), "stdout was: {out}");
    assert!(out.contains("2           4"), "stdout was: {out}");
}

#[test]
fn one_shot_runs_table_among_statements() {
    let out = one_shot_output("d = {1, 2, 3}\ntable x ^ 2 values d");
    assert!(out.contains("{1, 2, 3}"), "stdout was: {out}");
    assert!(out.contains("3           9"), "stdout was: {out}");
}

#[test]
fn one_shot_errors_on_bad_input() {
    let dir = tempfile::tempdir().unwrap();
    let out = epher_bin()
        .arg("2 +")
        .env("EPHER_STORE_DIR", dir.path().to_str().unwrap())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("error"));
}

#[test]
fn repl_runs_scripts_and_keeps_state() {
    let dir = tempfile::tempdir().unwrap();
    let out = repl_output(
        dir.path().to_str().unwrap(),
        "x = 5; x + 1\ndef f(n) = n * 2\nf(x)\nquit\n",
    );
    assert!(out.contains("6"), "stdout was: {out}");
    assert!(out.contains("10"), "stdout was: {out}");
    // the bare def produces no error line
    assert!(!out.contains("error"), "stdout was: {out}");
}

#[test]
fn repl_persists_functions_and_history_across_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    // session 1: define + save a function, evaluate, quit
    let out1 = repl_output(path, "def f(x) = x ^ 2\nsave f\nf(3)\nquit\n");
    assert!(out1.contains("saved f"), "stdout was: {out1}");
    assert!(out1.contains("= 9"), "stdout was: {out1}");

    // session 2: the saved function is loaded from the store
    let out2 = repl_output(path, "f(4)\nquit\n");
    assert!(out2.contains("= 16"), "stdout was: {out2}");

    // history persisted too (visible as the definition line on load? no,
    // history is display-only; check the store file exists)
    assert!(dir.path().join("function/f.json").exists());
    assert!(dir.path().join("setting/history.json").exists());
}

#[test]
fn repl_save_requires_a_definition_in_session() {
    let dir = tempfile::tempdir().unwrap();
    let (out, err) = repl_session(dir.path().to_str().unwrap(), "save nope\nquit\n");
    assert!(err.contains("no definition for nope"), "stderr was: {err}");
    assert!(!out.contains("no definition"), "stdout was: {out}");
}

// ADR-0096: `clear history` through the real REPL path (piped reader,
// `repl_line`'s per-line save) empties the store file, keeps the saved
// definitions, and a restart sees the empty history. The REPL finally
// has the gesture the TUI, the desktop app, and the PWA have.
#[test]
fn repl_clear_history_empties_the_store_and_keeps_definitions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    // `save f` is what carries a function across restarts (ADR-0040);
    // the clear must not touch that side of the store.
    let out1 = repl_output(path, "6+3\ndef f(x) = x * 2\nsave f\ngraph x ^ 2\nquit\n");
    assert!(out1.contains("saved f"), "stdout was: {out1}");
    assert!(out1.contains("= 9"), "stdout was: {out1}");
    let history_file = dir.path().join("setting/history.json");
    let stored = std::fs::read_to_string(&history_file).unwrap();
    // ADR-0097: the store holds records, the line and its answer apart.
    assert!(
        stored.contains("{\"expr\":\"6+3\",\"out\":\"= 9\"}"),
        "history.json was: {stored}"
    );

    let out2 = repl_output(path, "clear history\nquit\n");
    assert!(
        out2.contains("history cleared (definitions kept)"),
        "stdout was: {out2}"
    );
    let stored = std::fs::read_to_string(&history_file).unwrap();
    assert!(
        stored.contains("\"value\":[]"),
        "the store holds an empty history after the clear: {stored}"
    );
    assert!(
        dir.path().join("function/f.json").exists(),
        "f is still saved"
    );

    // A restart sees the empty history, the saved function still
    // answers, and the next line starts a fresh transcript.
    let out3 = repl_output(path, "f(4)\nquit\n");
    assert!(out3.contains("= 8"), "the saved function survived: {out3}");
    let stored = std::fs::read_to_string(&history_file).unwrap();
    assert_eq!(
        stored, "{\"key\":\"history\",\"value\":[{\"expr\":\"f(4)\",\"out\":\"= 8\"}]}",
        "a fresh transcript: only the new line, none of the cleared ones, as a record"
    );
}

#[test]
fn repl_records_a_table_in_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let out = repl_output(path, "table sin(x) from 0 to 3\nquit\n");
    assert!(out.contains("x"), "the table prints: {out}");
    // The command joins the shared history like every other line (the
    // graph precedent): the REPL records it, not just the plot lines.
    let history = std::fs::read_to_string(dir.path().join("setting/history.json")).unwrap();
    assert!(
        history.contains("table sin(x) from 0 to 3"),
        "history was: {history}"
    );
}

#[test]
fn language_command_persists_the_setting() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let out = repl_output(path, "language fr\nquit\n");
    assert!(out.contains("language set to fr"), "stdout was: {out}");
    // the preference is stored and reloaded on restart
    assert!(dir.path().join("setting/language.json").exists());
    let raw = std::fs::read_to_string(dir.path().join("setting/language.json")).unwrap();
    assert!(raw.contains("\"fr\""), "setting file was: {raw}");

    let out2 = repl_output(path, "quit\n");
    assert!(out2.contains("epher>"), "stdout was: {out2}");
}

#[test]
fn unsupported_language_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let (out, err) = repl_session(dir.path().to_str().unwrap(), "language xx\nquit\n");
    assert!(err.contains("unsupported language xx"), "stderr was: {err}");
    assert!(!out.contains("unsupported language"), "stdout was: {out}");
}

#[test]
fn save_script_persists_and_reloads_the_last_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    // session 1: run a script, save it
    let out1 = repl_output(path, "x = 10; y = x + 5\nsave script setup\nquit\n");
    assert!(out1.contains("saved script setup"), "stdout was: {out1}");
    assert!(dir.path().join("script/setup.json").exists());

    // session 2: the saved script ran at startup (y is defined)
    let out2 = repl_output(path, "y\nquit\n");
    assert!(out2.contains("= 15"), "stdout was: {out2}");
}

#[test]
fn save_script_without_a_preceding_line_errors() {
    let dir = tempfile::tempdir().unwrap();
    let (out, err) = repl_session(dir.path().to_str().unwrap(), "save script empty\nquit\n");
    assert!(err.contains("nothing to save"), "stderr was: {err}");
    assert!(!out.contains("nothing to save"), "stdout was: {out}");
}

/// The clig.dev conventions (ADR-0013): stdout carries data, stderr
/// carries diagnostics, and exit codes tell scripts what happened.
mod conventions {
    use super::*;

    #[test]
    fn stdin_script_prints_results_to_stdout_and_errors_to_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let mut child = epher_bin()
            .arg("-")
            .env("EPHER_STORE_DIR", dir.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(b"2 + 2\n1 / 0\n3 * 3\n")
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stdout.contains("= 4"), "stdout was: {stdout}");
        assert!(stdout.contains("= 9"), "stdout was: {stdout}");
        assert!(
            !stdout.contains("error"),
            "errors must not pollute piped data: {stdout}"
        );
        assert!(
            stderr.contains("error: division by zero"),
            "stderr was: {stderr}"
        );
        // the script kept going *and* reported failure
        assert_eq!(out.status.code(), Some(1));
    }

    #[test]
    fn a_wrong_variable_graph_fails_the_piped_line_with_the_variable_named() {
        // The plot statement itself errors (ticket #430); the message
        // goes to stderr like every diagnostic, and the exit code says
        // the line failed. The control still exits 0.
        let out = piped_script("graph sin(s) from -6 to 6\n");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("free variable(s) x"),
            "stderr was: {stderr}"
        );
        assert_eq!(out.status.code(), Some(1));

        let out = piped_script("graph sin(x) from 0 to 6\n");
        assert_eq!(out.status.code(), Some(0), "the control plots");
    }

    #[test]
    fn clean_stdin_script_exits_zero() {
        let dir = tempfile::tempdir().unwrap();
        let mut child = epher_bin()
            .arg("-")
            .env("EPHER_STORE_DIR", dir.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.as_mut().unwrap().write_all(b"2 + 2\n").unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(0));
        assert!(String::from_utf8_lossy(&out.stderr).is_empty());
    }

    #[test]
    fn help_flags_go_to_stdout_with_exit_zero() {
        // Short help is concise (examples + a pointer); long help carries
        // the documentation links.
        let short = epher_bin().arg("-h").output().unwrap();
        assert_eq!(short.status.code(), Some(0), "-h exits 0");
        let short_text = String::from_utf8_lossy(&short.stdout);
        assert!(short_text.contains("EXAMPLES:"), "-h leads with examples");
        assert!(short_text.contains("--help"), "-h points at the manual");

        let long = epher_bin().arg("--help").output().unwrap();
        assert_eq!(long.status.code(), Some(0), "--help exits 0");
        let long_text = String::from_utf8_lossy(&long.stdout);
        assert!(
            long_text.contains("epher.org/guide"),
            "--help links the docs"
        );
        assert!(
            long_text.contains("github.com/upyesp/epher/issues"),
            "support path"
        );

        let version = epher_bin().arg("--version").output().unwrap();
        assert_eq!(version.status.code(), Some(0));
        assert!(String::from_utf8_lossy(&version.stdout).starts_with("epher "));
    }

    #[test]
    fn usage_errors_exit_two_on_stderr() {
        // The expression positional and subcommands are mutually
        // exclusive: mixing them is a usage error, not a guess.
        let out = epher_bin().args(["1 + 1", "repl"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).contains("cannot be used with"));
        assert!(String::from_utf8_lossy(&out.stdout).is_empty());
    }

    #[test]
    fn help_with_unknown_topic_exits_two_on_stderr() {
        let out = epher_bin().args(["help", "bogus"]).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("unrecognized subcommand 'bogus'"),
            "stderr was: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn help_with_a_topic_prints_that_commands_help_on_stdout() {
        let out = epher_bin().args(["help", "repl"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0));
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains("Lines evaluate one at a time"),
            "help was: {text}"
        );
        assert!(text.contains("epher repl"), "usage line present: {text}");
        assert!(text.contains("load <file-or-name>"), "load documented");
    }
}

// --- graph lines and SVG export (ADR-0020) ---

#[test]
fn one_shot_mixes_statements_and_graph_saves() {
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("plot.svg");
    let input = format!("2 + 2\ngraph sin(x)\ngraph save {}", svg.display());
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(input)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("4"), "stdout was: {stdout}");
    assert!(stdout.contains("graph: sin(x)"), "stdout was: {stdout}");
    assert!(stdout.contains("saved"), "stdout was: {stdout}");
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.starts_with("<svg "), "{doc}");
    assert!(doc.contains("y = sin(x)"), "{doc}");
    assert!(doc.contains("<style>"), "self-contained: {doc}");
}

#[test]
fn piped_scripts_save_svgs_across_lines() {
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("piped.svg");
    let script = format!("graph x ^ 2 - 1\ngraph save {}\n", svg.display());
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    out.stdin
        .as_ref()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let out = out.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(svg.exists());
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.contains("y = x ^ 2 - 1"), "{doc}");
    // the points of interest carry their labels into the file
    assert!(doc.contains("root"), "{doc}");
}

/// The REPL with stdin still open, for tests that write to the store
/// while the session runs.
fn spawn_live_repl(store_dir: &str) -> std::process::Child {
    epher_bin()
        .arg("repl")
        .env("EPHER_STORE_DIR", store_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// Poll the store's history until `pred` holds, for tests where another
/// frontend writes while the REPL is open (atomic writes mean the file
/// is always whole when it is readable).
fn wait_for_history(store_dir: &str, pred: impl Fn(&str) -> bool, what: &str) {
    let path = std::path::Path::new(store_dir).join("setting/history.json");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if pred(&text) {
                return;
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the store never held {what}"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Publish/subscribe (ADR-0010 amendment, 2026-11-27): a write from
/// another frontend while the REPL is open must survive the REPL's next
/// per-line save. The stale in-memory view used to overwrite the whole
/// history; the other frontend's entry vanished from the store, data
/// loss, not just a stale display (found live: the TUI's `4+5` was
/// erased by the open REPL's next line).
#[test]
fn repl_keeps_a_foreign_write_that_lands_mid_session() {
    let dir = tempfile::tempdir().unwrap();
    let store_dir = dir.path().to_str().unwrap().to_string();
    let mut child = spawn_live_repl(&store_dir);
    let stdin = child.stdin.as_mut().unwrap();
    stdin.write_all(b"2+3\n").unwrap();
    stdin.flush().unwrap();
    wait_for_history(
        &store_dir,
        |t| t.contains("2+3"),
        "the REPL's own first line",
    );
    // A one-shot writes while the REPL sits at its prompt (the TUI or
    // desktop app in the field report; the one-shot is the same door).
    let foreign = epher_bin()
        .arg("4+5")
        .env("EPHER_STORE_DIR", &store_dir)
        .output()
        .unwrap();
    assert!(foreign.status.success());
    wait_for_history(&store_dir, |t| t.contains("4+5"), "the foreign write");
    stdin.write_all(b"7-1\n").unwrap();
    stdin.flush().unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("6"), "7-1 must still evaluate: {stdout}");
    let final_history = std::fs::read_to_string(dir.path().join("setting/history.json")).unwrap();
    assert!(
        final_history.contains("2+3"),
        "own first line: {final_history}"
    );
    assert!(
        final_history.contains("4+5"),
        "the foreign entry must survive (it used to be clobbered): {final_history}"
    );
    assert!(
        final_history.contains("7-1"),
        "own last line: {final_history}"
    );
}

/// A binding another frontend saved while the REPL is open is visible to
/// the next line: the REPL reloads the shared session snapshot between
/// prompts (ADR-0010 amendment) instead of evaluating on its stale view.
#[test]
fn repl_sees_a_foreign_binding_between_prompts() {
    let dir = tempfile::tempdir().unwrap();
    let store_dir = dir.path().to_str().unwrap().to_string();
    let mut child = spawn_live_repl(&store_dir);
    let stdin = child.stdin.as_mut().unwrap();
    stdin.write_all(b"k = 10\n").unwrap();
    stdin.flush().unwrap();
    wait_for_history(
        &store_dir,
        |t| t.contains("k = 10"),
        "the REPL's assignment",
    );
    let foreign = epher_bin()
        .arg("w = 7")
        .env("EPHER_STORE_DIR", &store_dir)
        .output()
        .unwrap();
    assert!(foreign.status.success());
    wait_for_history(&store_dir, |t| t.contains("w = 7"), "the foreign binding");
    stdin.write_all(b"w + 1\n").unwrap();
    stdin.flush().unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("8"),
        "the foreign binding must be visible to the next line: {stdout}"
    );
}

#[test]
fn repl_graph_save_and_the_empty_diagnostic() {
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("repl.svg");
    let input = format!(
        "graph save {}\ngraph sin(x)\ngraph save {}\nquit\n",
        svg.display(),
        svg.display()
    );
    let (out, err) = repl_session(dir.path().to_str().unwrap(), &input);
    // saving before anything is plotted is a diagnostic on stderr
    assert!(err.contains("Nothing is plotted"), "stderr was: {err}");
    assert!(!out.contains("Nothing is plotted"), "stdout was: {out}");
    assert!(out.contains("saved"), "stdout was: {out}");
    assert!(svg.exists());
}

#[test]
fn graph3d_save_from_a_one_shot() {
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("saddle.svg");
    let input = format!("graph3d x ^ 2 - y ^ 2; graph3d save {}", svg.display());
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(input)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
    assert!(doc.contains("transform=\"translate("), "{doc}");
}

#[test]
fn graph3d_param_saves_from_a_one_shot() {
    // The CLI routes `graph3d param` exactly as the TUI and the web
    // frontend do (ADR-0054): a space curve, sampled over t, saved as
    // the same self-contained 3D SVG.
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("helix.svg");
    let input = format!(
        "graph3d param cos(t), sin(t), t / 6; graph3d save {}",
        svg.display()
    );
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(input)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
    // the curve itself is drawn as stroked polylines
    assert!(doc.contains("<polyline"), "{doc}");
}

// ===== The shared store across frontends (ADR-0010 amendment) =====

#[test]
fn one_shot_uses_the_shared_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    // session 1 (REPL): assign x, which sets ans too; both persist.
    repl_output(path, "x = 5\nquit\n");

    // one-shot sees the saved variables; the saved ans is shared too
    let out = epher_bin()
        .arg("ans")
        .env("EPHER_STORE_DIR", path)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "5");

    let out = epher_bin()
        .arg("x * 2")
        .env("EPHER_STORE_DIR", path)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "10");

    // the one-shot's own evaluation moved ans to 10, and the next
    // one-shot sees that shared value
    let out = epher_bin()
        .arg("ans")
        .env("EPHER_STORE_DIR", path)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "10");

    // the REPL picks up the shared ans too
    let out2 = repl_output(path, "ans + 1\nquit\n");
    assert!(out2.contains("= 11"), "stdout was: {out2}");
}

#[test]
fn one_shot_records_its_command_in_the_shared_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    let out = epher_bin()
        .arg("2 + 2")
        .env("EPHER_STORE_DIR", path)
        .output()
        .unwrap();
    assert!(out.status.success());

    // the record carries the answer in the session's spelling
    // (ADR-0097), even though stdout printed the bare `4`
    let raw = std::fs::read_to_string(dir.path().join("setting/history.json")).unwrap();
    assert!(
        raw.contains(r#"{"expr":"2 + 2","out":"= 4"}"#),
        "history was: {raw}"
    );
    assert!(dir.path().join("setting/session.json").exists());

    // a later REPL sees the entry in its history (it is display-only,
    // but the entries count as loaded)
    let out2 = repl_output(path, "quit\n");
    assert!(out2.contains("epher>"), "stdout was: {out2}");
}

#[test]
fn a_failing_one_shot_still_records_its_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    let out = epher_bin()
        .arg("1/0")
        .env("EPHER_STORE_DIR", path)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("error: division by zero"));

    // the failure joins the shared history in the REPL's spelling, so
    // the TUI and GUI recall it the same way they recall their own
    let raw = std::fs::read_to_string(dir.path().join("setting/history.json")).unwrap();
    assert!(
        raw.contains(r#"{"expr":"1/0","out":"error: division by zero"}"#),
        "history was: {raw}"
    );
}

#[test]
fn one_shot_records_the_last_answer_of_a_multi_statement_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    let out = epher_bin()
        .arg("x = 1; y = 2")
        .env("EPHER_STORE_DIR", path)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "1\n2");

    // one command, one entry, the last answer (what `ans` holds after
    // the run), the same contract the REPL applies to a one-line
    // multi-statement input
    let raw = std::fs::read_to_string(dir.path().join("setting/history.json")).unwrap();
    assert!(
        raw.contains(r#"{"expr":"x = 1; y = 2","out":"= 2"}"#),
        "history was: {raw}"
    );
}

#[test]
fn solar3d_save_from_a_one_shot() {
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("solar.svg");
    let input = format!("solar3d jd(2020, 7, 1); solar3d save {}", svg.display());
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(input)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.contains("<circle"), "{doc}");
    assert!(doc.contains("<title>Saturn</title>"), "{doc}");
}

// --- script files and `load` (ADR-0040) ---

#[test]
fn a_script_file_argument_runs_line_by_line() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("sine.es");
    // Line-at-a-time frontends evaluate one line per script line, so a
    // block comment closes on its own line here; multi-line block
    // comments parse wherever a whole script parses at once (one-shot
    // expression, the web entry, the core tests).
    std::fs::write(
        &script,
        "// a comment line\nx = 21\nx * 2 # answer\n/* one line */ 1 + 1\n",
    )
    .unwrap();
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(script.display().to_string())
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr was: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("= 42"), "out was: {text}");
    assert!(text.contains("= 2"), "out was: {text}");
}

#[test]
fn a_missing_path_names_the_file_instead_of_parse_errors() {
    // ADR-0058 amendment: a path-shaped argument that names no file
    // says so, evaluating the path as an expression only reports a
    // tokenizer error (the bug round where the documented installed
    // paths hit missing scripts showed exactly those). The path lives
    // under a tempdir so the test never depends on whether this
    // machine happens to have epher's scripts installed.
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("astronomy/moon/full-moons.epher");
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(&missing)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("no such script file"), "stderr was: {err}");
    assert!(err.contains("full-moons.epher"), "stderr was: {err}");
}

#[test]
fn dotted_typos_stay_parse_errors_not_missing_files() {
    // ADR-0040: `1.5.5` is a typo'd expression; a dot alone does not
    // make it a path, so it keeps its parse error.
    let dir = tempfile::tempdir().unwrap();
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg("1.5.5")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("parse error"), "stderr was: {err}");
}

#[test]
fn a_failing_script_line_exits_nonzero_but_continues() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("mixed.es");
    std::fs::write(&script, "1 + 1\nnosuchfn(1)\n2 + 2\n").unwrap();
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(script.display().to_string())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("= 2") && text.contains("= 4"),
        "out was: {text}"
    );
}

#[test]
fn a_bare_identifier_argument_stays_an_expression() {
    // a file named `x` sits in the directory, but `epher x` must still
    // evaluate the name `x` (the file rule needs a path-ish character)
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("x"), "not a script").unwrap();
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .current_dir(dir.path())
        .arg("x")
        .output()
        .unwrap();
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("not a script"),
        "the file was executed"
    );
}

/// A `load` publishes before the prompt returns (ADR-0010 amendment,
/// 2026-11-28): a second session, or any other frontend, finds the
/// script's assignments and lines in the store. They used to stay in the
/// first session's memory until its next line saved, and were then lost
/// to the reload at that boundary on a fresh profile.
#[test]
fn repl_load_publishes_before_the_next_line() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("setup.epher");
    std::fs::write(&script, "rate = 7\n").unwrap();
    let store_dir = dir.path().to_str().unwrap();
    let first = repl_output(store_dir, &format!("load {}\nquit\n", script.display()));
    assert!(first.contains("= 7"), "the script ran: {first}");
    // Nothing else was submitted, yet the store already holds the work.
    let second = repl_output(store_dir, "rate * 100\nquit\n");
    assert!(
        second.contains("= 700"),
        "the loaded assignment must be in the store: {second}"
    );
    let stored = std::fs::read_to_string(dir.path().join("setting/history.json")).unwrap();
    assert!(
        stored.contains("rate = 7"),
        "the script's lines are published too: {stored}"
    );
}

#[test]
fn repl_load_runs_a_script_file_and_save_script_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("triple.es");
    std::fs::write(&script, "n = 3\nn * 11\n").unwrap();
    let repl_input = format!(
        "load {}\nsave script triple\nload triple\n5\nquit\n",
        script.display()
    );
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .args(["repl"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write as _;
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(repl_input.as_bytes())?;
            child.wait_with_output()
        })
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    // the file's results print as they run...
    assert!(text.contains("= 33"), "out was: {text}");
    // ...and the store-saved script loads by name in the same session
    assert_eq!(text.matches("= 33").count(), 2, "loaded twice: {text}");
}

#[test]
fn script_files_whole_parse_spanning_block_comments() {
    // A script file is a whole program (ADR-0040): a block comment may
    // span lines, exactly as in the one-shot and web-paste paths, and
    // the transcript keeps the piped mode's `=` voice.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("spanning.epher");
    std::fs::write(
        &file,
        "/* a banner that spans\n   several lines; even with ; and\n   // looking text\n   ========== */\nconst n = 6 // trailing\n// ---- results ----\n/* a short note\n   two lines */\nprint(\"n squared:\", n ^ 2)\n",
    )
    .unwrap();
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stderr.is_empty());
    // ADR-0080: the `const n = 6` knob defines a constant and prints
    // nothing; only the labeled result reaches the transcript.
    assert_eq!(String::from_utf8_lossy(&out.stdout), "= n squared: 36\n");
}

#[test]
fn script_files_report_unterminated_block_comments() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("open.epher");
    std::fs::write(&file, "/* never closed\nconst n = 1\n").unwrap();
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unterminated block comment"), "stderr: {err}");
}

#[test]
fn piped_mode_still_takes_the_line_model() {
    // Piped input is a stream of lines (ADR-0040): a block comment that
    // spans lines never closes there, the error prints, and evaluation
    // continues with the next line (the line model keeps going).
    let dir = tempfile::tempdir().unwrap();
    let script = "/* spans\nlines */\n1 + 1\n";
    let out = epher_bin()
        .env("EPHER_STORE_DIR", dir.path())
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    out.stdin
        .as_ref()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let out = out.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unterminated block comment"), "stderr: {err}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "= 2\n");
}

#[test]
fn repl_load_runs_whole_files_with_spanning_comments() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("loaded.epher");
    std::fs::write(
        &file,
        "/* a header\n   that spans */\nconst n = 21\nprint(\"double:\", 2 * n)\n",
    )
    .unwrap();
    let input = format!("load {}\nquit\n", file.display());
    let (stdout, stderr) = repl_session(dir.path().to_str().unwrap(), &input);
    assert!(stderr.is_empty(), "stderr: {stderr}");
    // ADR-0080: the loaded constant prints nothing; the result does.
    assert!(!stdout.contains("= 21\n"), "out was: {stdout}");
    assert!(stdout.contains("= double: 42"), "out was: {stdout}");
}
