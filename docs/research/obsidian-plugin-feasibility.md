# An Obsidian plugin for epher fences: viable, with the engine inlined as WebAssembly and the plugin in its own repository

Research of 2026-12-08, in preparation for deciding whether epher should ship
an Obsidian community plugin, on which execution architecture, and at what
cost. Six questions: the API a plugin would use, the execution model, how
release assets reach users, the publication and policy path, what similar
plugins already ship, and where the fence stops working.

## Goal

Decide whether an Obsidian community plugin that renders and evaluates
`epher` fenced code blocks is worth building, and on which of two
architectures: a WebAssembly build of the Rust core inlined into `main.js`,
or the existing `epher-lsp` binary spoken to over stdio through Node's
`child_process`. The answer has to survive the marketplace's actual rules:
what the installer downloads, what the automated review checks, what the
Developer policies forbid, and what mobile users get.

## Method

Everything below was fetched directly with curl on 2026-12-08 unless noted.
The developer docs are an Obsidian Publish site that renders client-side, so
the raw markdown was fetched from its Publish host and the canonical
`docs.obsidian.md` URLs are cited for readers:

- **All 1,320 Markdown pages of `docs.obsidian.md`**, downloaded through the
  site's publish cache and searched locally. That is how the negative claims
  below (no page mentions WebAssembly except one, no page mentions
  `child_process`, one page documents `versions.json`) were checked against
  the whole set; the individual pages are cited below.
- **The `obsidian` npm package 1.16.0**: `obsidian.d.ts` for signatures and
  doc comments, `package.json` for its CodeMirror peer dependencies [23][24].
- **`obsidianmd/obsidian-releases` at `f0a1e7b`**: the README (install
  behaviour), `community-plugins.json`, `community-plugin-stats.json`, the
  stats mirror workflow, and `plugin-review.md` [26]-[29].
- **`obsidianmd/obsidian-sample-plugin` at `9bb372b`**: `manifest.json`,
  `package.json`, `esbuild.config.mjs`, `versions.json`, `AGENTS.md` [25].
- **`obsidianmd/eslint-plugin` at `a998a59`**, the linter the FAQ now links
  [30].
- **Live directory pages** on `community.obsidian.md` for TikZJax, TikZJax
  Next, Tasks, Dataview and Tinymist, which render their Scorecard review
  server-side [38]-[42].
- **Each prior-art plugin's `manifest.json` at its repository HEAD** and its
  latest release assets through the GitHub API. Their `main.js` was
  downloaded and searched for `child_process`, `.wasm`, base64 WebAssembly
  headers and CDN URLs [43]-[56].
- **`help.obsidian.md`** for Publish limitations, Sync limits, plugin
  security and the listing anatomy [31]-[37].
- **CodeMirror 6 reference** for the decoration, hover, lint and gutter
  primitives Obsidian does not wrap [57].
- **This repository at `3153055`**: ADR-0088, ADR-0066, the fence scanner,
  the core trace API, the VS Code client, the release workflow and the two
  earlier research notes [58]-[66].

## Verdict

**Viable, conditionally, and only on the inlined-WebAssembly architecture.**

Three facts decide it.

1. The in-app installer downloads exactly three filenames from the GitHub
   release: `main.js`, `manifest.json`, and `styles.css` when present.
   Nothing else in the release reaches the vault. Both the current
   submission page and the `obsidian-releases` README say so
   [1][26]. An extra `.wasm` asset is therefore not a delivery mechanism; the
   engine has to live inside `main.js`.
2. Inlined WebAssembly inside `main.js` is accepted in practice. TikZJax
   ships a 7,861,284-byte `main.js` containing gzipped TeX and
   `tex.wasm.gz`, inflated at runtime with pako, is `isDesktopOnly: false`,
   and has 65,786 downloads [28][50]. Its successor TikZJax Next ships a
   12,237,917-byte `main.js` and its directory review reports "No obfuscated
   code detected", a verified artifact attestation, and "Build reproduced the
   release main.js byte-for-byte" [39][51].
3. The LSP-over-`child_process` route works on desktop (Execute Code and
   Shell commands `require("child_process")`, Tinymist requires
   `node:child_process`) but is
   desktop-only by policy, and the binary cannot ride along in the release.
   Tinymist, the one shipped Obsidian LSP client for a native server, tells
   users to install the server themselves because "Obsidian's developer
   policies do not allow a plugin to install or update its own
   dependencies" [43][48][49].

The consequence is a real project, not a weekend: a new slim wasm facade over
`epher-core`, an inline step in the plugin build, a fence renderer plus a
CodeMirror 6 extension, and a separate repository because the directory reads
`manifest.json` from the repository root and has no subdirectory field.

## 1. The API: a fence renderer is a first-class extension point

### Registering the fence

`Plugin.registerMarkdownCodeBlockProcessor` is public, `@since 0.9.7`, and
has this exact signature in the 1.16.0 typings [19][23]:

```ts
registerMarkdownCodeBlockProcessor(
  language: string,
  handler: (source: string, el: HTMLElement, ctx: MarkdownPostProcessorContext) => Promise<any> | void,
  sortOrder?: number,
): MarkdownPostProcessor;
```

Its doc comment states the semantics: it is "a special post processor that
handles fenced code given a language and a handler. This special post
processor takes care of removing the `<pre><code>` and create a `<div>` that
will be passed to the handler, and is expected to be filled with custom
elements" [19][23]. So the plugin receives the fence body as `source`, a
container `el` to fill, and a context object; it never sees the raw
`<pre><code>` markup and does not have to parse the fence.

The context is deliberately thin: `docId`, `sourcePath`, `frontmatter`,
`addChild(child)`, and `getSectionInfo(el)` [23]. Two consequences matter for
epher:

- **The handler does not receive the fence's info string.** A fence written
  as ```` ```epher showLines ```` arrives as `source` only. The documented
  way back to the raw text is `ctx.getSectionInfo(el)`, which returns
  `{ text, lineStart, lineEnd }` for the section and "may also return `null`
  in many circumstances" [23]. The plugin would have to re-parse the info
  string itself if epher ever grows fence options.
- **The handler sees one fence, not the document.** ADR-0088 makes all
  ```` ```epher ```` fences in one markdown document a single script with one
  `Session` and one evaluation trace [58]. A per-block renderer cannot honor
  that from `source` alone. The plugin has to read the whole file through
  `vault.cachedRead(ctx.sourcePath)`, project the fences in document order
  with the same grammar as `crates/lsp/src/markdown.rs`, evaluate once, and
  cache by path plus mtime. That is extra code, but it is the only way to
  keep the one-document-one-script rule that every other client now follows.

