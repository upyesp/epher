# ADR-0069: The language server runs scripts, and every editor shows the results

Date: 2026-09-19

Status: Accepted. Goal set by the user: the epher IDE extensions support
the execution and debugging of epher scripts, with a results pane in the
IDE that can show long results, 2D graphs, 3D graphs, and other plot
types.

## Context

The extensions today are editors-only. The language server (epher-lsp,
the same wasm build inside every editor's extension) evaluates each
statement to produce the inline answers, diagnostics, hover, and
completions, but nothing runs the script as a whole: running an epher
script still means leaving the editor for a terminal.

The pieces the goal needs already exist and are already inside the
language server's build:

- the statement evaluator that produces the inline answers
  (`Document::inlay_hints` in crates/lsp walks and evaluates the
  document with the same engine the calculator ships);
- the SVG renderers (`graph_svg`, `graph3d_svg`, and the data plots in
  crates/core), which the web app and the GUI call for 2D, 3D, and
  statistical plots.

## Decision

1. **Execution lives in the language server.** A custom LSP request
   (`epher/run`) runs the whole document through the same evaluator the
   inline hints use and returns structured results: per-statement
   answers and errors anchored to their lines, plus every graph
   statement's plot as an SVG captured in memory (the existing
   `graph save file.svg` syntax stays untouched). One implementation in
   the language server; every editor that speaks LSP with us gets
   execution without new native dependencies or new binaries.
2. **VS Code gets the results pane first.** A webview panel beside the
   editor: statement results grouped by line, errors linked back to the
   source, SVG graphs rendered inline and zoomable. A CodeLens "Run"
   above the first statement, plus a command and keybinding, triggers
   it.
3. **Other editors get text-first results.** Neovim, Vim, Emacs, and
   Sublime run the same LSP request and show the text results in a
   scratch or floating buffer; graphs are written to temporary SVG
   files and opened with the system viewer. JetBrains and Eclipse take
   the VS Code shape where their UI toolkits allow it; Zed within its
   extension API's limits. No editor's extension ships worse results
   than it ships today.
4. **Debugging is a later phase, honestly named.** Real stepping
   (breakpoints, step over, inspect) needs a Debug Adapter Protocol
   implementation and engine instrumentation for statement boundaries;
   a release of its own, with its own ADR. This ADR covers run plus
   results; nothing here blocks DAP later.
5. **The marketplace listing names the download and the scripts.** The
   extension README (which is the listing body) now also says:
   "Download the epher calculator, and a large selection of ready-made
   scripts from epher.org."

## Consequences

- The language server's run request is the single execution surface;
  editor extensions stay thin (commands and views, no evaluation logic
  duplicated per editor).
- No new engine work is needed for graphs: the renderers are already
  shared and already compiled into the wasm build.
- The results pane is the IDE home for outputs the inline hints cannot
  hold: long tables, multi-line dumps, and every plot type.
- Phasing: milestone 1; the LSP run request plus the VS Code results
  pane; milestone 2; the text-first editors; milestone 3; DAP
  debugging.

## Amendment (2026-09-21): every start is the same start

The VS Code client grew two run roads: the play CodeLens ran
`epher/run` itself and opened the results pane, while F5 and Ctrl+F5
went through the run-only debug adapter (added after this ADR, no
amendment until now) and printed the transcript in the Debug Console,
opening the pane only when the run produced graphs. Two roads meant
two experiences for one command, and a text-only run on F5 left the
pane closed; VSCodium installs carrying the older build also showed
the adapter's earliest shape, which echoed statement source instead
of answers.

The amendment collapses the roads into one: every start (the CodeLens,
Ctrl+Enter, the command palette, F5, Ctrl+F5) launches the same
run-only debug session. The adapter sends `epher/run`, streams the
transcript to the Debug Console, and always opens the results pane
beside the editor, graphs or no graphs. The pane registers before the
language server starts, so a run never races its creation, and the
adapter's old "run the play command instead" fallback message is gone.
Other editors are unchanged: this is the VS Code family's client-side
plumbing, not the server contract.

## Amendment (2026-09-21): milestone two; the editors beyond VS Code run

Milestone two is shipped, editor by editor, within each platform's
real limits:

- **JetBrains** takes the VS Code shape. "Run Epher Script" lives in
  the Tools menu and the editor's context menu; a results tool window
  beside the editor renders the same report the VS Code pane does;
  answers and errors anchored to lines, every 2D/3D graph inline;
  through the platform's JCEF browser, with a text-only Swing
  fallback where JCEF is unavailable. The platform's built-in LSP
  client exposes no raw server handle, so a run speaks to its own
  short-lived `epher-lsp` session (initialize, didOpen, `epher/run`,
  shutdown) beside the inline-hints session; the binary is the one
  the plugin already downloads and caches.
