# epher for Emacs

**epher** is a calculator language: you write ordinary math, with units
that convert, and every statement's answer appears inline, right next
to the line that produced it. This is the client glue for the shared
`epher-lsp` server: `epher-mode` for `.epher` files and eglot for the
language features. Requires Emacs 29 or newer, where eglot ships built
in. lsp-mode works too; see [Using lsp-mode](#using-lsp-mode).

Edit text files with an extension of type '.epher', such as 'triangle.epher'.

Download the [epher calculator](https://epher.org), and a large
selection of [ready-made scripts](https://epher.org/scripts.html) from
epher.org.

![A script computing Earth's circumference, the discriminant of a quadratic, and a speed converted from miles to kilometers per hour, each line's answer shown inline](https://github.com/upyesp/epher/raw/HEAD/clients/emacs/images/editor.png)

![The demo script typed live, each line's answer appearing as it completes](https://github.com/upyesp/epher/raw/HEAD/clients/emacs/images/demo.gif)

Type a formula and the answer is already there. No runnable repl in a
side panel, no print statements: the editor *is* the calculator.

## What you get

- **Answers inline**: each statement's result renders next to its
  line: `x = 40 + 2` shows `= 42`, as inlay hints. Inlay hints work
  out of the box on Emacs 29 or newer.
- **Units that convert**: `6371 km`, `55 mile/hr`, `30 deg` are
  quantities, not comments. `speed in km/hr` converts; the answer
  carries the right unit.
- **Live diagnostics**: syntax errors point at the exact token, and
  evaluation errors carry the same message the epher calculator shows,
  in the standard eglot flymake integration.
- **Hover signatures**: hover any name for its canonical signature in
  eldoc; your own functions show their definitions, catalog functions
  show their docs.
- **Markdown**: epher code fences inside markdown files are a script
  too (ADR-0088). `M-x epher-eglot-ensure-in-markdown` attaches the
  server to the current markdown buffer, but only when it carries an
  epher fence with content, so prose-only markdown never starts a
  server. After it answers, the buffer gets the server features in
  markdown coordinates: live diagnostics, inline answers, hover, and
  completion. The run key works there too: markdown-mode binds its
  own commands under `C-c C-c`, so the attach turns on
  `epher-markdown-run-mode`, a buffer-local minor mode that puts
  `epher-run` on that key for this buffer alone; turning the minor
  mode off hands the key back to markdown-mode. `M-x epher-run` runs
  the fences either way. Requires `markdown-mode`.

![Hovering a defined name shows its signature and current value](https://github.com/upyesp/epher/raw/HEAD/clients/emacs/images/hover.png)

- **Completion**: the whole catalog (math, astronomy, statistics),
  your own definitions, keywords, and snippets for the common
  statement shapes. If Emacs is new to you: in stock Emacs, TAB
  indents the line rather than completing; completion is `C-M-i`
  (Esc then TAB in a terminal), or set `tab-always-indent` to
  `complete` to make TAB complete once the line needs no indenting.

![Completion offers a catalog name with its documentation](https://github.com/upyesp/epher/raw/HEAD/clients/emacs/images/completion.png)

- **Definition jumps**: `xref` jumps for names defined in the file.
- **Run the script**: `C-c C-c` sends the same `epher/run` request the
  VS Code results pane uses. The per-statement transcript lands in a
  per-script run buffer, `*epher run: SCRIPT*` (two different scripts
  keep two reachable transcripts; re-running one script reuses its
  buffer), with the result pane's presentation applied:
  setup echo dim, failures red, verdict glyphs, matrices as padded
  grids, long lists folded (`t` unfolds), and the run's answer bold
  under the point. Every graph the script produced is saved as an SVG
  file and handed to the platform viewer: `open` on macOS (terminal
  frame included), `browse-url` on a graphic display, `xdg-open` in a
  desktop-session terminal; when no viewer is available the echo area
  names the saved files instead of failing. Each file paints its own
  dark canvas (ADR-0102), so the graph is legible in any viewer, light
  or dark. `g` re-runs the script,
  `w` copies the row's verbatim output, `q` closes the buffer.

![The epher run buffer with the per-statement transcript and the graph paths](https://github.com/upyesp/epher/raw/HEAD/clients/emacs/images/results.png)

- **Highlighting**: `epher-mode` is the conservative view of the
  grammar: comments, strings, numbers, the twenty-one keywords, and
  number-adjacent units. The language server's semantic tokens are the
  exact rule; eglot consumes them on Emacs 30 and newer, and on Emacs
  29 the font-lock layer is what you see.

## Install

From MELPA, once the package is published: add MELPA to
`package-archives` if it is not there yet, then

```
M-x package-install RET epher RET
```

Without MELPA, download the package.el tarball `epher-<version>.tar`
from the [releases page](https://github.com/upyesp/epher/releases/latest)
and install the file directly; no git clone and no package archive
needed:

```
M-x package-install-file RET /path/to/epher-<version>.tar RET
```

The tarball carries `epher.el`, its `epher-pkg.el`, this README, and
the images. package.el unpacks it into your `package-user-dir`, adds it
to the load path, and loads its autoloads, so a `.epher` file opens in
`epher-mode` right away; `M-x package-delete RET epher RET` removes it.

From this repository, today: `package-vc-install` (built in
since Emacs 29) installs it from git, no clone needed. The
`:lisp-dir` matters because the file lives at
`clients/emacs/epher.el`, not the repository root:

```elisp
(package-vc-install
 '(epher :url "https://github.com/upyesp/epher"
         :lisp-dir "clients/emacs"))
```

With use-package, the `:vc` keyword (built in since Emacs 30)
declares the same in your init file; `:rev :newest` is required.
Without a `:rev`, use-package asks package-vc for the "last release"
revision instead, and that lookup does not see `:lisp-dir` (so it
fails to find the file) and, for this repository, finds no release
revision anyway. `:newest` follows `main`. To make that the default
for every `:vc` package, set `use-package-vc-prefer-newest` to t:

```elisp
(use-package epher
  :vc (:url "https://github.com/upyesp/epher"
       :lisp-dir "clients/emacs"
       :rev :newest))
```

Third-party package managers work too; give them the same location
facts from above (`:lisp-dir` for package-vc, `:files` for the
nested file). With straight.el:

```elisp
(straight-use-package
 '(epher :type git :host github :repo "upyesp/epher"
         :files ("clients/emacs/epher.el")))
```

With elpaca, once its installer has run in your init file:

```elisp
(elpaca (epher :host github :repo "upyesp/epher"
               :files ("clients/emacs/epher.el")))
```

Every git route above clones the whole repository, whose history is
about 1.5 GB for a 45 MB tree (elpaca fetches a partial clone of
about 66 MB). The release zip `epher-emacs.zip`, under 500 KB,
carries `epher.el` from the latest release if you would rather skip
git and manage the load path yourself: put the file on your
`load-path`. With use-package:

```elisp
(use-package epher
  :load-path "~/code/epher/clients/emacs")
```

Or plain:

```elisp
(add-to-list 'load-path "~/code/epher/clients/emacs")
(require 'epher)
```

Opening a `.epher` file turns on `epher-mode`. When the server binary
is on your `exec-path`, eglot starts by itself; point it elsewhere by
customizing the command:

```elisp
(setq epher-server-program '("/path/to/epher-lsp"))
```

Set `epher-lsp-autostart` to nil if you start the server yourself or
run it through lsp-mode.

## Using lsp-mode

lsp-mode is third-party and optional, so epher never loads it. With
lsp-mode loaded, register the client from your init file:

```elisp
(with-eval-after-load 'lsp-mode
  (add-to-list 'lsp-language-id-configuration '(epher-mode . "epher"))
  (lsp-register-client
   (make-lsp-client
    :new-connection (lsp-stdio-connection (lambda () epher-server-program))
    :activation-fn (lsp-activate-on "epher")
    :server-id 'epher-lsp)))
```

Set `epher-lsp-autostart` to nil so eglot does not start too. A
built-in lsp-mode client is on its way upstream
([emacs-lsp/lsp-mode#5129](https://github.com/emacs-lsp/lsp-mode/pull/5129));
once your lsp-mode ships it, `lsp` in an `epher-mode` buffer just
works and this snippet is unnecessary.

## Getting the server binary

Download the asset for your platform from the
[releases page](https://github.com/upyesp/epher/releases/latest),
uncompress it, and mark it executable:

```sh
# linux x86_64 (arm64 and macos-aarch64 analogous)
curl -LO https://github.com/upyesp/epher/releases/latest/download/epher-lsp-linux-x86_64.gz
gunzip epher-lsp-linux-x86_64.gz && mv epher-lsp-linux-x86_64 ~/.local/bin/epher-lsp
chmod +x ~/.local/bin/epher-lsp

# windows (powershell): epher-lsp-windows-x86_64.zip -> epher-lsp.exe
```

First download needs the network once; the server runs entirely
locally after that.

## Requirements

- Emacs 29.1 or newer, for the built-in eglot; the inlay hints that
  carry the inline answers are enabled by default. lsp-mode is optional;
  see [Using lsp-mode](#using-lsp-mode).
- The `epher-lsp` binary for your platform, on `exec-path` or named
  in `epher-server-program`.

## Data and telemetry

None. Everything evaluates on your machine.

## License

[MIT](https://github.com/upyesp/epher/blob/main/LICENSE)