The Obsidian-side fence grammar is not documented beyond "the code block
language", and whether the key matches case-insensitively or ignores trailing
info strings is **unverified**. The server's grammar is explicit and tested:
the first word of the info string, compared case-insensitively, with tilde
fences accepted and trailing words allowed (`rust epher` is rejected)
[60]. The plugin should mirror that grammar in its own projection rather than
rely on Obsidian's matching for anything beyond the plain `epher` case.

### Reading view, Live Preview, and the cursor

The developer docs scope Markdown post processors to Reading view: "If you
want to change how a Markdown document is rendered in Reading view, you can
add your own Markdown post processor" [11]. For Live Preview they point the
other way: "If you want to change how the document looks and feels in Live
Preview, you need to build an editor extension" [12]. The user help describes
the mode itself: "Live Preview shows formatted text inline while hiding most
Markdown syntax. When your cursor enters formatted content, the underlying
syntax becomes visible for editing" [34].

No page of `docs.obsidian.md` states whether a registered code block
processor's output replaces a fence in Live Preview; the phrase "Live
Preview" never appears next to "post processor" in the 1,320 pages searched.
Observed practice points that way: Dataview and Tasks, with 5.46M and 4.75M
downloads, ship a fence processor plus a CM6 extension, which is the shape a
Live Preview capable plugin takes [28][45][46]. I did not find a document
that states the processor fires there, so treat it as a prototype question
rather than a design assumption. The cursor behaviour is documented: when
the cursor enters the fence, "the underlying syntax becomes visible for
editing" [34].

### Editor extensions, highlighting, hovers, diagnostics, inline results

`registerEditorExtension(extension: Extension): void` is public since
0.12.8 and takes a CodeMirror 6 `Extension`, or an array that can be mutated
and flushed with `Workspace.updateOptions()` [20][23]; the plugin guidelines
document the same mutable-array pattern [2]. The typings import
`Extension` from `@codemirror/state` and `EditorView` from
`@codemirror/view`, so the CM6 types are part of the public API surface
[23].

There is **no documented guarantee of a specific CM6 version**. What exists
is a pin in the typings package: `obsidian@1.16.0` declares peer
dependencies `@codemirror/state` 6.7.6 and `@codemirror/view` 6.43.13 [24],
and the sample plugin's esbuild config externalizes every `@codemirror/*` and
`@lezer/*` package so the app's copies are used at runtime rather than a
second bundled copy [25]. That is a strong convention and a compatibility
constraint, not a version guarantee in the docs.

One wart: the API does not type the CodeMirror view. The docs' own recipe
reaches it through `view.editor.cm` with a `@ts-expect-error`, so any command
that needs the `EditorView` depends on an untyped property [14].

What is available without VS Code APIs:

| Need | Mechanism | Status |
| --- | --- | --- |
| Syntax highlighting in the editor | CM6 `StreamLanguage`, a Lezer grammar, or decoration-based tokenizing inside a `ViewPlugin` | Standard CM6, registered through `registerEditorExtension` [12][20] |
| Gutter markers | CM6 `gutter()` from `@codemirror/view` | Standard CM6; no Obsidian wrapper [57] |
| Inline results (inlay-hint style) | Widget `Decoration` inserted after a statement, or a `replace` decoration hiding the source | Obsidian documents widget, mark, replace and line decorations [13] |
| Diagnostics | CM6 `@codemirror/lint` (`linter`, `Diagnostic`) | Available: the sample build externalizes `@codemirror/lint`, which means the app supplies it at runtime [25][57]. No Obsidian API of its own: "diagnostic" does not appear in `obsidian.d.ts` [23] |
| Editor hover | CM6 `hoverTooltip` from `@codemirror/view` | Available through the peer dependency [24][57] |
| DOM hover popovers | `HoverPopover` (public since 0.15.0) and `MarkdownRenderer.render` with a `RenderContext` | Documented API [23] |
| Highlighting rendered fences | `loadPrism()` returns the global Prism object | Documented API; adding a grammar is not documented [22] |

There is no inlay-hint primitive in either API; the string "inlay" does not
occur in `obsidian.d.ts` [23]. Widget decorations are the mechanism, which
is what epher's other clients already do at the protocol level: the core's
`evaluation_trace` returns a `Span` plus a rendered `display` string and an
optional error per statement, which maps one-to-one onto a widget and a
diagnostic [61].

The honest limit: a code block processor gives Reading view for free; Live
Preview costs a second implementation in CM6. Obsidian has no TextMate
grammar injection mechanism, so the VS Code injection grammar in
`clients/vscode/syntaxes/` cannot be reused; only its idea carries over
[64].

## 2. Execution: one architecture reaches every device

| Marketplace rule or constraint | (a) wasm core inlined in `main.js` | (b) `epher-lsp` over stdio |
| --- | --- | --- |
| Installer delivers only `main.js`, `manifest.json`, `styles.css` [1][26] | Works: engine is inside `main.js` | Binary is not delivered; user must install it, or it must be inlined and written to disk at runtime |
| iOS and Android | Works; TikZJax proves WASM on mobile with `isDesktopOnly: false` [50] | Impossible: no Node, no child processes [15] |
| `isDesktopOnly` | `false` | Must be `true` [4][15] |
| Node/Electron APIs | None needed | `child_process`, `path`, `fs`; desktop only [4] |
| Policy: must not "install or update themselves or their dependencies" [3] | No runtime install | Runtime download of the server is the exact pattern Tinymist refuses to implement [43] |
| Obfuscation review [3][9] | Precedent passes at 12.2 MB with inlined wasm [39][51] | A native binary is not JavaScript, so the obfuscation scan has nothing to read; how the scanner treats an out-of-release binary is **unverified** |
| Build verification [9][10] | esbuild-only build reproduces byte-for-byte [39]; a Rust-to-wasm step inside `build` is **unverified** | `main.js` reproduces, the binary is unverified |
| Startup | Multi-MB `main.js` is parsed by every user at launch; "Obsidian loads all plugins before the user can interact with the app" [16] | Small `main.js`; server starts on demand |
| Obsidian Sync Standard, 5 MB per file [36] | A `main.js` over 5 MB will not sync for Standard users; the directory says so explicitly [39] | `main.js` is small; the server lives outside the vault if installed on PATH |

