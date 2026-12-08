# epher-hosted

The hosted facade (ADR-0100): a `wasm32-unknown-unknown` build of the
engine that an Extension with no processes links in-process. The
Obsidian plugin is the first one; it is an ESM host that inlines this
artifact into its bundled `main.js`.

One call takes a note's markdown and returns one JSON payload:

```javascript
initSync({ module: wasmBytes });
const payload = JSON.parse(analyze(noteMarkdown));
```

`engine_version()` answers this crate's version, which `scripts/train`
keeps equal to `VERSION`; the payload deliberately carries no version.
The contract's shape and semantics are documented in `src/lib.rs` and
pinned by `tests/analysis.rs` against `fixtures/*.md`.

## The caps and the identity line

`analyze` refuses a note before evaluating it when its projected script
carries more than 200 statements or more than 131,072 bytes of script.
The payload then carries `capped` with the counts and the two limits,
and every fence entry lists only `content` and `startLine`. Statements
are counted with the shell's own splitter
(`epher_shell::statement_count`), so the cap sees exactly what a run
would execute.

`startLine` is the 0-based markdown line of the fence's first content
line, and it is the payload's one absolute coordinate. It is there for
identity, not rendering: Obsidian hands the plugin each rendered
section's line range, and two identical fences in one note can only be
told apart by where they sit. The values, diagnostics and graphs stay
fence-relative, so rendering still needs neither the document text nor
section information.

## The artifact

`scripts/build-hosted-wasm.sh`, from the repository root, builds the
cdylib for `wasm32-unknown-unknown` in release, runs `wasm-bindgen`
over it and writes `pkg/`:

| file | what it is |
| --- | --- |
| `epher_hosted_bg.wasm` | the engine |
| `epher_hosted.js` | the generated ESM glue, explicit `initSync` |
| `epher_hosted.d.ts` | the glue's types, for the plugin's TypeScript |
| `epher_hosted_bg.wasm.d.ts` | the wasm exports' types |
| `package.json` | `{"type":"module","private":true}` (ESM for Node, never published) |

```sh
scripts/build-hosted-wasm.sh                 # build, report sizes, smoke test
scripts/build-hosted-wasm.sh --check-repro   # plus a second, cold build
                                             # compared sha256 for sha256
```

The script honours `CARGO_TARGET_DIR` like cargo does. It reports the
wasm's raw and gzipped size, the glue's, and the size the plugin's
inlining adds to `main.js` (gzip, then base64).

`pkg/` is not committed here and is in `.gitignore`. The plugin
repository vendors these files with the engine version and a sha256 of
each (ADR-0100), and its build never runs Rust.

### Why `--target web`

The plugin inlines the wasm as gzip and base64 into `main.js` and hands
the bytes to the glue's explicit `initSync`, so it needs a self-contained
ES module with an explicit init and no `require`. That is the web
target. `--target nodejs` and `--target bundler` emit CommonJS or
`require` calls the plugin cannot use, and `--target no-modules` gives
it no module to import. Do not change the target without changing the
plugin's loader.

The artifact may import only wasm-bindgen's own namespaces;
`tests/node-smoke.mjs` fails on a WASI import, a thread import, or any
namespace it does not recognise.

## The wasm-bindgen pin

The CLI must be the version `Cargo.lock` resolves for `wasm-bindgen`
(0.2.127 at the time of writing), because the glue and the crate have to
agree on the generated bindings; a CLI from a different train emits glue
that calls functions the crate does not export, and the failure only
shows up at instantiation. The script reads the pin from `Cargo.lock`
and fails with the exact install command when the installed CLI differs:

```sh
cargo install wasm-bindgen-cli --version 0.2.127 --locked
```

`scripts/train` does not move this pin: a `wasm-bindgen` version bump is
a dependency change in `Cargo.toml` and a reinstall of the CLI.

## The Node smoke test

```sh
node crates/hosted/tests/node-smoke.mjs
```

Plain Node, no dependencies, no Rust toolchain. The build script runs it
after every build. It:

- compiles `pkg/epher_hosted_bg.wasm` and hands the module to
  `initSync`, the way the plugin hands it the bytes it inlined;
- asserts `engine_version()` equals both `Cargo.toml`'s version and
  `VERSION`, so a stale `pkg/` is caught;
- runs every `fixtures/*.md` through `analyze` and compares the parsed
  payload with the committed `fixtures/*.json`, which are the same files
  the Rust drift test compares;
- inspects `WebAssembly.Module.imports` and fails on a WASI import, a
  thread import, an import that is not a wasm-bindgen function, or a
  namespace other than wasm-bindgen's.

It does not test analysis behaviour (the Rust tests own that) or
rendering (the plugin owns that).

Regenerate the fixture payloads after a deliberate contract change with:

```sh
cargo run -p epher-hosted --example write_fixtures
```

## Reproducibility

`--check-repro` builds a second time in a fresh target directory, so
every crate is recompiled rather than taken from the cache, and
generates the glue again into a fresh output directory. It compares the
sha256 of every file in `pkg/`. The two builds are byte-identical on one
toolchain and one checkout; a newer rustc or wasm-bindgen is not
expected to match, which is why the plugin records the engine version
and a sha256 with the files it vendors.

Measured at 0.9.33 with the default release profile:

```
epher_hosted_bg.wasm   2602787 raw   981131 gzipped
epher_hosted.js           7848 raw     2389 gzipped
inlined into main.js               1308176 bytes (gzip + base64)
```
