# Changelog - epher for Visual Studio Code and VSCodium

All notable changes to the extension are listed here. epher the
language changes independently; the extension bundles the shared
grammar, snippets, and the WebAssembly language server of whatever
epher release built it.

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
