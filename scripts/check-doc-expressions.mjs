// Check every expression in the three documentation surfaces against
// the engine: the user guide (site/guide/en.md), the examples page
// (site/examples.html), and the language reference (site/reference.md).
//
// check-guide.mjs covers the guide's transcript pairs; this checker
// covers everything the docs present as an expression, including what
// check-guide skips:
//
// - guide: all 190 `epher` blocks. Transcript pairs compare
//   word-for-word (the guide is a running narrative, so a block that
//   fails alone with an unknown name runs again after its section's
//   clean blocks, one paste); documented-error pairs must fail with
//   the documented message; graph/pane blocks must exit 0.
// - guide locale parity: every translation's `epher` blocks must be
//   byte-identical to English (ADR-0007), so testing en tests all.
// - examples page: every `language-epher` snippet must run clean, and
//   the page's `epher>` REPL transcripts are piped through one live
//   session (consecutive blocks chain, the `ans` sequence) comparing
//   every `= ` answer.
// - reference: fenced pairs compare; §9 constant values and §11.2 SI
//   factors are numeric claims verified against the engine; §11.1
//   prefixes and unit spellings must parse as quantities; every 10.x
//   signature span is probed (`name(1, ...)` — an unknown name or an
//   arity mismatch fails, a type/domain error on the numeric
//   placeholder proves the builtin exists at that arity); spans the
//   reference documents as errors must fail with the documented
//   message; prose value claims (`5 km in mile` answers
//   `3.10685596119 mile`) compare.
//
// Spans that are not expressions at all (EBNF, error-message shapes,
// frontend commands, grammar sketches, prose math) are classified
// explicitly below; REVIEWED_PROSE is the auditable skip list. A span
// that fails and matches none of the classes lands in TRIAGE: classify
// it (or fix the drift it found) before trusting a run.
//
//   node scripts/check-doc-expressions.mjs            # report
//   node scripts/check-doc-expressions.mjs --strict   # fail on FAIL or TRIAGE
//   node scripts/check-doc-expressions.mjs --stage=guide|examples|reference
//
// Found the six stale astronomy rows this way (fixed in 2c47792) and
// the one-shot `table` gap (#441).
import { readFileSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";

const ROOT = resolve(join(dirname(fileURLToPath(import.meta.url)), ".."));
const CLI = process.env.EPHER_CLI || join(ROOT, "target", "debug", "epher-cli");
const args = process.argv.slice(2);
const strict = args.includes("--strict");
const only = (args.find((a) => a.startsWith("--stage=")) || "").split("=")[1];

// --- engine plumbing -------------------------------------------------------

let storeCounter = 0;
function freshStore() {
  const dir = join(tmpdir(), `epher-doc-${process.pid}-${storeCounter++}`);
  mkdirSync(dir, { recursive: true });
  return dir;
}

/** Run `source` as one paste (single argv, like `epher "src"`) in a
 *  fresh store. Script-FILE mode would isolate definitions (share
 *  semantics); a paste keeps the guide's narrative semantics.
 *
 *  Two argv-mode artifacts fall back to file (line-oriented) mode,
 *  which is what the REPL, piped stdin, and `epher script.epher` run:
 *  - a source starting with `/` looks like a path (`// comment`),
 *  - the one-shot splitter knows the `graph`/`graph3d`/`solar3d`
 *    command prefixes but not `table` before #441 (kept so the
 *    checker runs against older checkouts too). */
function paste(source, opts = {}) {
  const store = freshStore();
  try {
    const r = spawnSync(CLI, [source], {
      env: { ...process.env, EPHER_STORE_DIR: store, LANG: "C", LC_ALL: "C" },
      encoding: "utf8",
    });
    const oneShot = { out: (r.stdout || "").replace(/\n$/, ""), err: (r.stderr || "").trim(), code: r.status };
    const looksPathy = /^(\/|\\|\.\/|\.\.)/.test(source);
    const commandPrefixGap = /^\s*table\b/m.test(source) &&
      /parse error/.test(oneShot.err);
    if (opts.fileFallback && oneShot.code !== 0 && (looksPathy || commandPrefixGap)) {
      const file = join(store, "block.epher");
      writeFileSync(file, source + "\n");
      const f = spawnSync(CLI, [file], {
        env: { ...process.env, EPHER_STORE_DIR: store, LANG: "C", LC_ALL: "C" },
        encoding: "utf8",
      });
      if (f.status === 0)
        return { out: (f.stdout || "").replace(/\n$/, ""), err: (f.stderr || "").trim(), code: 0, viaFile: true };
    }
    return oneShot;
  } finally {
    rmSync(store, { recursive: true, force: true });
  }
}

function runFresh(source) {
  return paste(source, { fileFallback: true });
}

/** Strip the CLI's answer voice for transcript comparison. */
function stripVoice(out) {
  return out.split("\n").map((l) => (l.startsWith("= ") ? l.slice(2) : l)).join("\n");
}

// --- extraction ------------------------------------------------------------

/** Fenced code blocks with line numbers, language, nearest heading. */
function blocks(md, file) {
  const out = [];
  const lines = md.split("\n");
  let i = 0;
  let heading = "";
  while (i < lines.length) {
    const h = /^#{1,3} /.exec(lines[i]);
    if (h) heading = lines[i].replace(/^#+ /, "");
    const m = /^```(\w*)\s*$/.exec(lines[i]);
    if (!m) { i += 1; continue; }
    const lang = m[1] || "(bare)";
    const start = i + 1;
    i += 1;
    while (i < lines.length && !/^```\s*$/.test(lines[i])) i += 1;
    out.push({ lang, body: lines.slice(start, i).join("\n"), line: start + 1, heading, file });
    i += 1;
  }
  return out;
}

/** Inline `code` spans outside fences, with line + nearest heading. */
function inlineSpans(md, file) {
  const out = [];
  const lines = md.split("\n");
  let heading = "";
  let inFence = false;
  for (let i = 0; i < lines.length; i++) {
    if (/^```/.test(lines[i])) { inFence = !inFence; continue; }
    if (inFence) continue;
    const h = /^#{1,3} /.exec(lines[i]);
    if (h) heading = lines[i].replace(/^#+ /, "");
    const re = /`([^`]+)`/g;
    let m;
    while ((m = re.exec(lines[i]))) out.push({ span: m[1], line: i + 1, heading, file });
  }
  return out;
}

/** The examples page's highlighted snippets, tags and entities stripped. */
function examplesFromHtml(html) {
  const ents = { "&quot;": '"', "&lt;": "<", "&gt;": ">", "&amp;": "&", "&#39;": "'", "&apos;": "'" };
  const re = /<pre tabindex="0"><code class="language-epher">([\s\S]*?)<\/code><\/pre>/g;
  const found = [];
  let m;
  while ((m = re.exec(html))) {
    let code = m[1].replace(/<[^>]+>/g, "");
    for (const [k, v] of Object.entries(ents)) code = code.split(k).join(v);
    found.push({ body: code.replace(/^\n+|\n+$/g, ""), line: html.slice(0, m.index).split("\n").length });
  }
  return found;
}

// --- reporting -------------------------------------------------------------

const results = [];
function record(stage, id, status, detail = "") {
  results.push({ stage, id, status, detail });
  const mark = { pass: "ok  ", fail: "FAIL", skip: "skip", triage: "TRIAGE" }[status];
  if (status !== "pass") console.log(`[${mark}] ${stage} ${id}${detail ? " — " + detail : ""}`);
}

// ===========================================================================
// STAGE 1: the user guide
// ===========================================================================
function stageGuide() {
  const md = readFileSync(join(ROOT, "site/guide/en.md"), "utf8");
  const fences = blocks(md, "site/guide/en.md");
  const bs = fences.filter((b) => b.lang === "epher");

  // Locale parity (ADR-0007): the code is never localized, so every
  // translation must carry en's blocks byte for byte.
  const LOCALES = ["zh-CN", "hi", "es", "fr", "ar", "de", "pt"];
  const enBodies = bs.map((b) => b.body);
  for (const loc of LOCALES) {
    const lmd = readFileSync(join(ROOT, "site/guide", `${loc}.md`), "utf8");
    const lb = blocks(lmd, `site/guide/${loc}.md`).filter((b) => b.lang === "epher").map((b) => b.body);
    const id = `guide/${loc}.md parity`;
    if (lb.length !== enBodies.length) {
      record("guide", id, "fail", `${lb.length} blocks vs en's ${enBodies.length}`);
      continue;
    }
    const diffs = [];
    for (let i = 0; i < enBodies.length; i++) if (enBodies[i] !== lb[i]) diffs.push(i);
    if (diffs.length) record("guide", id, "fail", `block(s) ${diffs.slice(0, 5).join(",")} differ from en`);
    else record("guide", id, "pass");
  }

  const GRAPHISH = /^\s*(graph|graph3d|solar3d|table)\b/m;

  // Narrative chaining: the guide defines names in one block and uses
  // them in later blocks. Blocks that run clean alone join the section
  // context; a block that fails alone with an unknown name runs again
  // after the context (one paste, whole section so far).
  let section = "";
  let buffer = [];

  for (const b of bs) {
    const id = `guide/en.md:${b.line}`;
    if (b.heading !== section) { section = b.heading; buffer = []; }

    const fi = fences.findIndex((f) => f.lang === "epher" && f.line === b.line);
    const nxt = fences[fi + 1];
    const isErrPair = nxt && nxt.lang === "text" && /^\s*(error|warning):/.test(nxt.body);
    const pairedText = nxt && nxt.lang === "text" && !isErrPair &&
      !/^\s*\|/.test(nxt.body) && !/^\s*[├┌└│─+]/.test(nxt.body) && nxt.body.trim() !== ""
      ? nxt.body : null;

    if (/^epher>/.test(b.body.trim())) {
      record("guide", id, "skip", "REPL transcript");
      continue;
    }

    const alone = paste(b.body, { fileFallback: true });
    let result = alone;
    let chained = false;
    const needsContext = alone.code !== 0 && /unknown name/.test(alone.err + alone.out);
    if ((needsContext || isErrPair) && buffer.length) {
      result = paste(buffer.join("\n") + "\n" + b.body, { fileFallback: true });
      chained = true;
    }
    const failure = result.code !== 0 ? (result.err || result.out) : null;

    if (isErrPair) {
      const wantErr = nxt.body.split("\n")[0].trim();
      if (result.code === 0) record("guide", id, "fail", `expected error ${JSON.stringify(wantErr)}, exited 0${chained ? " (even chained)" : ""}`);
      else if (!(failure || "").includes(wantErr.replace(/^error: /, "")))
        record("guide", id, "fail", `error mismatch: want ${JSON.stringify(wantErr)}, got ${JSON.stringify(failure)}`);
      else record("guide", id, "pass");
      continue;
    }

    if (result.code !== 0) {
      record("guide", id, "fail", `block failed${chained ? " (even with section context)" : ""}: ${(failure || "").split("\n")[0]}`);
      continue;
    }

    if (GRAPHISH.test(b.body)) {
      // The text block describes the result pane, not the transcript.
      record("guide", id, "pass", "graph/pane block");
      buffer.push(b.body);
      continue;
    }

    if (pairedText !== null) {
      const gotText = stripVoice(result.out);
      const gotLines = chained
        ? gotText.split("\n").slice(-pairedText.split("\n").length).join("\n")
        : gotText;
      if (gotLines !== pairedText)
        record("guide", id, "fail", `transcript mismatch${chained ? " (chained)" : ""}:\n    want ${JSON.stringify(pairedText)}\n    got  ${JSON.stringify(gotLines)}`);
      else record("guide", id, "pass");
    } else {
      record("guide", id, "pass");
    }
    if (result.code === 0) buffer.push(b.body);
  }
}

// ===========================================================================
// STAGE 2: the examples page
// ===========================================================================
function stageExamples() {
  const html = readFileSync(join(ROOT, "site/examples.html"), "utf8");
  const found = examplesFromHtml(html);

  // Plain snippets run fresh; CONSECUTIVE REPL blocks form one chain
  // (the page's ans sequence spans four <pre> blocks), flushed through
  // a single stdin-piped session in document order.
  let replChain = null; // { id, inputs, wants }
  const flushRepl = () => {
    if (!replChain) return;
    const { id, inputs, wants } = replChain;
    const store = freshStore();
    const r = spawnSync(CLI, ["-"], {
      env: { ...process.env, EPHER_STORE_DIR: store, LANG: "C", LC_ALL: "C" },
      encoding: "utf8",
      input: inputs.join("\n") + "\n",
    });
    rmSync(store, { recursive: true, force: true });
    const gotLines = (r.stdout || "").split("\n").filter((l) => l.startsWith("= ")).map((l) => l.slice(2));
    let ok = r.status === 0;
    const problems = [];
    wants.forEach(({ input, want }, i) => {
      const got = gotLines[i];
      if (got !== want) {
        ok = false;
        problems.push(`${JSON.stringify(input)}: want ${JSON.stringify(want)}, got ${JSON.stringify(got)}`);
      }
    });
    if (!ok) record("examples", id, "fail", problems.join("; ") || `exit ${r.status}: ${(r.stderr || "").trim()}`);
    else record("examples", id, "pass", `${wants.length} REPL steps`);
    replChain = null;
  };

  for (const b of found) {
    const id = `examples.html:${b.line}`;
    if (/^epher>/m.test(b.body)) {
      const inputs = [];
      const wants = [];
      for (const l of b.body.split("\n")) {
        if (l.startsWith("epher> ")) inputs.push(l.slice(7));
        else if (/^= /.test(l)) wants.push({ input: inputs[inputs.length - 1], want: l.slice(2) });
      }
      if (!replChain) replChain = { id, inputs: [], wants: [] };
      replChain.inputs.push(...inputs);
      replChain.wants.push(...wants);
      continue;
    }
    flushRepl();
    const got = runFresh(b.body);
    if (got.code !== 0) record("examples", id, "fail", `snippet failed: ${got.err}`);
    else if (got.err) record("examples", id, "fail", `snippet wrote to stderr: ${got.err}`);
    else record("examples", id, "pass");
  }
  flushRepl();
}

// ===========================================================================
// STAGE 3: the language reference
// ===========================================================================

/** Probe `name(args…)` with numeric placeholders. The error message
 *  tells existence and arity apart: an unknown name is a missing
 *  builtin, and a count complaint whose accepted counts exclude the
 *  documented arity is drift. True arity complaints name their
 *  accepted counts ("expects 1 number", "takes 0 or 1 arguments",
 *  "expects (jd, lat, lon)"); type complaints ("expects a string, got
 *  1 argument(s)") name none -- the tail's number is what the caller
 *  sent. A type/domain rejection proves the builtin exists at that
 *  arity. */
function acceptedCounts(msg) {
  for (const kw of ["expects ", "takes "]) {
    let from = 0;
    for (;;) {
      const at = msg.indexOf(kw, from);
      if (at === -1) break;
      const counts = countsAfter(msg.slice(at + kw.length));
      if (counts) return counts;
      from = at + kw.length;
    }
  }
  return null;
}

function countsAfter(rest) {
  if (rest.startsWith("(")) {
    // "expects (jd, lat, lon)": the shape names its count
    const close = rest.indexOf(")");
    if (close === -1) return null;
    const inner = rest.slice(1, close);
    if (!inner.trim() || !/^[a-z_, ]+$/.test(inner)) return null;
    return [inner.split(",").filter((s) => s.trim()).length];
  }
  if (rest.startsWith("no arguments or two")) return [0, 2];
  const m = /^\d+/.exec(rest);
  if (!m) return null; // "a string", "a data list": types
  const first = Number(m[0]);
  const tail = rest.slice(m[0].length).replace(/^ /, "");
  if (tail.startsWith(",")) return null; // "bits expects 8, 16, 32, or 64": values
  const or = /^or (\d+)/.exec(tail);
  if (or) return [first, Number(or[1])];
  return [first];
}

function probeCall(name, argCount) {
  const call = argCount === 0 ? `${name}()` : `${name}(${Array(argCount).fill("1").join(", ")})`;
  const got = runFresh(call);
  if (got.code === 0) return { ok: true, msg: `probe ${call} evaluated` };
  const msg = got.err.split("\n")[0];
  if (/unknown name/.test(msg)) return { ok: false, msg: `probe ${call} -> ${msg}` };
  const accepted = acceptedCounts(msg);
  if (accepted && !accepted.includes(argCount))
    return { ok: false, msg: `arity drift: probe ${call} -> ${msg} (engine accepts ${JSON.stringify(accepted)})` };
  return { ok: true, msg: `signature ok (placeholder rejected by type/domain: ${msg.slice(0, 60)})` };
}

function stageReference() {
  const md = readFileSync(join(ROOT, "site/reference.md"), "utf8");
  const lines = md.split("\n");

  // -- fenced pairs --
  const bs = blocks(md, "site/reference.md");
  for (let i = 0; i < bs.length; i++) {
    const b = bs[i];
    const id = `reference.md:${b.line}`;
    if (b.lang === "epher") {
      const nxt = bs[i + 1];
      const got = runFresh(b.body);
      const gotText = stripVoice(got.out);
      if (!nxt || nxt.lang !== "text") record("reference", id, "fail", "epher fence without text pair");
      else if (got.code !== 0) record("reference", id, "fail", `errored: ${got.err}`);
      else if (gotText !== nxt.body) record("reference", id, "fail", `mismatch:\n    want ${JSON.stringify(nxt.body)}\n    got  ${JSON.stringify(gotText)}`);
      else record("reference", id, "pass");
    } else if (b.lang === "(bare)" && /^const tax/.test(b.body)) {
      const got = runFresh(b.body);
      if (got.code !== 0) record("reference", id, "fail", `share example errored: ${got.err}`);
      else record("reference", id, "pass");
    }
  }

  // -- inline spans --
  const spans = inlineSpans(md, "site/reference.md");

  // Sections whose spans are not expressions
  const isEBNF = (s) => /^15\./.test(s.heading);
  const isErrors = (s) => /^13\./.test(s.heading);
  const isCommands = (s) => /^16\./.test(s.heading);
  // heading grammar sketches: the section title itself carried the span
  const inHeading = new Set();
  for (const l of lines) {
    const h = /^#{2,4} .*`([^`]+)`/.exec(l);
    if (h) inHeading.add(h[1]);
  }

  const seen = new Set();
  // Spans reviewed by hand 2026-12-23: prose math, meta-variable
  // illustrations, parameter names, and other non-expressions. Kept
  // explicit so the classification is auditable; a span that appears
  // here but should run is a bug in this list, not in the docs.
  const REVIEWED_PROSE = new Set([
    "code", "text", "epher", "epher-core", "if", "else", "break", "while", "for", "solve", "return",
    "const", "def", "share", "save", "reset", "not", "and", "or", "xor", "in", "true", "false",
    "end", "do", "then", "to", "step", "quit", "exit", "language", "graph expr", "expr", "ans",
    "_", "it", "log10", "x2", "z", "n", "s", "L", "d", "b", "m", "r", "w", "q", "t", "mu", "lon",
    "base", "sep", "sub", "old", "at", "cond", "stmt", "x", "y",
    "{a, b, c}", "[[row], [row]]", "d[2] ^ 2", "not x > 3", "not (x > 3)", "if c then a else b",
    "n!", "x%", "x / 100", "expr[k]", "m[2]", "+ - * /", "constant already defined",
    "cannot define constant x: the name is already a variable", "unknown name",
    "x = -3, x = 3", ".epher", "const i = …", "that name is the quaternion unit",
    "save name", "h/tau = 1.0545718176461565e-34", "min(x…)", "max(x…)", "(x, y)", "n/d",
    "print(v…)", "|n| < 2^53", "1..3", "x, mu, sigma", "anova(G1, G2, …)", "F = …, p = …",
    "substr(s, start[, len])", "{rows, cols}", "[0, 1)", "[a, b)", "[a, b]", "p*r*t",
    "p(1+r)^n − p", "jd(y, m, d[, hr])", "mjd(y, m, d[, hr])", "{y, m, d}", "{h, min, s}",
    "YYYY-MM-DDTHH:MM:SS", "M", "set(…)", "transit(…)", "saty(…)", "satz(…)", "w + xi + yj + zk",
    "{x, y, z}", ">= 0", "q v q^-1", "0..2pi", "-q", "q == 3", "q * {1, 0, 0}", "x in unit",
    "x -> unit", "a+bi", "= expr", "do … end", " unless the definition is the same; a ",
    "start to end", "step s", "{names} =", "return expr", "if cond then stmt",
    "\\|", "cannot assign to i: that name is the imaginary unit",
    "0+1i (the imaginary unit)", "j (the quaternion unit)", "k (the quaternion unit)",
    "sqrt(a^2 + b^2)", "2pi - t", "rad expects 1 number, got 1 argument(s)",
  ]);
  // Documented tokenizer/evaluator rejects: the span must FAIL, with
  // the message the reference documents.
  const EXPECT_ERROR = [
    [/^2e$/, /parse error/],
    [/^2eggs$/, /parse error/],
    [/^0b$/, /expected digits after 0b/],
    [/^0o$/, /expected digits after 0o/],
    [/^0x$/, /expected digits after 0x/],
    [/^4it$/, /parse error/],
    [/^1 < 2 < 3$/, /parse error/],
    [/^\(1 < 2\) < 3$/, /cannot compare/],
    [/^i = 5$/, /cannot assign to i: that name is the imaginary unit/],
  ];
  // Prose value claims with a documented answer. `60 mile/hr` displays
  // in its own unit (the display unit sticks), so its claim about what
  // is STORED is checked through conversion.
  const EXPECT_OUTPUT = [
    [/^5 km in mile$/, "3.10685596119 mile"],
    [/^2 m \+ 30 cm$/, "2.3 m"],
  ];
  const EXPECT_STORED = [
    ["60 mile/hr", "60 mile/hr in m/s", "26.8224 m/s"],
  ];

  for (const s of spans) {
    const id = `reference.md:${s.line} \`${s.span.slice(0, 50)}\``;
    if (isEBNF(s)) { record("reference", id, "skip", "EBNF"); continue; }
    if (isErrors(s)) { record("reference", id, "skip", "error-message shape"); continue; }
    if (isCommands(s)) { record("reference", id, "skip", "frontend command"); continue; }
    if (inHeading.has(s.span)) { record("reference", id, "skip", "heading grammar sketch"); continue; }
    if (seen.has(s.span)) continue; // report each distinct span once
    seen.add(s.span);

    const span = s.span;

    const expectErr = EXPECT_ERROR.find(([re]) => re.test(span));
    if (expectErr) {
      const got = runFresh(span);
      if (got.code === 0) record("reference", id, "fail", `documented reject ran clean: ${span}`);
      else if (!expectErr[1].test(got.err)) record("reference", id, "fail", `documented reject message drifted: want /${expectErr[1].source}/, got ${JSON.stringify(got.err)}`);
      else record("reference", id, "pass", "documented error verified");
      continue;
    }

    if (/…/.test(span) || REVIEWED_PROSE.has(span)) { record("reference", id, "skip", "prose/meta (reviewed)"); continue; }
    if (/^[-+*/^%<>!=&|~]+[-+*/^%<>!=&|~\s]*$/.test(span)) { record("reference", id, "skip", "operator symbol"); continue; }
    if (/^\\[ntr"\\]$/.test(span)) { record("reference", id, "skip", "string escape (§3.2 fence covers)"); continue; }

    const expectOut = EXPECT_OUTPUT.find(([re]) => re.test(span));
    if (expectOut) {
      const got = runFresh(span);
      const gotText = stripVoice(got.out);
      if (got.code !== 0 || gotText !== expectOut[1])
        record("reference", id, "fail", `documented answer drifted: want ${JSON.stringify(expectOut[1])}, got ${JSON.stringify(got.code === 0 ? gotText : got.err.split("\n")[0])}`);
      else record("reference", id, "pass", "documented answer verified");
      continue;
    }
    const stored = EXPECT_STORED.find(([sp]) => sp === span);
    if (stored) {
      const got = runFresh(stored[1]);
      const gotText = stripVoice(got.out);
      if (got.code !== 0 || gotText !== stored[2])
        record("reference", id, "fail", `documented stored value drifted: ${stored[1]} want ${JSON.stringify(stored[2])}, got ${JSON.stringify(got.code === 0 ? gotText : got.err.split("\n")[0])}`);
      else record("reference", id, "pass", "documented stored value verified");
      continue;
    }
    // a bare dimension spelling (`m/s^2`): run it as a quantity
    if (/^[a-zA-Z]+(\^[0-9]+)?(\/[a-zA-Z]+(\^[0-9]+)?)+$/.test(span)) {
      const got = runFresh(`1 ${span}`);
      if (got.code !== 0) record("reference", id, "fail", `dimension spelling failed: 1 ${span} -> ${got.err.split("\n")[0]}`);
      else record("reference", id, "pass", "dimension spelling verified");
      continue;
    }

    // pure name: a constant (or session value) evaluates; anything
    // else is a prose name and cannot be an expression by definition.
    if (/^[A-Za-z_µ][A-Za-z0-9_]*$/.test(span)) {
      const got = runFresh(span);
      if (got.code === 0) record("reference", id, "pass");
      else if (/unknown name/.test(got.err)) record("reference", id, "skip", "prose name (evaluates to unknown)");
      else record("reference", id, "fail", `name failed unexpectedly: ${got.err.split("\n")[0]}`);
      continue;
    }

    // signature shape: name( args… ) where every arg is a plain lowercase-ish name
    const sig = /^([A-Za-z_][A-Za-z0-9_]*)\s*\(\s*([^()]*?)\s*\)$/.exec(span);
    if (sig && sig[2].split(",").every((a) => /^\s*[A-Za-z_][A-Za-z0-9_]*\s*$/.test(a) || a.trim() === "")) {
      const argCount = sig[2].trim() === "" ? 0 : sig[2].split(",").length;
      const probe = probeCall(sig[1], argCount);
      if (!probe.ok) record("reference", id, "fail", probe.msg);
      else record("reference", id, "pass", probe.msg);
      continue;
    }

    // everything else: try to run it
    const got = runFresh(span);
    if (got.code === 0) record("reference", id, "pass");
    else record("reference", id, "triage", `error: ${got.err.split("\n")[0]}`);
  }

  // -- §9 constants: the Value column is a testable claim --
  verifyConstantValues(lines);

  // -- §11.2 units: the SI-factor column is a testable claim --
  verifyUnitFactors(lines);

  // -- §11.1 prefixes: every prefix × base unit m parses --
  const prefSec = lines.findIndex((l) => l.startsWith("### 11.1"));
  const prefixLine = lines.slice(prefSec, prefSec + 8).join(" ");
  const prefixes = ["da", "h", "k", "M", "G", "T", "P", "E", "Z", "Y", "d", "c", "m", "µ", "u", "n", "p", "f", "a", "z", "y"];
  for (const p of prefixes) {
    if (!prefixLine.includes(`\`${p}\``)) continue;
    const id = `reference.md prefix \`${p}\`m`;
    const got = runFresh(`1 ${p}m`);
    if (got.code !== 0) record("reference", id, "fail", `prefix failed: ${got.err.split("\n")[0]}`);
    else record("reference", id, "pass");
  }

  // -- §11.2: every unit spelling parses as a quantity --
  const unitSec = lines.findIndex((l) => l.startsWith("### 11.2"));
  const rowRe = /^\|\s*`([^`]+)`\s*\|/;
  for (let i = unitSec; i < lines.length; i++) {
    if (/^## /.test(lines[i]) && i > unitSec) break;
    const m = rowRe.exec(lines[i]);
    if (!m) continue;
    for (const sym of m[1].split(",").map((x) => x.trim())) {
      const id = `reference.md:${i + 1} unit \`${sym}\``;
      const got = runFresh(`1 ${sym}`);
      if (got.code !== 0) record("reference", id, "fail", `unit failed: ${got.err.split("\n")[0]}`);
      else record("reference", id, "pass");
    }
  }
}

/** §9: every constant's documented value matches the engine. */
function verifyConstantValues(lines) {
  const sec = lines.findIndex((l) => l === "## 9. Built-in constants");
  const end = lines.findIndex((l) => l === "## 10. Built-in functions");
  for (let i = sec; i < end; i++) {
    const m = /^\|\s*`([A-Za-z_][A-Za-z0-9_]*)`\s*\|\s*`([^`]*)`\s*\|/.exec(lines[i]);
    if (!m) continue;
    const [, name, cell] = m;
    const id = `reference.md:${i + 1} value of \`${name}\``;
    let check = null;
    if (/^h\/tau/.test(cell)) {
      // reduced Planck constant: a relation, not a literal
      check = `abs(${name} - h/tau) < 1e-50`;
    } else if (/^j\b|^k\b/.test(cell) && /quaternion/.test(cell)) {
      check = null; // reserved unit; the bare-name test covers existence
    } else if (/^0\+1i/.test(cell)) {
      check = `re(${name}) == 0 and im(${name}) == 1`; // the engine has no complex ==
    } else {
      const num = cell.split(" ")[0]; // `0+1i (the imaginary unit)` etc.
      if (/^[0-9.eE+-]+$/.test(num) || /^[0-9]+\+[0-9]+i$/.test(num))
        check = `${name} == ${num}`;
    }
    if (!check) continue;
    const got = runFresh(check);
    if (got.code !== 0 || stripVoice(got.out) !== "true")
      record("reference", id, "fail", `value claim failed: ${check} -> ${got.code === 0 ? stripVoice(got.out) : got.err.split("\n")[0]}`);
    else record("reference", id, "pass");
  }
}