### (a) A slim WebAssembly facade

Allowable and precedented. Nothing in the Developer policies mentions
WebAssembly; the only mention in those 1,320 pages is a lifecycle guide
listing "large data structures, WASM instances" among resources that need
explicit disposal when a plugin unloads [17]. That is the platform
contemplating WASM in plugins, not banning it.

What the platform makes hard is delivery and weight, not execution:

- The binary must be inside `main.js`. The precedents use gzip plus base64
  and inflate at load (TikZJax: `tex.wasm.gz`, `core.dump.gz`, pako
  [50]), or fetch the module from a CDN at first use (ruby.wasm from
  jsDelivr, DuckData and QuackBlocks from a DuckDB CDN) [52][53][54]. The
  CDN route keeps `main.js` small but turns first use into a network
  dependency, which the policies require disclosing in the README, and which
  the directory surfaces as a "network" disclosure [3][31].
- Startup cost is paid by everyone. Obsidian loads plugins before the app is
  interactive and asks authors to keep `onload` cheap and defer work to
  `onLayoutReady` [16]. A 5 to 12 MB bundle is parsed on every launch even
  when the vault has no epher fence; lazy-initializing the wasm instance
  inside `onload` is possible, but the JavaScript itself is already parsed.
- Obsidian Sync Standard caps a file at 5 MB [36]. TikZJax Next's review
  says it plainly: its `main.js` "is larger than 5 MB. Users with the
  Obsidian Sync Standard plan will not be able to sync this file" [39].
- Mobile is fine. No WASI host is needed for a `wasm-bindgen` module; it is
  plain `WebAssembly` in the renderer. `clients/vscode/server/epher-lsp.wasm`
  is a WASI build that needs `ms-vscode.wasm-wasi-core` and is not usable
  here [64].

### (b) The LSP over stdio

Allowable on desktop, and spawning processes is already done by listed
plugins. Execute Code and Shell commands both `require("child_process")` in
their shipped `main.js` and both set `isDesktopOnly: true`; they have
173,481 and 104,424 downloads [28][48][49]. Tinymist takes the same route for
a language server, requiring `node:child_process` [43]. On desktop, plugins
run with Node integration, so `child_process` is reachable; the docs phrase
the rule as "Node.js and Electron APIs are only available in the desktop
version of Obsidian", with `fs`, `crypto` and `os` as examples, and require
`isDesktopOnly: true` when they are used [4].

What it cannot do:

- **Mobile.** There is no Node on iOS or Android; the docs warn that any call
  into those libraries "can cause your plugin to crash" there [15].
- **Ship the server.** The installer fetches three files [1][26], so
  `epher-lsp` would have to be downloaded at runtime or found on `PATH`.
  Tinymist, the closest precedent (a Typst LSP client, `isDesktopOnly:
  true`, 3,145 downloads), does the latter and states the policy reason:
  users install Tinymist with brew, cargo, scoop or winget, because
  "Obsidian's developer policies do not allow a plugin to install or update
  its own dependencies" [42][43]. Its settings default to "the first
  `tinymist` found on PATH" and the README says "This plugin never downloads
  or updates it for you" [43]. Onyx, a second listing that describes editing
  "with CodeMirror 6 and language servers", is also desktop-only [56].
- **Stay honest about quality.** `epher-lsp` is built for desktop IDEs and
  is 2.76 MB as a WASI module [64] and 4 to 6 MB stripped per platform as a
  native binary [63]; asking Obsidian users to install a Rust toolchain or a
  release binary from a second source is a support surface, not a feature.

So (b) is a power-user integration for desktop vaults, not a marketplace
architecture. It also sits awkwardly beside ADR-0066's one-server rule: the
plugin would either embed core again (a second engine path, not an LSP
client) or require a binary the marketplace cannot deliver.

## 3. Release assets decide the architecture

The chain is documented twice and agrees:

- Submission page: "When a user installs your plugin, Obsidian downloads
  `main.js`, `manifest.json`, and `styles.css` from the GitHub release whose
  tag matches the `version` in your manifest" [1].
- `obsidian-releases` README: "Obsidian will download `manifest.json`,
  `main.js`, and `styles.css` (if available), and store them in the proper
  location inside the vault." The same README says the repo's
  `manifest.json` is only used to find the latest version and that
  `versions.json` is consulted when the app is older than `minAppVersion`
  [26].

`versions.json` is therefore not a fourth download; it is read from the
repository root when needed, and only needs an entry when `minAppVersion`
changes [6]. `minAppVersion` is the gate: if the running app is older than
the value in the manifest, Obsidian consults `versions.json` for the newest
compatible plugin version [6]. Extra release assets are permitted by GitHub and ignored by the
installer. Three consequences:

1. **The wasm must be inlined** (or fetched at runtime from somewhere else).
   There is no fourth filename.
2. **The release tag must equal the manifest version exactly.** The docs say
   the tag "must match the version in your `manifest.json`" and the README
   says releases are "tagged identically to the version inside
   `manifest.json`" [1][26]. The sample workflow tags `1.0.1`, no `v`
   [18][25]. Whether a `v`-prefixed tag is tolerated is **unverified**; the
   documented rule reads as identical. This repository cuts `v0.9.33`-style
   tags from `release.yml` [65], so an Obsidian release needs a second, bare
   tag on the same commit, or its own repository and version line.
3. **A monorepo does not fit.** The directory "processes the `manifest.json`
   at the HEAD of your repository's default branch", and
   `community-plugins.json` records only `id`, `name`, `author`,
   `description` and `repo` [1][27]. There is no path or subdirectory field,
   unlike Zed's `extensions.toml`. The plugin manifest must sit at the root
   of the submitted repository, and the release assets must belong to that
   same repository. A dedicated `upyesp/epher-obsidian` repository is the
   clean shape; the policy allows keeping source private and publishing only
   release assets, with a GitHub App granting the scanner read access [9].

There is **no documented bundle-size limit** for `main.js`. The constraints
that do exist are indirect: the 5 MB per-file Sync Standard cap [36], the
"loads all plugins before the user can interact" startup model [16], and the
directory's own warning when an asset exceeds 5 MB [39]. The largest
`main.js` observed in this sample is 12,237,917 bytes (TikZJax Next), listed
and reviewed [39][51]; 7,861,284 bytes for TikZJax [50].

