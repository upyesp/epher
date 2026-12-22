# epher for Sublime Text

**epher** is a calculator language: you write ordinary math, with units
that convert, and every statement's answer appears inline, right next
to the line that produced it. The package is called `LSP-epher`
because the LSP package resolves its client configuration by that
name.

Edit text files with an extension of type '.epher', such as 'triangle.epher'.

Download the [epher calculator](https://epher.org), and a large
selection of [ready-made scripts](https://epher.org/scripts.html) from
epher.org.

![A script computing Earth's circumference, the discriminant of a quadratic, and a speed converted from miles to kilometers per hour, each line's answer shown inline](https://github.com/upyesp/epher/raw/HEAD/clients/sublime/images/editor.png)

![The demo script typed live, each line's answer appearing as it completes](https://github.com/upyesp/epher/raw/HEAD/clients/sublime/images/demo.gif)

Type a formula and the answer is already there. No runnable repl in a
side panel, no print statements: the editor *is* the calculator.

## What you get

- **Answers inline**: each statement's result renders next to its
  line: `x = 40 + 2` shows `= 42`. The LSP package renders inlay hints
  off by default; the settings section below turns them on.
- **Units that convert**: `6371 km`, `55 mile/hr`, `30 deg` are
  quantities, not comments. `speed in km/hr` converts; the answer
  carries the right unit.
- **Live diagnostics**: syntax errors point at the exact token, and
  evaluation errors carry the same message the epher calculator shows.
- **Hover signatures**: hover any name for its canonical signature;
  your own functions show their definitions, catalog functions show
  their docs.

![Hovering a defined name shows its signature and definition](https://github.com/upyesp/epher/raw/HEAD/clients/sublime/images/hover.png)

- **Completion**: the whole catalog (math, astronomy, statistics),
  your own definitions, keywords, and snippets for the common
  statement shapes.

![Completion offers a catalog name with its documentation](https://github.com/upyesp/epher/raw/HEAD/clients/sublime/images/completion.png)

- **Highlighting**: the shared TextMate grammar colors the epher
  syntax before the server even attaches: comments, strings, numbers,
  the keywords, and the conservative unit rule. Semantic-token
  coloring from the server is off by default and needs the two steps
  under Settings; custom color schemes need one extra rule.
- **Running scripts**: **LSP-epher: Run Script** in the command
  palette (there is no keybinding out of the box: see the suggested
  one under Settings). The results view beside the script lists one
  row per statement, rendered with the result pane's presentation:
  setup echo dim, failures red, verdict glyphs (✓/✗), matrices as
  padded grids, long lists folded, and the run's answer green, with
  the cursor on it; hovering a row whose shaped text hides it shows
  the verbatim output, and **Epher: Copy Statement Verbatim** yanks
  the row's verbatim output (copy never sees the shaped text). Every
  graph the run produced is written as an SVG file under the package
  storage and opened with the system viewer; each file paints its own
  dark canvas (ADR-0102), so it is legible in any viewer, light or
  dark.
- **Unsaved tabs**: a buffer that has never been saved works like a
  file, diagnostics, answers, completion and the run command
  included, as long as its syntax is epher.

![The results view after a run, with the per-statement transcript and the graph path](https://github.com/upyesp/epher/raw/HEAD/clients/sublime/images/results.png)

## Install

From Package Control, once the package is listed:

1. Open the command palette and run **Package Control: Install
   Package**.
2. Search for **LSP** and install it. This is a real manual step:
   Package Control has no way for one package to install another
   (dependencies there are Python libraries, not packages), so LSP is
   never pulled in for you.
3. Search for **LSP-epher** and install it.

On first use the package fetches the **epher-lsp** server for your
platform into its Package Storage and starts it for epher views;
there is nothing else to install. See "The server binary" below for
the manual route, should you prefer to manage it yourself.

From this repository, today: copy or symlink this directory into your
`Packages` folder under the name `LSP-epher` (a direct child of
`Packages`, not inside `User`):

- linux: `~/.config/sublime-text/Packages/LSP-epher`
- macOS: `~/Library/Application Support/Sublime Text/Packages/LSP-epher`
- windows: `%APPDATA%\Sublime Text\Packages\LSP-epher`

Then install the **LSP** package from Package Control. Open any
`.epher` file: Sublime applies the syntax automatically (the grammar
carries `fileTypes`), and the LSP package reads
`LSP-epher.sublime-settings`, downloads the server on first start,
and attaches it to epher views.

## The server binary

By default the package manages the binary itself: on the first server
start it downloads `epher-lsp` for your platform from the matching
[epher release](https://github.com/upyesp/epher/releases/latest) into
its Package Storage, unpacks it, and points the client at that copy.
When the package updates, the next start fetches the matching server.
The download is made by the plugin, not a browser, so it carries no
quarantine mark and macOS opens it without asking; this is the whole
reason the default route exists.

To manage the binary yourself instead, set `command` in
`LSP-epher.sublime-settings` (Packages/User or the package file): the
package then never downloads anything and starts what you configured.

```json
{ "command": ["/usr/local/bin/epher-lsp"] }
```

The manual route, for a PATH install:

```sh
# linux x86_64 (arm64 and macos-aarch64 analogous)
curl -LO https://github.com/upyesp/epher/releases/latest/download/epher-lsp-linux-x86_64.gz
gunzip epher-lsp-linux-x86_64.gz && mv epher-lsp-linux-x86_64 ~/.local/bin/epher-lsp
chmod +x ~/.local/bin/epher-lsp

# windows (powershell): epher-lsp-windows-x86_64.zip -> epher-lsp.exe
```

A file saved by `curl` runs anywhere; the same file saved by a
**browser** on macOS carries a quarantine mark that Gatekeeper
enforces, and an unsigned binary is refused with "Apple could not
verify". If that happened, unblock the file once:

```sh
xattr -d com.apple.quarantine ~/.local/bin/epher-lsp
```

or use System Settings, Privacy & Security, "Allow Anyway". The
package's own download never hits this.

Everything runs on your machine after that one download.

## Settings

The settings file (`LSP-epher.sublime-settings`) carries the client
configuration; the interesting keys:

- `command`: the server binary, managed by default (see above) or a
  path you own.
- `selector`: the views the client attaches to, `source.epher` by
  default.
- `schemes`: `file` and `buffer`, so unsaved tabs work too.

### Markdown opt-in (ADR-0088)

Epher code fences inside markdown files can be a script too. Change
the selector to:

```
"selector": "source.epher, text.html.markdown"
```

and markdown views join the session: live diagnostics, inline
answers, hover, completion, and **LSP-epher: Run Script** through the
document's epher fences. The run command itself stays fence-gated: a
markdown view runs only when it carries an epher fence with content,
so prose-only markdown (any README) stays untouched even opted in.
The server receives the view's syntax-derived language id, which is
"markdown" for markdown views, exactly the kind the server projects
on. The selector matches the default Markdown syntax's root scope
(`text.html.markdown`); other markdown packages work when they keep
that scope as an ancestor.

The LSP package ships inlay hints off, so the inline answers need one
setting in `Packages/User/LSP.sublime-settings`:

```json
{ "show_inlay_hints": true }
```

If the answers still do not appear, run **LSP: Toggle Inlay Hints**
once from the command palette in that window. The per-window flag is
what drives the phantom set in current LSP builds.

### Semantic highlighting

Semantic-token coloring is also off by default. In the same file, add:

```json
{ "semantic_highlighting": true }
```

LSP adds the rule that semantic tokens need to the built-in color
schemes itself. With a custom color scheme, add it to that scheme
(**UI: Customize Color Scheme**) or the tokens render with the
background they already have:

```json
{
  "rules": [
    { "scope": "meta.semantic-token", "background": "#00000101" }
  ]
}
```

Two known LSP limitations apply: with `highlight_line` enabled there
are visible artifacts on highlighted lines, and bold or italic font
styles do not apply to semantic regions.

### Suggested keybinding

This package deliberately ships no keybinding, so nothing of yours
gets shadowed. To run a script from the keyboard, open
**Preferences: Key Bindings** from the Command Palette and add:

```json
[
  {
    "keys": ["ctrl+alt+r"],
    "command": "lsp_epher_run",
    "context": [{ "key": "selector", "operand": "source.epher" }]
  }
]
```

`ctrl+alt+r` is unbound in Sublime Text 4's default keymaps on Linux,
macOS and Windows.

## Requirements

- Sublime Text 4 (build 4132 or newer, the floor the LSP package
  sets).
- The LSP package from Package Control, installed separately (see
  Install), version 2.11 or newer: the client uses LSP's `LspPlugin`
  API, introduced in that release.
- Nothing else: the server binary downloads itself on first start.
  Managing it by hand is optional (see "The server binary").

## Data and telemetry

None. Everything evaluates on your machine.

## License

[MIT](https://github.com/upyesp/epher/blob/main/LICENSE)

---

## Maintainer note (not part of the listing copy)

Package Control renders the README of the standalone
`upyesp/LSP-epher` repository. Everything above this divider is the
listing copy; the sync copies just that part to the repository's
`README.md`. The package root is assembled from this folder and must
stay flat:

- `plugin.py`, `LSP-epher.sublime-settings`,
  `LSP-epher.sublime-commands`
- `epher.tmLanguage` (regenerated from `clients/shared` by
  `sync-assets.py`)
- `README.md` (the listing copy above) and `LICENSE`
- `.python-version` containing `3.8`, so the plugin loads on the
  modern host like the other LSP-* packages

No keymap ships, on the LSP team's review: a package should not bind
keys, and the earlier ctrl+c ctrl+c binding shadowed Copy. The
suggested binding lives in the README instead.

The server download is keyed to the client's version (ADR-0066, the
extension version keys the server URL): `_SERVER_VERSION` in
`plugin.py` is the train version, and `listing/assemble-repo.sh`
rewrites it from `SUBLIME_SERVER_VERSION` (set by
`.github/workflows/sublime-publish.yml` from the v-tag) when the
package repository is assembled. Local assemblies keep the in-tree
value; the plugin's latest-release fallback covers an assembly tested
ahead of its tag.

The `Main.sublime-menu` entry sits flat, the way every sibling LSP
package does it: the `LSP-epher` entry opens `edit_settings` directly,
with no submenu of its own. The package reviewer's settings-menu check
prefers a `Settings` entry nested inside the package node and will keep
warning about the flat shape; the maintainer's note and the sibling
convention win, and the warning is warn-only.

The Package Control entry lives in `sublimelsp/repository`, with
`"tags": true`, so each `v<version>` train tag becomes a release
within about an hour. See
`docs/research/sublime-packagecontrol-publishing.md` for the full
picture.

## Lint and type checks

The plugin is type-checked and linted on change by
`.github/workflows/sublime-lint.yml` (ruff + pyright, driven by
`pyproject.toml` here), so a breakage like the one #126 fixed is
caught in this repo before the next train ships it to the channel.
The pins in that workflow are exact and moved by hand: the `sublime`
stubs wheel moves independently of this repo (its 1.4200.0b2 beta was
once removed from PyPI entirely) and a third-party release should
never break the build by surprise.

To run both checks locally, install the same three packages into any
Python 3.8+ environment and run from this directory (`pyproject.toml`
carries the tool configuration):

    pip install ruff==0.17.0 pyright==1.1.414 sublime-text-stubs==1.4200.0
    ruff check .
    pyright

The `sublime-text-stubs` wheel (SublimeText/sublime-text-stubs) is
what makes pyright worth running: without it, `reportMissingImports =
"none"` (there to tolerate the `LSP` imports, which have no published
stubs) also dismisses the `sublime` imports, and a call to a
nonexistent API symbol passes. With the stubs installed, every
`sublime.*` use is genuinely checked. When the stubs publish a new
version, bump the pin in the workflow and here together, after both
checks pass. The `LSP` (sublimelsp) imports stay dismissed until
stubs for the LSP plugin API publish; that work is tracked upstream
at sublimelsp/LSP#3129, and #183 is this repo's tracker for the day
it lands.
