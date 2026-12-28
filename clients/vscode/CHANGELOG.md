# Changelog - epher for Visual Studio Code and VSCodium

All notable changes to the extension are listed here. epher the
language changes independently; the extension bundles the shared
grammar, snippets, and the WebAssembly language server of whatever
epher release built it.

## 0.9.50 - 2026-12-28

A packaging release: the language and every editor behave exactly as in
0.9.49, and this build differs only in how it is put together. The
Flatpak bundle is back. 0.9.49 was published without one, because the
Freedesktop SDK that builds the bundle moved to a newer Rust the same
night while the bundle's manifest still pinned the standard library of
the previous one, and the Flatpak download on epher.org, which always
points at the latest release, led to nothing. The manifest follows the
SDK now, so this release carries `epher-linux-x86_64.flatpak` again.
The Eclipse extension builds even when Eclipse's download server is
partly down: when the directory listing of its dependency is
unavailable, the build reads the version it needs from the repository's
own metadata. 0.9.49's Eclipse update site followed later the same
night, once Eclipse's server had recovered. One pattern in the engine's
lexer is written as a range instead of three alternatives to satisfy the
newest clippy; it matches the same three characters.

## 0.9.49 - 2026-12-28

The user guide now teaches epher where most people write it: in an
editor. A new chapter 6, In your editor and notes, shows the language
running in a `.epher` script file and inside markdown notes as epher
code blocks, where one file is one script and the answers sit beside the
lines, mistakes are underlined, hover shows a signature, and units are
colored, all inside the note. It explains how the editor families are
installed, what the Obsidian plugin adds, and what the editor deliberately
does not do; the privacy chapter follows it as chapter 7. The
introduction names both halves of epher, the calculator and the language,
and counts six ways to use it. The chapter is in all eight languages, on
epher.org and in the guide built into the apps. To show a code block
inside a note honestly, the in-app guide renderer learned the CommonMark
fence rule: a code block closes only on a run of backticks at least as
long as the one that opened it. Nothing else about how the guide renders
changes, and the language and every editor behave exactly as in 0.9.48.
The script file type is `.epher` throughout the guide, and the
command-line chapter's table example reads as one transcript again.

## 0.9.48 - 2026-12-23

A documentation-truth release: the language reference now says what
the engine does, and two new guards keep it that way. Six stale
astronomy rows in section 10 (the satellite position calls, satsep,
airmass, dist, and diam) were corrected to the engine's actual
signatures and units, and randn is documented as randn(mu, sigma),
the way the guide always spelled it - a new core test probes every
reference signature against the engine so a signature change can no
longer leave the page stale. On the command line, one-shot
invocations of table commands (`epher "table ..."`) now run like
every other top-level command instead of failing with a parse error,
sharing the REPL's session and store. Under the hood, a new checker
exercises every expression in the guide, the examples, and the
reference against the engine on every change.

## 0.9.47 - 2026-12-23

A hygiene release: the language and every editor behave exactly as in
0.9.46, and this build differs only in coming from a tidier tree. The
whole Rust codebase is now canonical under rustfmt and passes clippy
with zero warnings in every crate, and a new CI job enforces both on
every change, so the formatting that had quietly accumulated across 24
source files cannot drift back in. The guide's test suite also stopped
depending on where it was built: a stale test binary could bake in a
dead path from a deleted checkout, and the guide lookup now validates
its source and falls back to the running binary's location.

## 0.9.46 - 2026-12-22

The install and editor docs tell the truth. The Any LSP page names what
the downloads really unpack to (the archives produce names like
epher-lsp-linux-x86_64), and its POSIX install command puts
~/.local/bin on the PATH for its own version check, so a first install
prints its version on a fresh machine instead of command not found. The
Emacs section and README no longer claim inlay hints need Emacs 30: the
built-in eglot has enabled them by default since Emacs 29.1, which is
now the stated floor. A note for readers new to Emacs explains that TAB
indents the line and completion is C-M-i, or set tab-always-indent to
complete to make TAB complete once the line needs no indenting. Every
correction here came from walking a fresh Linux Mint machine through
the whole install.

## 0.9.45 - 2026-12-22

The results pane's graphs are legible in every theme (ADR-0102). The
graph documents the language server renders now paint the canvas they
were drawn for: a light editor asks for the light palette and a dark
editor for the dark one, and each document carries its own background,
so lines, axes, tick labels, points of interest, and the curves keep
their contrast instead of nearly vanishing on the white the pane used
to paint behind them. The same fix runs through the other run
surfaces: the JetBrains results pane and the Visual Studio results
page ask for their IDE's palette, and the SVG files the text-first
editors hand to the system viewer carry their canvas with them, so
they read on any viewer.

## 0.9.19 - 2026-11-21

F5 and Ctrl+F5 in a markdown file with epher code blocks now run the
script. The extension's debugger contribution did not claim the
markdown language, so VS Code could not route a debug start to epher
and answered with an offer to search the Marketplace for a markdown
debugger. Markdown now sits beside epher in the debugger's language
list; the run is the same whole-file run the results pane uses, and
prose-only markdown keeps getting no run at all.

## 0.9.16 - 2026-11-21

epher code blocks inside markdown (ADR-0088). Fences tagged `epher`
in `.md` files color by the shared epher grammar (a markdown
injection), get the same live diagnostics, inline answers, hover,
completion, and unit-aware coloring as `.epher` files, and one Run
script runs every fence as one script with results linked to their
markdown lines. Adds an `epher-block` snippet for markdown and a
markdown-scoped Ctrl+Enter keybinding; prose-only markdown files
stay untouched (no lens, no F5 offer, no keybinding effect).

## 0.5.55 - 2026-09-27

The same extension now installs in VSCodium straight from Open VSX.
Listing refresh: new screenshots and animated capture shot in
VSCodium, changelog tab, repository links for the marketplace footer.

## 0.5.40 - 2026-09-16

Initial release.

- Inline answers: every statement's result renders next to its line
  as an inlay hint.
- Units that convert: quantities with unit suffixes, `in`/`->`
  conversions, and unit-aware semantic coloring.
- Live diagnostics: syntax and evaluation errors point at the exact
  token.
- Hover signatures for catalog functions and your own definitions.
- Completion: the full catalog, user definitions, keywords, and
  statement snippets.
- Script running through a run-only debug adapter: **Run script**
  CodeLens, F5, or the command palette, with a results pane that
  links back to the source lines and renders every graph inline.
- Works on the web: vscode.dev and github.dev, language server and
  all, via a WebAssembly build of `epher-lsp`.
