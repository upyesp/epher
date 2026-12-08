// The artifact check (ADR-0100, ticket #358): load the built wasm and the
// glue wasm-bindgen generated for it, prove what the artifact may import,
// and run the fixture notes the Rust tests already pin.
//
// Plain Node, no dependencies, and no Rust toolchain: the artifact is read
// from crates/hosted/pkg, so this runs on any machine the built package was
// copied to, including the Obsidian plugin's review sandbox.
//
//   node crates/hosted/tests/node-smoke.mjs
//
// The wasm is compiled here and handed to the glue's explicit initSync,
// exactly as the plugin hands it the bytes it inlined as gzip and base64
// (ADR-0100): no fetch, no CommonJS, no browser global. A failure means the
// wasm, the glue or the fixtures moved without the others.

import { readFileSync, readdirSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const CRATE = dirname(dirname(fileURLToPath(import.meta.url)));
const PKG = join(CRATE, "pkg");
const FIXTURES = join(CRATE, "fixtures");
const ARTIFACT = "epher_hosted";
const BUILD = "scripts/build-hosted-wasm.sh";

let failures = 0;

function fail(message) {
  failures += 1;
  console.error(`FAIL ${message}`);
}

function check(condition, message) {
  if (!condition) fail(message);
  return condition;
}

/** The crate's package version, read from its manifest without a TOML
 *  parser: the `[package]` table's first `version = "..."` line. */
function manifestVersion() {
  const manifest = readFileSync(join(CRATE, "Cargo.toml"), "utf8");
  const table = manifest.split(/^\[/m).find((part) => part.startsWith("package]"));
  const match = table?.match(/^version = "([^"]+)"$/m);
  if (!match) throw new Error("crates/hosted/Cargo.toml carries no [package] version");
  return match[1];
}

/** The train version, which the plugin mirrors and `scripts/train` keeps
 *  equal to every manifest. */
function trainVersion() {
  return readFileSync(join(CRATE, "..", "..", "VERSION"), "utf8").trim();
}

// The only namespaces a hosted Extension may import from. wasm-bindgen
// 0.2.127 names its JS imports after the glue module itself for
// `--target web`; the two placeholder namespaces are the externref form and
// still appear when that transform is on. Anything else is a dependency the
// engine must not have: WASI, threads, `env`, or a stray C library.
const WBINDGEN_MODULES = new Set([
  `./${ARTIFACT}_bg.js`,
  "__wbindgen_placeholder__",
  "__wbindgen_externref_xform__",
]);

/** Check every import the wasm asks for and return its namespaces. */
function inspectImports(module) {
  const imports = WebAssembly.Module.imports(module);
  for (const { module: namespace, name, kind } of imports) {
    const label = `${namespace}.${name}`;
    if (kind !== "function") {
      fail(`${label} is a ${kind} import; the artifact may import wasm-bindgen functions only`);
    } else if (/wasi/i.test(namespace) || /wasi/i.test(name)) {
      fail(`${label} is a WASI import; the plugin runs in Obsidian, which has no WASI`);
    } else if (/thread|pthread|shared/i.test(namespace) || /thread|pthread/i.test(name)) {
      fail(`${label} is a thread import; mobile Obsidian has no threads`);
    } else if (!WBINDGEN_MODULES.has(namespace)) {
      fail(`${label} imports from ${namespace}, not from wasm-bindgen; the engine has a dependency a hosted build cannot load`);
    } else if (!/^(__wbg_|__wbindgen_)/.test(name)) {
      fail(`${label} is not a wasm-bindgen import name; the glue would not provide it`);
    }
  }
  return [...new Set(imports.map((entry) => entry.module))].sort();
}

function isRecord(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function describe(value) {
  const text = JSON.stringify(value);
  if (text === undefined) return String(value);
  return text.length > 120 ? `${text.slice(0, 117)}...` : text;
}

/** The first place two parsed payloads disagree, as `path: expected X, got Y`,
 *  or null when they agree. Key order is not compared: the payload is JSON,
 *  and the Rust test already pins its serialized order. */
function firstDifference(expected, actual, path) {
  if (Array.isArray(expected) && Array.isArray(actual)) {
    if (expected.length !== actual.length) {
      return `${path}: expected ${expected.length} entries, got ${actual.length}`;
    }
    for (let index = 0; index < expected.length; index += 1) {
      const difference = firstDifference(expected[index], actual[index], `${path}[${index}]`);
      if (difference) return difference;
    }
    return null;
  }
  if (isRecord(expected) && isRecord(actual)) {
    const expectedKeys = Object.keys(expected).sort();
    const actualKeys = Object.keys(actual).sort();
    if (expectedKeys.join(",") !== actualKeys.join(",")) {
      return `${path}: expected keys [${expectedKeys.join(", ")}], got [${actualKeys.join(", ")}]`;
    }
    for (const key of expectedKeys) {
      const difference = firstDifference(expected[key], actual[key], `${path}.${key}`);
      if (difference) return difference;
    }
    return null;
  }
  if (isRecord(expected) || isRecord(actual) || Array.isArray(expected) || Array.isArray(actual)) {
    return `${path}: expected ${describe(expected)}, got ${describe(actual)}`;
  }
  if (expected !== actual) {
    return `${path}: expected ${describe(expected)}, got ${describe(actual)}`;
  }
  return null;
}

/** The fixture pairs, in name order, as [note, payload] paths. */
function fixtures() {
  const names = readdirSync(FIXTURES);
  const notes = names.filter((name) => name.endsWith(".md")).sort();
  const payloads = names.filter((name) => name.endsWith(".json")).sort();
  for (const note of notes) {
    const payload = `${basename(note, ".md")}.json`;
    check(
      payloads.includes(payload),
      `${note} has no ${payload}; run: cargo run -p epher-hosted --example write_fixtures`,
    );
  }
  for (const payload of payloads) {
    check(
      notes.includes(`${basename(payload, ".json")}.md`),
      `${payload} has no note beside it`,
    );
  }
  return notes.map((note) => [
    note,
    join(FIXTURES, note),
    join(FIXTURES, `${basename(note, ".md")}.json`),
  ]);
}

const wasmPath = join(PKG, `${ARTIFACT}_bg.wasm`);
let bytes;
try {
  bytes = readFileSync(wasmPath);
} catch {
  console.error(`missing ${wasmPath}: build the artifact with ${BUILD}`);
  process.exit(1);
}

let glue;
try {
  glue = await import(pathToFileURL(join(PKG, `${ARTIFACT}.js`)).href);
} catch (error) {
  console.error(`cannot load ${PKG}/${ARTIFACT}.js: ${error.message}`);
  console.error(`the glue is generated by ${BUILD}; rebuild it with the pinned wasm-bindgen-cli`);
  process.exit(1);
}

// Inspect before instantiating, so an unexpected import is reported by name
// rather than as an instantiation error.
const module = new WebAssembly.Module(bytes);
const namespaces = inspectImports(module);

const instance = glue.initSync({ module });
check(
  typeof instance.analyze === "function",
  `the artifact does not export analyze; rebuild with ${BUILD}`,
);
check(
  typeof glue.engine_version === "function",
  `the artifact does not export engine_version; rebuild with ${BUILD}`,
);
if (failures > 0) {
  // The version and fixture checks call these exports; without them there
  // is nothing to compare, so stop with the reasons above.
  console.error(`${failures} failure(s)`);
  process.exit(1);
}

// The artifact is the engine build: its version is the manifest's, which the
// train keeps equal to VERSION. A stale pkg is the failure this catches.
const version = glue.engine_version();
const manifest = manifestVersion();
const train = trainVersion();
check(
  version === manifest,
  `the artifact was built from engine ${version}, crates/hosted/Cargo.toml says ${manifest}; rebuild with ${BUILD}`,
);
check(
  version === train,
  `the artifact was built from engine ${version}, VERSION says ${train}; rebuild with ${BUILD}`,
);

const pairs = fixtures();
check(pairs.length > 0, "no fixture notes were found");

let matched = 0;
for (const [note, notePath, payloadPath] of pairs) {
  const markdown = readFileSync(notePath, "utf8");
  const expected = JSON.parse(readFileSync(payloadPath, "utf8"));
  const payload = glue.analyze(markdown);
  check(payload === glue.analyze(markdown), `${note}: analysis repeats itself`);

  const difference = firstDifference(expected, JSON.parse(payload), "$");
  if (difference) {
    fail(`${note}: ${difference}`);
  } else {
    matched += 1;
    const fences = expected.fences.length;
    console.log(`ok   ${note} (${fences} fence${fences === 1 ? "" : "s"})`);
  }
}

console.log(
  `wasm ${bytes.length} bytes; imports from ${namespaces.join(", ") || "nothing"}`,
);
console.log(`engine ${version}: ${matched}/${pairs.length} fixtures matched`);

if (failures > 0) {
  console.error(`${failures} failure(s)`);
  process.exit(1);
}