- **Visual Studio** gets a Tools-menu command backed by a minimal
  VSPackage and .vsct. The report opens in the IDE's internal browser
  as a tab in the editor well; dockable like any document; carrying
  the same HTML; errors echo to an "epher" Output pane. The same
  one-shot server session drives the run; StreamJsonRpc frames it.
  A true dockable tool window is the named follow-up.
- **Neovim** is text-first, exactly as decision 3 prescribed:
  `:EpherRun` sends the same request through the native LSP client
  and opens a results window beside the script (a float with
  `pane = "float"`); graphs are written under the cache directory as
  SVG and opened with the system viewer; `<CR>` on a result row jumps
  to its statement, and on a graph row reopens the file. Rerunning
  from the results window re-runs the script it belongs to.
- **Zed** stays within its extension API's limits, recorded in its
  README: no commands, no panels, no webviews, so there is no pane to
  fill and no action to register. The live inline answers and
  `epher run script.epher` in Zed's terminal are the honest
  substitute until the API grows a surface. The extension's version
  lock (it downloads tag v<its own version>) is now guarded in CI,
  after riding six releases stale. After the 0.5.47 field reports,
  the optional tree-sitter grammar left the extension too: Zed's
  install-time grammar build (a downloaded wasi-sdk toolchain) fails
  in real environments; the Flatpak sandbox among them; with a bare
  ENOENT that blocks the whole install. The server's semantic tokens
  carry the coloring instead; but Zed ships them disabled by default
  (`semantic_tokens` defaults to "off"), so enabling them in settings
  (`"languages": { "epher": { "semantic_tokens": "full" } }`) is part
  of installing, not an optional refinement; the 0.5.48 field report
  was a fresh install with no colors at all, exactly as Zed defaults.
- **Vim, Emacs, Sublime, and Eclipse** keep the decision-3 floor for
  now; configuration-level clients whose run story follows in a
  later release; nothing about them regressed.

## Amendment (2026-11-05): the run payload carries the result pane's presentation

The result pane's presentation contract (ADR-0078) shipped for the
calculator's two panes; every editor's results surface rendered the
transcript as undifferentiated text, so the tiers, grids, folds,
verdict glyphs, and the answer's emphasis stopped at the extensions'
door. The IDE extensions looked nothing like the calculator they
bundle.

`epher/run` now returns, beside the verbatim `display` every editor
reads today, each display line's pane presentation as wire data: the
line's tier (`setup` / `labeled` / `error`), its display text (prose
drops the `= ` marker per ADR-0078's amendment), its verdict and
trailing unit, its matrix as cells plus column widths, its long list
as elements plus the hidden count, and which statement carries the
run's answer (`answerLine`, the pane's last-line-is-the-answer rule,
judged only over content lines: the run's error displays carry no
`error: ` prefix (the shells add it when they print), so failure
lines stay out of the judgment and their tiers are forced on the
wire). The shaping lives in the shared pane contract
(`epher_core::pane::present_line` / `present_transcript`), so the web
pane, the terminal pane, and the wire payload cannot drift.

- **VS Code** renders the full presentation in its webview: dim
  setup, the answer emphasized and scrolled into view on open, ✓/✗
  glyphs, dimmed units, right-aligned grids, a "+n more" fold, and
  per-row verbatim copy.
