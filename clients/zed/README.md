# epher for Zed

**epher** is a calculator language: you write ordinary math, with units
that convert, and every statement's answer appears inline, right next
to the line that produced it.

Edit text files with an extension of type '.epher', such as 'triangle.epher'.

Download the [epher calculator](https://epher.org), and a large
selection of [ready-made scripts](https://epher.org/scripts.html) from
epher.org.

![A script computing Earth's circumference, the discriminant of a quadratic, and a speed converted from miles to kilometers per hour, each line's answer shown inline](https://github.com/upyesp/epher/raw/HEAD/clients/zed/images/editor.png)

![The demo script typed live, each line's answer appearing as it completes](https://github.com/upyesp/epher/raw/HEAD/clients/zed/images/demo.gif)

Type a formula and the answer is already there. No runnable repl in a
side panel, no print statements: the editor *is* the calculator.

## What you get

- **Answers inline**: each statement's result renders next to its
  line: `x = 40 + 2` shows `= 42`.
- **Units that convert**: `6371 km`, `55 mile/hr`, `30 deg` are
  quantities, not comments. `speed in km/hr` converts; the answer
  carries the right unit.
- **Live diagnostics**: syntax errors point at the exact token, and
  evaluation errors carry the same message the epher calculator shows.
- **Hover signatures**: hover any name for its canonical signature;
  your own functions show their definitions, catalog functions show
  their docs.

![Hovering a defined name shows its signature and current value](https://github.com/upyesp/epher/raw/HEAD/clients/zed/images/hover.png)

- **Completion**: the whole catalog (math, astronomy, statistics),
  your own definitions, keywords, and snippets for the common
  statement shapes.

![Completion offers a catalog name with its documentation](https://github.com/upyesp/epher/raw/HEAD/clients/zed/images/completion.png)

- **Unit-aware coloring**: the shared tree-sitter grammar colors the
  language, and the server's semantic tokens refine it live: the `m`
  in `2 m` is a unit, not a variable. Turn semantic tokens on for the
  refinement (the settings below).
- **Markdown**: not here, honestly. ADR-0088 brought epher fences in
  markdown to every client whose extension API can attach a language
  server to the built-in markdown mode; Zed's extension API cannot,
  so a `.md` file stays plain markdown in Zed while every `.epher`
  feature above works as before. The fence scanner to mirror is the
  server's own (crates/projection/src/markdown.rs), so the client-side work
  is ready when the platform is.

## Quick start

From Zed's extension gallery, once epher is published:

1. Open the command palette and run `zed: extensions`.
2. Search for **epher** and install it.
3. Open any `.epher` file, then set the two options below.

As a dev extension, today:

1. Clone this repository (or download and unzip `epher-zed.zip` from
   the [releases page](https://github.com/upyesp/epher/releases/latest)).
2. In Zed, open the command palette and run `zed: install dev
   extension`.
3. Select the extension directory: `clients/zed` in the repository,
   or the unzipped `epher-zed` folder.

Either way, turn semantic tokens and inlay hints on, or nothing will
be colored and no answers will appear:

```json
{
  "languages": {
    "epher": {
      "semantic_tokens": "full",
      "inlay_hints": { "enabled": true }
    }
  }
}
```

`full` lets the server's tokens refine the tree-sitter coloring, with
the unit suffix styled by meaning. The extension ships
`semantic_token_rules.json` for the custom `unit` token type; the
standard token types use Zed's built-in rules.

## Using a local epher-lsp binary

By default the extension downloads the newest released `epher-lsp`
for your platform and reuses the cached copy across restarts, with a
release recheck at most once every 24 hours for a newer server. To use
a locally built or locally installed server instead, point Zed at it
with its official language-server binary path setting:

```json
{
  "lsp": {
    "epher-lsp": {
      "binary": {
        "path": "/absolute/path/to/epher-lsp"
      }
    }
  }
}
```

`epher-lsp` is the language server id declared in `extension.toml`,
not the display name `epher`. When `binary.path` is set, the
configured executable takes precedence over the downloaded server: it
starts directly, and the extension performs no release lookup,
download, cache update, or installation status call. Only
`binary.path` is read from the binary table. The chosen binary's
version is not checked against the `epher-lsp` release, so the path
may point at any build you choose. The extension validates the
configured path through the worktree: absolute paths, project-relative
paths, and paths using `~`, `~/...`, or `~\...` (expanded from the
worktree's home directory) must resolve to an executable. A
missing or non-executable path, or a tilde path whose home directory
cannot be resolved, fails with an extension error naming
`lsp.epher-lsp.binary.path` and the configured path instead of falling
back to a download.

To restore the default download and cache behavior, remove
`lsp.epher-lsp.binary.path` (or the whole `binary` entry) from your
settings. With no setting, the extension never searches `PATH` for
`epher-lsp` on its own and downloads the newest release when no cached
server is usable.

## Running a script

Zed has no extension-API commands, panels, or webviews, so the
extension registers no command or results pane of its own. Its
language-extension task templates do expose the language's run task:
with an `.epher` buffer active, the editor offers a runnable indicator
and the task `epher: run current file`, which runs the current file
through the `epher` CLI in Zed's integrated terminal:

```sh
epher <current file>
```

The task template ships with the extension's language directory, not
in a user-local Zed tasks file. The task saves the active buffer first
and passes its `$ZED_FILE` path as the argument. It requires the
`epher` CLI to be installed and on your `PATH` (Zed tasks run in a
login shell). That differs from the inline answers: diagnostics, inlay hints, hover, completion, and
semantic tokens come from the extension's downloaded or configured
`epher-lsp` server and need no CLI. Short scripts often need no run at
all; the inline answers stay live beside every statement as you type.
A whole script run prints the same transcript and writes every
`graph save` plot exactly as everywhere else.

![The script running in Zed's integrated terminal, the transcript matching the inline answers](https://github.com/upyesp/epher/raw/HEAD/clients/zed/images/results.png)

## Requirements

- Zed 0.192 or newer. The extension builds against `zed_extension_api
  0.6.0`, the API version that release train introduced.
- Linux x86_64 and ARM64, macOS Apple silicon, or Windows x86_64.
- The dev-extension install compiles the extension with Zed itself,
  which needs Rust and the `wasm32-wasip2` target (Zed adds the target
  through rustup when it is missing) and resolves a wasi-sdk toolchain
  for the declared grammar. Gallery installs are prebuilt and need no
  toolchain.
- The first use with no valid installed server needs the network to
  fetch the newest released `epher-lsp` for your platform, unless
  `lsp.epher-lsp.binary.path` points at an executable local server
  (see above). The installed binary is then reused across restarts,
  including offline; it rechecks GitHub for a newer server release at
  most once every 24 hours, and a failed check still starts the cached
  server.

## Troubleshooting

Check the two settings first: a fresh extension recognizes `.epher`
files, but with `semantic_tokens` off and inlay hints disabled, the
buffer colors nothing and shows no answers.

If the extension does not appear under Installed after a dev install,
the answer is in Zed's log:

- Windows: `%LOCALAPPDATA%\Zed\logs\Zed.log`
- macOS: `~/Library/Logs/Zed/Zed.log`
- Linux: `~/.local/share/zed/logs/Zed.log`

Search it for `epher`. Load failures are log-only in Zed; they never
surface in the UI.

## Data and telemetry

None. Everything evaluates on your machine.

## License

[MIT](https://github.com/upyesp/epher/blob/main/LICENSE)

---

<details>
<summary><strong>Building and contributing (extension developers)</strong></summary>

The extension declares the shared grammar for the registry
(`[grammars.epher]`, pinned by revision to
[tree-sitter-epher](https://github.com/upyesp/tree-sitter-epher)):
Zed's packaging CI compiles it with its own wasi-sdk toolchain, so a
gallery install ships a finished package. A dev-extension install pays
that cost locally instead: Zed resolves wasi-sdk before anything else
(the 0.5.47 field reports of `wasi-sdk ... ENOENT` were that stage),
so a dev install needs the toolchain reachable or it fails.

Verify a build by hand:

```
cargo build --target wasm32-wasip2 --release
```

`wasm32-wasip2` is the target Zed compiles dev extensions with, and
Zed adds the target through rustup when it is missing. The version in
`extension.toml` and `Cargo.toml` is the epher release train's version
(ADR-0073 as amended 2026-12-28): every extension and plugin carries
the train version, `scripts/train` rewrites both with the release, and
`scripts/check-version-lock` requires it (the registry version must
never decrease, which trains satisfy by moving forward). At runtime the
extension still resolves the newest released `epher-lsp` from
`upyesp/epher` for your platform, independent of its own version.

</details>