## 4. Publication and policy

### The path from repository to listing

The old pull-request-to-`obsidian-releases` flow is no longer the documented
path. Submission is a web form on `community.obsidian.md`, behind an Obsidian
account with a linked GitHub account [1][7][8]. `obsidian-releases` still
exists for desktop builds, but its plugin and theme JSON files are now
mirrors: `plugin-stat.yml` pulls `community-plugin-stats.json` from
`https://community.obsidian.md/assets/community-plugin-stats.json` on a
schedule and commits it [29], and its `plugin-review.md` now says the review
guidance "has moved to Plugin guidelines" [26].

End to end, as documented:

1. **Files in the repository root**: `README.md`, `LICENSE`, `manifest.json`
   [1]. `README.md` is excerpted on the listing, and relative links and
   images are rewritten against the repository [1]. A `LICENSE` file is also
   a policy requirement [3].
2. **Manifest**: required fields `author`, `minAppVersion`, `name`,
   `version` (`x.y.z` semver), `description`, `id`, `isDesktopOnly`;
   optional `authorUrl` and `fundingUrl` [5]. The `id` "must contain only
   lowercase letters and hyphens, can't end with `plugin`, and can't contain
   `obsidian`" [5]. The `name` may not include "Obsidian" or variations, may
   not contain the word "Plugin", and may not be the name of a core feature
   [5].
3. **Version and release**: bump `manifest.json` to a new `x.y.z`, create a
   GitHub release whose tag matches it, and attach `main.js`,
   `manifest.json`, and optionally `styles.css` [1]. The directory reads the
   manifest at the default branch HEAD, so the repository manifest must
   already carry the new version [1].
4. **Submit**: sign in, connect GitHub, choose the repository and owner, and
   agree to the Developer policies [8].
5. **Automated review**: the directory "scans your `manifest.json`, GitHub
   release assets, and source code, and verifies that the build matches
   what's committed", grouping results into Manifest, Releases, Source code
   and Build verification, each rated error, warning, recommendation or pass
   [9][10]. Errors block installability: "your plugin won't be installable
   from within Obsidian until any errors from the automated review are
   resolved" [1]. Warnings do not block [9]. A preview scan can be run
   against a branch, tag or SHA before releasing ("Review branch") [9].
6. **Who reviews**: "Obsidian automatically scans every plugin version for
   security vulnerabilities, code quality issues, and malware. Each plugin's
   page in the plugin directory displays the results as a safety scorecard.
   Manual reviews continue for popular, featured, and flagged plugins"
   [32]. No turnaround figure is published for the manual path;
   **unverified**.
7. **Updates**: nothing is resubmitted. A new GitHub release is enough; the
   directory "checks for new releases periodically", with a manual "Check for
   new releases" action [9][10]. Users update manually: "For security
   reasons, community plugins don't update automatically" [35].

A build script detail that matters for a Rust project: "The scanner uses the
first command it finds, in this order: `build`, `build:plugin`, `compile`.
Make sure this is your production build command, since that's what gets
evaluated" [10]. Files matching a fixed ignore list (`node_modules`, `dist`,
`build`, `test`, `*.test.*`, `*.cjs`, `*.mjs`, and others) are excluded from
the scan [10]. A `build` that invokes `cargo` and `wasm-bindgen` would ask
the scanner to run a Rust toolchain; what the scanner does when it cannot is
**unverified**. The safe shape is a deterministic Node build that inlines a
committed `.wasm` artifact, so `build` only runs esbuild and a base64 step.

### Rules that bear on this plugin

Quoted from the Developer policies and submission requirements [3][4]:

- Not allowed: "Obfuscate code to hide its purpose"; "Include client-side
  telemetry"; "Install or update themselves or their dependencies"; dynamic
  ads; static ads outside the plugin's own interface.
- Disclosed in the README: payment for full access, an account requirement,
  "Network use. Clearly explain which remote services are used and why
  they're needed", access to files outside vaults, static ads, server-side
  telemetry with a privacy policy, and closed source.
- Licensing: include a LICENSE and "Comply with the original licenses of any
  code your plugin or theme makes use of, including attribution in the README
  if required". The repo's MIT `LICENSE` satisfies the first part. There is
  **no open-source requirement**: closed source is allowed with disclosure,
  and a private source repository can be verified through the directory's
  GitHub App [3][9].
- Description: "250 characters maximum", ends with a period, no emoji, no
  "This is a plugin" opening [4].
- Node and Electron: desktop only, and `isDesktopOnly` must be `true` when
  used [4].

Two corrections to common expectations, from the fetched text: there is **no
rule banning paid services**; payment is allowed with disclosure and a
payment label on the listing (Free, Optional payment, Paid) [3][10]. And the
obfuscation rule is about hiding purpose, not about minifying: the load-time
guide tells authors to ship a minified production build [16].

Compiled WebAssembly is not mentioned by any policy page. The review check
that touches it indirectly is the obfuscation scan. On
TikZJax, that scan currently reports "Obfuscation scan not available" and
the listing shows a Caution rating with 395 issues, but the plugin is three
years stale [38]. On TikZJax Next, a current 12.2 MB bundle with inlined
assets, the same review reports "No obfuscated code detected", "No
suspicious network patterns found", and a byte-for-byte build reproduction
[39].

### What the listing renders

From the help documentation and a live page [31][38]:

- **Header**: icon, name, an Official badge when the entry is by the original
  creators, author avatar and name, total downloads, and an "Add to
  Obsidian" deep link (`obsidian://show-plugin?id=<id>`) [31][38].
- **Overview**: screenshots, long description, an excerpt of the README, and
  a grid of related entries [31].
- **Scorecard**: health (hygiene, maintenance, responsiveness, adoption) and
  the latest automated review, split into passed checks, disclosures and
  notes [31]. This is where "No obfuscated code detected", attestation
  status, API usage (Vault Read, Vault Write, Clipboard) and network
  disclosures appear [31][39].
- **Updates**: release history with versions and dates [31].
- **Sidebar**: current version, created and updated dates, update count,
  downloads, compatible Obsidian version, supported platforms, license, and
  a Payments section when not free [31].

Field limits that are documented: description 250 characters [4]; name rules
[5]; screenshots up to 5 desktop images at 1200x800 and 5 mobile images at
900x1600, JPEG/PNG/WebP up to 5 MB each [9]. A long-description character
limit is not documented; **unverified**.