- **JetBrains** renders the same shape in its JCEF browser and
  applies the tiers, glyphs, padded grids, and folds in the Swing
  fallback (the toolkit's floor, same as decision 3).
- **Visual Studio** renders the same shape in its self-contained
  results HTML.
- The text-first editors (Neovim, Vim, Emacs, Sublime, Zed, Eclipse)
  keep reading `display` verbatim; the new fields are additive and
  they ignore them.

Copy still sends the transcript verbatim everywhere (ADR-0078's
first rule); the shaped display never feeds a copy path.

## Amendment (2026-11-05): the text-first editors render the wire
## presentation

The previous amendment put the result pane's presentation on the
wire, but the graphical panes were still the only renderers of it:
Neovim, Vim, Emacs, and Sublime printed the verbatim display as
undifferentiated text, so their results surfaces stayed as they
were before ADR-0078 ever shipped. Decision 3's floor ("no editor's
extension ships worse results than it ships today") was met, but
the toolkit's ceiling was nowhere near met.

The four text-first editors that run scripts now render the wire
presentation with each toolkit's own means, with no server change:
- **Neovim** applies the tiers as extmark highlights (the setup
  echo dims to Comment, failures stay ErrorMsg), the answer bold
  with the cursor landing on it when the pane opens; matrices as
  padded grid rows, long lists with their hidden tail behind a
  manual fold, verdict glyphs in the text; `y` yanks the row's
  verbatim output, and a CursorHold float shows the verbatim text
  a wrapped, gridded, or folded row hides.
- **Vim** does the same with window-local `matchaddpos` highlights
  (EpherSetup links to Comment, EpherAnswer is bold), manual folds
  over the hidden tails, and an 8.2 `popup_atcursor` hover.
- **Emacs** faces the tiers (a dim face for setup, `error` for
  failures, `success` for results, the answer bold over `success`),
  hides the hidden tails behind an invisible overlay that `t`
  unfolds, carries the verbatim output as text properties (`w`
  copies it, `help-echo` hovers it), and moves the point to the
  answer. The old bug that printed the error flag's `t` instead of
  the failure text is gone with the rewrite.
- **Sublime** colors the tiers as region scopes (comment dims,
  region.redish fails, region.greenish answers), folds the hidden
  tails with the view's own fold, puts the cursor on the answer,
  and gains **Epher: Copy Statement Verbatim**; region annotations
  (Sublime 4107 and newer) hover the verbatim text where the shaped
  text hides it.

All four wrap plain lines at the wire's soft-break segments to the
pane's width, continuation rows indented under the text, so a long
value never breaks mid-number (ADR-0078 R2); a matrix renders as
the padded grid (R3); a folded list keeps its hidden tail reachable
behind the toolkit's native fold (R3); the answer is emphasized and
the pane opens scrolled to it (R4/R5). Units stay undimmed in the
plain-text surfaces; a monospace row has no second weight for
them. Zed stays where its extension API leaves it (no run surface,
no pane); Eclipse takes this rendering when its run story lands.

Copy still sends the transcript verbatim everywhere; the shaped
display never feeds a copy path.

## Amendment (2026-12-21): Zed's run task, grammar pin, and independent server release

This amendment supersedes three present-tense statements in the
2026-09-21 milestone-two amendment and the 2026-11-05 text-first
amendment: that Zed has no run surface, that Zed's version lock is
guarded in CI, and that the optional tree-sitter grammar left the
extension.

- **Run surface.** Zed has no extension-API commands, panels, or
  webviews, so there is no pane to fill and no extension command to
  register. Its language-extension task templates do expose the
  language's run task: an `.epher` buffer offers a runnable indicator
  and the task `epher: run current file`, which runs
  `epher <current file>` in Zed's integrated terminal (the CLI takes
  the script path directly, with no `run` subcommand). The task
  ships in the extension's language directory
  (`languages/epher/tasks.json` and `runnables.scm`), not as a
  user-local Zed tasks file. It needs the `epher` CLI on PATH; the
  live inline answers come from the extension's language server and
  need no CLI.
- **Grammar and color.** The extension declares `[grammars.epher]` in
  `clients/zed/extension.toml`, pinned to
  `https://github.com/upyesp/tree-sitter-epher` at rev
  `be8433c35d7eab04b99fa55f997f5c1dab1c9adc`, and ships
  `languages/epher/semantic_token_rules.json` for the custom `unit`
  semantic token type. Zed's registry packaging compiles the declared
  grammar with its own wasi-sdk; a dev-extension install resolves
  wasi-sdk locally (the 0.5.47 field report still applies to dev
  installs). Semantic tokens still refine the grammar coloring and are
  enabled with `"languages": { "epher": { "semantic_tokens": "full" } }`.
- **Server release and version lock.** The 2026-09-21 sentence that
  Zed's version lock "downloads tag v<its own version>" and was guarded
  in CI is superseded (ADR-0066 as amended 2026-12-21). The Zed
  extension resolves the newest non-prerelease `epher-lsp` release at
  runtime, independent of its own crate and registry version; its
  cache directories follow the server release version and older server
  versions are pruned; a valid cached server starts offline and falls
  back when the release lookup fails or the platform asset is missing,
  with a 24-hour freshness-marker recheck for newer server releases.
  Its own version is an independent strict-semver registry version;
  `scripts/check-version-lock` checks that `extension.toml` and
  `Cargo.toml` carry strict `x.y.z` semver and agree (the registry
  rule that it never decrease is not a repository CI check). Other
  clients' version locks are unchanged.

**2026-12-28, by the ADR-0073 amendment: the version sentences above
are superseded.** The Zed extension is a train copy again: its
manifests carry the epher release version, and
`scripts/check-version-lock` requires it. Everything else in this
amendment stands.
