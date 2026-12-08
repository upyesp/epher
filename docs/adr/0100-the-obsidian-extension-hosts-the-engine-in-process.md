# ADR-0100: the Obsidian Extension hosts the engine in-process

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-08

## Context

ADR-0066 gives every editor the same deal: one `epher-lsp` build per
platform, and a thin Extension that downloads it and spawns it on first
run, so activation is zero-config. ADR-0088 then taught the server to
read ```epher fences inside markdown, so a note's examples get
diagnostics, inline results and hover like a whole `.epher` file.

Obsidian cannot take that deal. The research of 2026-12-08
(`docs/research/obsidian-plugin-feasibility.md`) established three
blocking facts:

- Obsidian's installer writes exactly three files into the vault
  (`main.js`, `manifest.json`, `styles.css`), taken from the GitHub
  release whose tag equals the manifest version. A platform binary
  attached to a release is never delivered.
- The Developer policies forbid a plugin that installs or updates
  itself or its dependencies, which is what download-and-spawn is. The
  one shipped Obsidian LSP client, Tinymist, asks users to install the
  server themselves for that reason.
- Mobile Obsidian has no processes at all. A spawned server would force
  `isDesktopOnly: true` and remove the plugin from every phone and
  tablet.

A spike the same day (repository at `3153055`) showed the alternative
is cheap. A `wasm-bindgen` cdylib over `epher-core` builds for
`wasm32-unknown-unknown` at 1,536,926 bytes, 667,634 bytes gzipped, and
890,180 base64 characters with the size profile. Moving `crates/lsp`'s
`markdown.rs` and `analysis.rs` (1148 lines) into that facade compiles
unmodified once one `include_str!` path is satisfied, and a probe of the
copied `Document` on a fence containing `x = 6 * 7` returned a
diagnostic at markdown line 5, inline values `= 42`, and hover. The
`epher-shell` crate already type-checks for that target, so shell
masking travels with them.

## Decision

**Obsidian gets a hosted Extension: the engine is compiled into
`main.js`, and no process is spawned.**

1. **One build of the engine, hosted in-process.** The plugin ships a
   `wasm32-unknown-unknown` build behind `wasm-bindgen`, inlined as
   gzip and base64, with `isDesktopOnly: false`. There is no LSP wire
   in it: the plugin calls the same analysis functions the server
   calls.
2. **One implementation of the fence grammar.** `markdown.rs` and
   `analysis.rs` move to a new `crates/projection` that both
   `epher-lsp` and the facade depend on. The server keeps the
   transport; the plugin gets the projection, the diagnostics, the
   inline values and the hover without a second grammar to keep in
   step.
3. **ADR-0088 still governs the semantics.** Every fence in one note
   concatenates into one script with one `Session`; the plugin keeps a
   per-file registry so a changed fence re-renders its siblings, which
   is what makes a note answer the same in Obsidian and in VS Code.

## Consequences

- ADR-0066's delivery rule gains its first exception: an Extension may
  host instead of spawn where the platform has no processes. What
  survives is the point of that rule: one build of the engine, and
  zero-config activation.
- This is the first client that does not speak LSP. The VS Code web
  target already hosts a wasm build, but it hosts the server and still
  speaks the protocol to it; this one links the analysis and skips the
  wire.
- `main.js` grows by about 1 MB of base64 at the measured size
  profile (the spike's core-only build was 0.89 MB; the projection and
  its types add to that). It stays inside Obsidian Sync Standard's
  5 MB per-file limit and far below the 12.2 MB listing the directory
  already accepts.
- The plugin replaces the code block's rendering, so it owns syntax
  highlighting. Its Prism grammar lives in `clients/shared/` beside the
  TextMate grammar and is vendored into the plugin like the wasm.
- The artifact and its generated `wasm-bindgen` glue are committed to
  the plugin repository with a version and a sha256, because the
  directory's review runs the repository's own build without Rust,
  without `wasm-bindgen` and without reliable network.
- The plugin mirrors the train version, with at most two patch escapes
  per train, and stays sideloaded until the user explicitly asks for a
  directory submission (the Delivery rule in `GLOSSARY.md`).
- Unverified, left to a prototype: whether a code block processor runs
  in Live Preview at all. The first release renders in Reading view,
  and the CodeMirror 6 extension comes second.
- Rejected: a strict thin Extension (desktop only, a server the user
  must install); a TypeScript port of the fence grammar (a second
  implementation, with silent drift); fetching the wasm during the
  plugin's build (network in the review sandbox); evaluating in a Web
  Worker (deferred until main-thread stutter is actually seen).