## 5. Prior art, with numbers

Downloads are from `community-plugin-stats.json` on 2026-12-08 [28].
"Desktop only" is the plugin's own `isDesktopOnly`. Engines were read from
each shipped `main.js` and release asset list, not from descriptions.

| Plugin | What it owns | Downloads | Desktop only | Engine, and what it proves |
| --- | --- | ---: | --- | --- |
| Templater | Template expansion, no fence | 6,359,819 | No | In-process JS (its manifest describes handlebars-like templating). Not a fence precedent [47] |
| Dataview | `dataview`, `dataviewjs` fences | 5,460,594 | No | JS in the plugin, plus a CM6 editor extension. Fence renderers can be huge and mobile [45] |
| Tasks | `tasks` fences | 4,745,714 | No | JS in the plugin, plus a CM6 editor extension [46] |
| Mermaid Tools | Nothing; core owns `mermaid` | 383,990 | No | Core renders the fence; plugins only augment [55][68] |
| Execute Code | Per-language fences | 173,481 | Yes | Spawns interpreters with `require("child_process")` [48] |
| Shell commands | No fence, runs commands | 104,424 | Yes | `child_process`; external programs are user-installed [49] |
| TikZJax | `tikz` fences | 65,786 | No | 7,861,284-byte `main.js`; gzip+base64 `tex.wasm.gz`, pako inflate [50] |
| Tinymist | `.typ` files, LSP client | 3,145 | Yes | Spawns a user-installed `tinymist` found on PATH [43] |
| TikZJax Next | `tikz` fences | 2,941 | No | 12,237,917-byte `main.js`; review passes attestation and reproduces the build [51] |
| ruby.wasm | Ruby fences | 565 | No | Fetches `ruby.wasm` from jsDelivr at runtime [52] |
| STP Viewer | `.stp` file view | 304 | Yes | Ships `occt-import-js.wasm` as a separate release asset and reads it from the plugin folder; its README documents manual installation only [44] |
| DuckData | `duckdata` fences | 258 | Yes | DuckDB-WASM from a CDN [53] |
| QuackBlocks | SQL fences | 238 | Yes | DuckDB-WASM from jsDelivr [54] |

Reading across the table:

- **Review status is not a size verdict.** Tasks is rated Caution with 50
  issues and Dataview Risks with 386, for reasons unrelated to bundling
  [40][41]; neither ships an inlined binary, so their ratings say nothing
  about the WASM question either way.
- **Fence renderers are mainstream and mobile.** The two largest
  fence-rendering examples have 5.5M and 4.7M downloads and are
  `isDesktopOnly: false`.
- **WASM is accepted, including inside `main.js`.** TikZJax has shipped an
  inlined TeX engine since 2023, and TikZJax Next does the same at 12.2 MB
  with a clean obfuscation result and a verified attestation [39][50][51].
- **There are two delivery patterns, and the release asset is not one.**
  Inline in `main.js` (TikZJax, TikZJax Next) or fetch from a CDN at first
  use (ruby.wasm, DuckData, QuackBlocks). STP Viewer publishes a `.wasm`
  asset but tells users to install it manually, which is consistent with the
  installer never downloading it [44].
- **LSP clients exist but are desktop-only and user-installed.** Tinymist is
  the honest precedent: the server is a prerequisite, not a download
  [42][43].

## 6. Coexistence and limits