/** §11.2: every documented SI factor matches the engine, via conversion
 *  to a factor-1 unit of the same dimension. */
function verifyUnitFactors(lines) {
  const sec = lines.findIndex((l) => l === "### 11.2 Base and derived units");
  // dimension cell -> a factor-1 target unit to convert into
  const BASE = {
    "time": "s", "length": "m", "mass": "kg", "angle (dimensionless)": "rad",
    "m³": "m^3", "m/s": "m/s", "kg/s²": "kg/s^2", "m²": "m^2",
  };
  for (let i = sec; i < lines.length; i++) {
    if (/^## /.test(lines[i]) && i > sec) break;
    const m = /^\|\s*`([^`]+)`\s*\|\s*([^|]+)\|/.exec(lines[i]);
    if (!m) continue;
    const syms = m[1].split(",").map((x) => x.trim());
    const factor = m[2].trim();
    const dim = (lines[i].split("|")[2] || "").trim();
    let expected = null; // null: factor-1 row, existence check only
    let check = null;
    if (/^pi\//.test(factor)) {
      expected = factor; // symbolic: let the engine compare expressions
      check = syms.map((s) => `abs(1 ${s} in ${BASE[dim] || "rad"} - (${factor})) < 1e-15`).join(" and ");
    } else if (/^[0-9.eE+-]+$/.test(factor) && parseFloat(factor) !== 1 && BASE[dim]) {
      expected = factor;
      check = syms.map((s) => `abs((1 ${s} in ${BASE[dim]}) - ${factor}) <= abs(${factor}) * 1e-12`).join(" and ");
    }
    if (!check) continue;
    const id = `reference.md:${i + 1} factor of \`${syms[0]}\``;
    const got = runFresh(check);
    if (got.code !== 0 || stripVoice(got.out) !== "true")
      record("reference", id, "fail", `factor claim failed: ${check} -> ${got.code === 0 ? stripVoice(got.out) : got.err.split("\n")[0]}`);
    else record("reference", id, "pass", `SI factor ${expected} verified`);
  }
}

// ===========================================================================

function printSummary() {
  const counts = {};
  for (const r of results) {
    counts[r.stage] = counts[r.stage] || { pass: 0, fail: 0, skip: 0, triage: 0 };
    counts[r.stage][r.status] += 1;
  }
  console.log("\n=== summary ===");
  let bad = 0;
  for (const [stage, c] of Object.entries(counts)) {
    console.log(`${stage}: ${c.pass} pass, ${c.fail} FAIL, ${c.triage} triage, ${c.skip} skip`);
    bad += c.fail + (strict ? c.triage : 0);
  }
  if (bad > 0 && strict) {
    console.log(`strict: ${bad} problem(s)`);
    process.exit(1);
  }
}

if (!only || only === "guide") stageGuide();
if (!only || only === "examples") stageExamples();
if (!only || only === "reference") stageReference();
printSummary();
