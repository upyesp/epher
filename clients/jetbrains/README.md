# epher for the JetBrains IDEs

The epher calculator language in IntelliJ IDEA, PyCharm, WebStorm,
GoLand, CLion, PhpStorm, RubyMine, DataGrip, Rider, and RustRover:
syntax highlighting with bracket matching, a diagnostic for every
broken statement, the answer rendered inline next to every statement
that produces one, hover with canonical signatures, completion for the
catalog and your own names, and the shared snippets.

The plugin is a thin shell (ADR-0066). All understanding lives in
`epher-lsp`, the shared language server, which the plugin downloads on
first use and caches.

## Supported IDEs

2024.2 or newer of the commercial JetBrains IDEs: IntelliJ IDEA
Ultimate, PyCharm Professional, WebStorm, PhpStorm, RubyMine, CLion,
DataGrip, GoLand, Rider, and RustRover. The platform's built-in LSP
client ships only in the commercial IDEs, so IntelliJ IDEA Community
and Android Studio cannot load this plugin.

## Install from disk

1. Download `epher-jetbrains.zip` from the epher release page (do not
   unpack it).
2. Open Settings (Preferences on macOS), then Plugins.
3. Open the gear menu in the Plugins page and pick "Install Plugin
   from Disk".
4. Choose the zip and restart the IDE.

JetBrains Marketplace publication comes later; the website page and
the release assets are the distribution until then.

## First use

Opening a `.epher` file triggers a one-time download of the
`epher-lsp` build for your platform (about 4 to 6 MB):

- URL: `https://github.com/upyesp/epher/releases/download/v<plugin
  version>/epher-lsp-<target>`; a plugin update re-fetches a matching
  server.
- Targets: `linux-x86_64`, `linux-aarch64`, `macos-aarch64`
  (gzipped), `windows-x86_64` (zip with the exe at the archive root).
- Cache: the IDE's system directory, `epher/bin`, with a
  `server-version` marker, so the download happens once.

First activation needs the network once. If the download fails, the
error is reported cleanly and editing still works through the TextMate
baseline; only the live features are missing. Reopening the file (or
restarting the IDE) retries.

## The features

- **Highlighting**: the shared TextMate grammar (baseline spelling)
  plus semantic tokens from the server, so `i`, unit suffixes, and
  functions color by meaning.
- **Bracket matching**: from the grammar's language configuration.
- **Inline evaluation**: the server re-evaluates the whole file on a
  short debounce and the answers render above the statements that
  produce them.
- **Diagnostics**: parse and evaluation errors arrive as squiggles
  under the offending spans.
- **Completion**: the function catalog, your own names, and the
  server's snippet suggestions.
- **Hover**: canonical signatures and descriptions from the catalog.
- **Snippets**: the shared snippets ship as native live templates
  (type `def`, `for`, `solve`, and friends, then Tab).

### epher inside markdown

A markdown document that carries epher code fences is a script too
(ADR-0088): the server projects the document's epher fences into one
virtual script, and the inline answers, diagnostics, completion, and
hover work in the document's own coordinates. Prose-only markdown
stays untouched.

The run road widens with it: the Tools action, the gutter play icon,
and the run configurations all appear over a markdown file that
carries at least one epher fence with content, and the transcript
lands in the same results pane.

One platform fact to know about fence coloring: the IDE's markdown
plugin colors code fences through TextMate bundles only from 2026.2
onward (the fence resolver there matches our bundle's `.epher`
extension and `source.epher` scope, so no configuration is needed).
On 2024.2 through 2025.3 the fences keep the markdown editor's plain
look while every other feature works.

## Run a script and the results pane

Tools ▸ Run Epher Script (also in the editor's context menu, enabled
for `.epher` files) runs the whole file and opens the **epher
results** tool window on the right (ADR-0069): every statement's
answer or error as a row anchored to its source line, and every 2D or
3D graph the run produced inlined below them. Statements that print
nothing are not rows; the pane is the script's output, not a
re-reading of the script. Rows carry the result pane's presentation
(ADR-0078): setup echo dim, the answer emphasized, ✓/✗ on checks,
matrices as grids, long lists folded behind a button. Each graph
wears the IDE theme's palette and paints it as its own canvas
(ADR-0102), so the picture keeps its contrast on the pane's background
whatever theme the IDE runs. Where the IDE
lacks the embedded browser, the same tiers render as plain Swing
rows.

The play icon in the editor's title bar and the Run menu are wired to
the same road: the plugin registers an `epher` run configuration type,
so a `.epher` file in the editor is natively runnable. Ctrl+Shift+F10
over an open script (or the play icon, or Run ▸ Run) creates a run
configuration named after the script and runs it; the transcript;
every statement's answer or error as a console line, then the count of
graphs; lands in a run tab in the Run tool window. The Tools action
and the results pane are unchanged and remain the way to see graphs;
both roads speak the same one-shot `epher-lsp` session.

A run does not reuse the inline-hints session: the platform's built-in
LSP client exposes no raw server handle, so each run starts its own
short-lived `epher-lsp` process, hands it the buffer's current text,
asks for the run, and shuts it down again. The binary is the one
already downloaded and cached for first use; nothing new is fetched.

The pane renders with the platform's embedded browser (JCEF). Where a
runtime has no JCEF, the pane degrades to a plain Swing text pane: the
same rows, and each graph written to a temporary SVG file whose path
is listed as a clickable line, opened with the system viewer.

Clicking a row to reveal the statement in the editor is a planned
follow-up; the VS Code pane has it, the JetBrains pane not yet.

## The shared assets

Everything the plugin knows about epher is a copy of the shared
sources; never edit the copies:

- `epher-bundle/syntaxes/epher.tmLanguage` is generated from
  `clients/shared/epher.tmLanguage.json` (the JetBrains TextMate
  plugin reads the plist form, the VS Code pilot reads the JSON form):

      python3 scripts/json2plist.py \
          clients/shared/epher.tmLanguage.json \
          src/main/resources/epher-bundle/syntaxes/epher.tmLanguage

- `epher-bundle/language-configuration.json` mirrors
  `clients/vscode/language-configuration.json` (comments, brackets,
  folding), packaged with the grammar as a TextMate bundle in VS Code
  layout.
- `liveTemplates/epher.xml` ports `clients/shared/epher-snippets.json`
  to IntelliJ live templates (the TextMate plugin's own snippet
  loading is internal at 2024.2, so the bundle ships none).

## Building

Requires a JDK 21 and Gradle 9.0.0 or newer (no wrapper is committed;
CI pins the Gradle version via `gradle/actions/setup-gradle`). The
build compiles against IntelliJ IDEA Ultimate 2024.2.4, because the
LSP API classes only exist in the commercial distributions, and it
downloads that IDE on first run, roughly 1.3 GB.

    gradle buildPlugin

The plugin zip lands in `build/distributions/`. CI packages it under
the stable name `epher-jetbrains.zip` for the release and the staging
draft. The plugin version is the epher release train's version
(ADR-0073): `build.gradle.kts` carries it as the build default,
`scripts/train` rewrites it, and CI passes `-PpluginVersion=<version>`
so the packaged version always matches the release it pairs with.

## Status

Stage five of the ADR-0066 plan, after the VS Code pilot. Versions are
locked to the epher release train (ADR-0073): the plugin carries the
train version and downloads the server from the release of that
version; if that release cannot be resolved, it falls back to the
train version baked into the build (ADR-0066: an extension update
re-fetches a matching server). Each release train publishes the plugin
to JetBrains Marketplace (`jetbrains-publish.yml`).