**The identifier is free.** Obsidian core documents `mermaid` fences and
MathJax via `$...$` and `$$...$$`; it does not document `epher`, and no
plugin in `community-plugins.json` uses or mentions the name (11,421 entries
searched) [27][68]. Obsidian's own `math` fence support is not documented on
the help pages fetched, so whether core claims `math` is **unverified** (VS
Code's built-in math extension does claim it [62]); it does not matter for
`epher`.

**An unclaimed fence today** is an ordinary code block: Obsidian's documented
code block syntax is three or more backticks or tildes, and the help pages
say nothing special about unknown languages [67]. Whether Prism highlights
an unknown language, and whether it emits a warning, is **unverified**; the
fence stays readable either way, and a plugin can claim it later without
migration, because the source text is unchanged.

**Obsidian Publish: no.** The Publish limitations page is explicit:
"Plugins which output in raw markdown ... are compatible with Publish ...
Whereas a plugin that requires a plugin codeblock to render, such as
Dataview or Fantasy Statblocks, will not work by default in Publish" [33].
An `epher` fence on a Publish site would render as a plain code block.

**Obsidian Sync: yes, with a caveat.** Sync moves files and settings; plugin
code still runs locally on each device. Community plugins are not synced by
default; "To sync community plugins, manually enable Active community plugin
list and Installed community plugin list" [37]. The caveat is the 5 MB
per-file cap on Sync Standard (200 MB on Sync Plus) [36], which a large
inlined `main.js` exceeds; the directory flags exactly that [39].

**Live Preview editing.** No documented conflict exists between a custom
code block processor and Live Preview, because the docs never describe the
processor running there at all [11][12]. The practical risk is the one every
block-based plugin has: when the cursor is inside the fence, the syntax
becomes visible for editing [34], and any CM6 decoration anchored to the
statement has to recompute. The `editorLivePreviewField` state field exists
precisely so an extension can tell whether Live Preview is active [21], and
Dataview and Tasks show the pattern of shipping both a post processor and an
editor extension [45][46].

**Other clients are unaffected.** ADR-0088's fence projection lives in the
server and is language-blind to clients [58]; an Obsidian plugin that
re-implements the projection in TypeScript is a second implementation of the
same grammar (the server's `markdown.rs`, plus the Obsidian port), with the
VS Code injection grammar as a third, older variant [60][64]. That
duplication is a maintenance cost worth recording in the ADR that approves
the plugin.

## 7. Gap and effort

What already exists, and can be reused as is:

- **The evaluation seam.** `crates/core` exposes `Session`,
  `parse_script_with_spans`, `run_all`, `evaluate` and, most importantly,
  `evaluation_trace(session, text) -> Vec<StatementOutcome>` where each
  outcome carries `span`, `display` and `error` [61]. That is exactly the
  data a widget decoration and a diagnostic need; no engine work is
  required for inline results or ranged errors.
- **The fence grammar and its tests.** `crates/lsp/src/markdown.rs` is the
  specification: first word, case-insensitive, tildes, trailing
  info, `rust epher` rejected, one script per document [60]. It is also
  the half of the crate a plugin can reuse instead of porting (below).
- **The semantics.** ADR-0088 already decided one document, one script, one
  session, and position mapping back to markdown [58].
- **Licence and build base.** MIT `LICENSE` at the root, a Rust workspace
  already building wasm32 for `crates/web`, and a release workflow that
  already attaches installers [66][65].

What is new code:

1. **A slim wasm facade crate** (`crates/wasm-plugin` or similar): a
   `wasm-bindgen` cdylib over `epher-core`, exporting a JSON API around
   `evaluation_trace` and a `Session` handle, and over `epher-lsp`'s
   analysis half if that compiles for the target (next paragraph).
   `crates/web` is not reusable: it is a Yew app that also pulls the guide,
   i18n and the scripts catalog, and its release wasm is 4,755,144 bytes
   (1,680,687 gzipped) [66]. A facade without Yew, the guide, i18n and the
   scripts catalog should be smaller than the whole-LSP WASI build at
   2,761,716 bytes [64], but the exact size is **unmeasured** and needs a
   build spike.

   **Reuse the Rust projection rather than porting it.**
   `crates/lsp/src/analysis.rs` and `crates/lsp/src/markdown.rs` are
   transport-free. `analysis::Document::open(text, version, markdown)`
   exposes `diagnostics()`, `inlay_hints(range)`, `hover(position)`,
   `completions()` and `semantic_tokens()` as `lsp_types` values, and
   `Projection::extract` maps positions in both directions [60]. Neither
   file touches stdio, threads or the clock; the only `Instant::now()` calls
   are in `lib.rs`, and the crate already builds for
   `wasm32-wasip1-threads` for the VS Code web client [69]. A facade that
   wraps `Document` behind a JSON or `serde-wasm-bindgen` boundary would
   hand the plugin the server's own grammar, its tests and its UTF-16
   position mapping, so each stays single-implementation. What is
   **unverified** is whether the crate builds for `wasm32-unknown-unknown`,
   the `wasm-bindgen` target with no WASI: `lib.rs` would need its timing
   moved to the binary or behind a feature. That spike decides the shape.
   Reuse if it compiles; a TypeScript port of `markdown.rs` only if not, and
   then the grammar has three implementations (server, VS Code injection,
   plugin) and the ADR should name the drift risk.
2. **A deterministic inline step** in the plugin build: compress the `.wasm`,
   base64 it into a TS module or an esbuild loader, and keep the whole build
   reproducible so the directory's "Build reproduced ... byte-for-byte"
   check can pass [39]. The compression choice matters: TikZJax uses gzip
   plus pako and is the tested shape [50].
3. **The plugin**, in a separate repository rather than `clients/obsidian`:
   manifest
   with id `epher`, `isDesktopOnly: false`, `minAppVersion` at the current
   stable build; `main.ts`; a settings tab; a fence renderer that reads the
   document, projects all fences in order, evaluates once and renders each
   block from the shared trace; cleanup of the wasm instance in `onunload`
   per the lifecycle guide [17].
4. **A CodeMirror 6 extension** for Live Preview: a `ViewPlugin` or state
   field that finds `epher` fences via the markdown syntax tree, renders
   inline results as widget decorations, publishes diagnostics through
   `@codemirror/lint`, and adds a hover source [13][57].
5. **Highlighting**: a CM6 `StreamLanguage` or Lezer grammar for editor-side
   colour, and optionally a Prism grammar registered after `loadPrism()` for
   rendered blocks. The existing TextMate grammar is not usable in Obsidian
   [22][64].
6. **Release plumbing**: a bare tag matching the manifest version (the repo's
   train tags are `v`-prefixed [65]), `actions/attest` for the three release
   assets as the docs recommend [18], and either a second tag on the monorepo
   or, preferably, a separate public repository with its own version line.
7. **Listing material**: a README with a network-use statement if any wasm or
   data is fetched, a description of at most 250 characters ending in a
   period, and the id/name checks above [3][4][5].

Rough sequencing, if approved: size spike on the facade first (days), then a
throwaway plugin that renders a static fence in Reading view and Live
Preview to settle the undocumented Live Preview question, then the CM6
extension, then the submission. The first two steps are cheap and retire
both unknowns.

## 8. Recommendation

Build it, but scope it honestly.

- **Architecture (a), inlined `wasm-bindgen` facade, `isDesktopOnly:
  false`.** It is the only shape that reaches mobile and the only one that
  needs nothing installed outside Obsidian. Keep `main.js` under 5 MB if the
  facade allows it, because that is the Sync Standard cap and the difference
  between "works everywhere" and "works everywhere except Synced vaults"
  [36][39].
- **A separate `upyesp/epher-obsidian` repository**, with `manifest.json` at
  its root and bare `x.y.z` tags. The monorepo cannot host it without moving
  the plugin manifest to the repository root and colliding with the train's
  `v` tags.
- **Reading view first, Live Preview second.** Ship the fence renderer, then
  the CM6 extension; do not assume the processor runs in Live Preview until
  a prototype shows it, because the docs do not promise it [11][12].
- **Do not take the LSP route for the marketplace plugin.** It is
  desktop-only, needs a user-installed binary, and Tinymist's own README
  documents why downloading it is not allowed [43].
- **Expect review friction on two points**: the obfuscation scan of a
  multi-MB bundle, and build verification of a Rust-produced artifact. Both
  have passing precedents (TikZJax Next) but neither is documented, so plan a
  preview scan ("Review branch") before the first release [9][39].

The decision this note supports is therefore not "can it be done" but "is a
second engine embedding worth it". The reuse route above can keep the fence
grammar and the analysis in Rust, so the cost is a facade and a rendering
client, not a fourth engine. ADR-0066 chose one server, thin clients [59];
an Obsidian plugin that embeds `epher-core` (or `epher-lsp`'s analysis half)
instead of speaking LSP is still a deliberate exception, and it should be
recorded as one.

## Sources

All fetched 2026-12-08. Repository paths are at commit `3153055`.

1. Obsidian developer docs, "Submit your plugin": https://docs.obsidian.md/Plugins/Releasing/Submit+your+plugin
2. Obsidian developer docs, "Plugin guidelines": https://docs.obsidian.md/Plugins/Releasing/Plugin+guidelines
3. Obsidian developer docs, "Developer policies": https://docs.obsidian.md/Community+directory/Developer+policies
4. Obsidian developer docs, "Submission requirements for plugins": https://docs.obsidian.md/Community+directory/Submission+requirements+for+plugins
5. Obsidian developer docs, "Manifest": https://docs.obsidian.md/Reference/Manifest
6. Obsidian developer docs, "Versions": https://docs.obsidian.md/Reference/Versions
7. Obsidian developer docs, "Community directory": https://docs.obsidian.md/Community+directory
8. Obsidian developer docs, "Set up and claim": https://docs.obsidian.md/Community+directory/Set+up+and+claim
9. Obsidian developer docs, "Manage your plugin or theme": https://docs.obsidian.md/Community+directory/Manage+your+plugin+or+theme
10. Obsidian developer docs, "Frequently asked questions" (scanner sections, build command, ignore list): https://docs.obsidian.md/Community+directory/Frequently+asked+questions
11. Obsidian developer docs, "Markdown post processing": https://docs.obsidian.md/Plugins/Editor/Markdown+post+processing
12. Obsidian developer docs, "Editor extensions": https://docs.obsidian.md/Plugins/Editor/Editor+extensions
13. Obsidian developer docs, "Decorations": https://docs.obsidian.md/Plugins/Editor/Decorations
14. Obsidian developer docs, "Communicating with editor extensions": https://docs.obsidian.md/Plugins/Editor/Communicating+with+editor+extensions
15. Obsidian developer docs, "Mobile development": https://docs.obsidian.md/Plugins/Getting+started/Mobile+development
16. Obsidian developer docs, "Optimize plugin load time": https://docs.obsidian.md/Plugins/Guides/Optimize+plugin+load+time
17. Obsidian developer docs, "Manage plugin lifecycle" (WASM instances): https://docs.obsidian.md/Plugins/Guides/Manage+plugin+lifecycle
18. Obsidian developer docs, "Release your plugin with GitHub Actions": https://docs.obsidian.md/Plugins/Releasing/Release+your+plugin+with+GitHub+Actions
19. Obsidian API reference, `Plugin.registerMarkdownCodeBlockProcessor`: https://docs.obsidian.md/Reference/TypeScript+API/Plugin/registerMarkdownCodeBlockProcessor
20. Obsidian API reference, `Plugin.registerEditorExtension`: https://docs.obsidian.md/Reference/TypeScript+API/Plugin/registerEditorExtension
21. Obsidian API reference, `editorLivePreviewField`: https://docs.obsidian.md/Reference/TypeScript+API/editorLivePreviewField
22. Obsidian API reference, `loadPrism`: https://docs.obsidian.md/Reference/TypeScript+API/loadPrism
23. `obsidian` npm typings 1.16.0, `obsidian.d.ts` (signatures, `MarkdownPostProcessorContext`, `MarkdownSectionInformation`, `HoverPopover`, absence of "inlay" and "diagnostic"): https://unpkg.com/obsidian@1.16.0/obsidian.d.ts
24. `obsidian` npm package 1.16.0, `package.json` (CodeMirror peer dependencies 6.7.6 and 6.43.13): https://unpkg.com/obsidian@1.16.0/package.json
25. `obsidianmd/obsidian-sample-plugin` at `9bb372b`: `manifest.json`, `package.json`, `esbuild.config.mjs` (CM6 externals), `versions.json`, `AGENTS.md`: https://github.com/obsidianmd/obsidian-sample-plugin/tree/9bb372bc7f23d8b0e3cf0e2f3bb4c6ef26e63b34
26. `obsidianmd/obsidian-releases` at `f0a1e7b`, `README.md` (installer downloads three files, `versions.json`, `plugin-review.md` pointer): https://github.com/obsidianmd/obsidian-releases/blob/f0a1e7b97cfa266ec42b057e1cba3970bd735871/README.md
27. `obsidianmd/obsidian-releases` at `f0a1e7b`, `community-plugins.json` (11,421 entries, `repo` only): https://github.com/obsidianmd/obsidian-releases/blob/f0a1e7b97cfa266ec42b057e1cba3970bd735871/community-plugins.json
28. `obsidianmd/obsidian-releases` at `f0a1e7b`, `community-plugin-stats.json` (11,383 entries; download counts): https://github.com/obsidianmd/obsidian-releases/blob/f0a1e7b97cfa266ec42b057e1cba3970bd735871/community-plugin-stats.json
29. `obsidianmd/obsidian-releases` at `f0a1e7b`, `.github/workflows/plugin-stat.yml` (stats mirrored from community.obsidian.md): https://github.com/obsidianmd/obsidian-releases/blob/f0a1e7b97cfa266ec42b057e1cba3970bd735871/.github/workflows/plugin-stat.yml
30. `obsidianmd/eslint-plugin` at `a998a59`: https://github.com/obsidianmd/eslint-plugin/tree/a998a5992b7bf9b6f3e0fe1e61a3ad180546f4a5
31. Obsidian help, "Community directory" (listing anatomy, Scorecard contents): https://help.obsidian.md/community-directory
32. Obsidian help, "Plugin security" (automated scanning, manual reviews, scorecard): https://help.obsidian.md/plugin-security
33. Obsidian help, "Publish limitations" (code-block plugins do not work in Publish): https://help.obsidian.md/publish/limitations
34. Obsidian help, "Views and editing mode" (Live Preview reveals syntax at the cursor; code block syntax): https://help.obsidian.md/edit-and-read
35. Obsidian help, "Community plugins" (no automatic updates): https://help.obsidian.md/community-plugins
36. Obsidian help, "Sync plans and storage limits" (5 MB per file on Standard, 200 MB on Plus): https://help.obsidian.md/sync/plans-and-storage-limits
37. Obsidian help, "Sync settings and selective syncing" (community plugin lists are opt-in): https://help.obsidian.md/sync/sync-settings-and-selective-syncing
38. Live listing, TikZJax (65,786 downloads; 7,861,284-byte `main.js`; Scorecard Caution, 395 issues, scans "not available"): https://community.obsidian.md/plugins/obsidian-tikzjax
39. Live listing, TikZJax Next (12,237,917-byte `main.js`; "No obfuscated code detected", attestation verified, build reproduced byte-for-byte, 5 MB Sync warning): https://community.obsidian.md/plugins/tikzjax-next
40. Live listing, Tasks (4.7M downloads; Scorecard Caution, 50 issues): https://community.obsidian.md/plugins/obsidian-tasks-plugin
41. Live listing, Dataview (5.4M downloads; Scorecard Risks, 386 issues): https://community.obsidian.md/plugins/dataview
42. Live listing, Tinymist (3,145 downloads; Satisfactory): https://community.obsidian.md/plugins/tinymist
43. `wilfriedago/obsidian-tinymist` at `4e0eb17`, `README.md` (user-installed server; "never downloads or updates it"; policy reason): https://github.com/wilfriedago/obsidian-tinymist/blob/4e0eb179ddee12ee4ba1243939c803cb135c10ac/README.md
44. `dfceo/obsidian-stp-viewer` at `e91c7e5`, `README.md` (manual install; separate `.wasm` asset): https://github.com/dfceo/obsidian-stp-viewer/blob/e91c7e529ee4b52dd849662f7a2582d12c7b248f/README.md
45. `blacksmithgu/obsidian-dataview` at `5ad0994`: `manifest.json` (`isDesktopOnly: false`), release 0.5.70 assets, `main.js` (`registerMarkdownCodeBlockProcessor`, `registerEditorExtension`): https://github.com/blacksmithgu/obsidian-dataview/tree/5ad0994ff384cbb797de382e7edff2388141b73a
46. `obsidian-tasks-group/obsidian-tasks` at `57b1fcb`: `manifest.json`, release 8.7.0 assets, `main.js` (`tasks` fence, `registerEditorExtension`): https://github.com/obsidian-tasks-group/obsidian-tasks/tree/57b1fcb08b3261388c667c818e1e8009ff9931e9
47. `silentvoid13/Templater` at `006dc61`: `manifest.json` (`isDesktopOnly: false`, no fence processor): https://github.com/silentvoid13/Templater/tree/006dc61f64902dc9c72cad15c26b988576339719
48. `twibiral/obsidian-execute-code` at `1ad683d`: `manifest.json` (`isDesktopOnly: true`), release 2.1.2, `main.js` (`require("child_process")`): https://github.com/twibiral/obsidian-execute-code/tree/1ad683d7b2013554c3863d9e843f9fd3b116c7c0
49. `Taitava/obsidian-shellcommands` at `5e82422`: `manifest.json` (`isDesktopOnly: true`), release 0.23.0, `main.js` (`require("child_process")`): https://github.com/Taitava/obsidian-shellcommands/tree/5e824229b246e180a1c06a3333184197aa3e7c07
50. `artisticat1/obsidian-tikzjax` at `1d1f084`: `manifest.json` (`isDesktopOnly: false`), release 0.5.2 (`main.js` 7,861,284 bytes), `main.js` (`tex.wasm.gz`, pako inflate): https://github.com/artisticat1/obsidian-tikzjax/tree/1d1f0844bd918e09e7eac081f86a70ba28635301
51. `JackVinati/tikzjax-next` at `b707fbc`: `manifest.json` (`isDesktopOnly: false`), release 0.2.3 (`main.js` 12,237,917 bytes): https://github.com/JackVinati/tikzjax-next/tree/b707fbcace1502caa02214850b81fe003aac6d0c
52. `geeknees/obsidian-ruby-wasm-plugin` at `cb58f8c`: `manifest.json` (`isDesktopOnly: false`), release 0.0.2, `main.js` (jsDelivr `ruby.wasm` URL): https://github.com/geeknees/obsidian-ruby-wasm-plugin/tree/cb58f8cd52125e7ee24a4423aad0915eb795daf4
53. `atliuhui/obsidian-duckdata` at `21548d5`: `manifest.json` (`isDesktopOnly: true`, DuckDB-WASM), release 0.1.2: https://github.com/atliuhui/obsidian-duckdata/tree/21548d5ffdacc592454a53079e9e29acdf38b9aa
54. `yllucsyeoj/quackblocks` at `50b64b3`: `manifest.json` (`isDesktopOnly: true`), release 1.0.2, `main.js` (jsDelivr): https://github.com/yllucsyeoj/quackblocks/tree/50b64b30fb1d948ee04f09eda5810a8e9a260aa6
55. `dartungar/obsidian-mermaid` (Mermaid Tools) at `1c92516`: `manifest.json` (`isDesktopOnly: false`): https://github.com/dartungar/obsidian-mermaid/tree/1c925160b8c9d399be6b3517c3dfdbcb912f18d4
56. `biehenjia/onyx` at `bce786a`: `manifest.json` (`isDesktopOnly: true`, "language servers"): https://github.com/biehenjia/onyx/tree/bce786ab9afc10cf333b4a20b56965385e82ef4f
57. CodeMirror 6 reference: `Decoration` widgets, `hoverTooltip`, `gutter`, `@codemirror/lint`: https://codemirror.net/docs/ref/#view.Decoration%5Ewidget and https://codemirror.net/docs/ref/#lint
58. ADR-0088, "the language server reads epher code blocks inside markdown": `docs/adr/0088-the-language-server-reads-epher-code-blocks-inside-markdown.md`
59. ADR-0066, "IDE extensions speak one LSP server": `docs/adr/0066-ide-extensions-speak-one-lsp-server.md`
60. `crates/lsp/src/markdown.rs` (fence grammar, tilde fences, trailing info, tests): `crates/lsp/src/markdown.rs`
61. `crates/core/src/lib.rs` (`Session`, `parse_script_with_spans`, `run_all`, `evaluate`, `evaluation_trace`, `StatementOutcome`, `Span`): `crates/core/src/lib.rs`
62. `docs/research/markdown-math-code-block-extensions.md` (VS Code fence extensions; epher fence scanner behaviour)
63. `docs/research/ide-extensions-roadmap.md` (one-server plan, per-client limits)
64. `clients/vscode/package.json` (activation events, TextMate injection grammar) and `clients/vscode/server/epher-lsp.wasm` (2,761,716 bytes, WASI)
65. `.github/workflows/release.yml` (dispatched train, `v`-prefixed tags, never re-pointed)
66. `crates/web/Cargo.toml` and the web wasm figures (4,755,144 bytes, 1,680,687 gzipped, as recorded in the repo's prior analysis)
67. Obsidian help, "Basic formatting syntax" (code blocks are three or more backticks or tildes): https://help.obsidian.md/syntax
68. Obsidian help, "Advanced formatting syntax" (Mermaid fences; MathJax via `$$` and `$`): https://help.obsidian.md/advanced-syntax
69. `.github/workflows/vscode-publish.yml` (`cargo build -p epher-lsp --target wasm32-wasip1-threads --release`)
