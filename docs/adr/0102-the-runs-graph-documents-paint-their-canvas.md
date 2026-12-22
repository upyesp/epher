# ADR-0102: the run's graph documents paint their canvas

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-22

## Context

Every IDE extension renders a script's graphs from the same place: the
language server's `epher/run` answer carries self-contained SVG
documents, and each client shows them inline (VS Code's results pane,
the JetBrains results tool window, the Visual Studio results page) or
writes them to a file and hands it to the system viewer (emacs, nvim,
vim, sublime). The documents wore core's default dark palette on a
transparent canvas, because the export path (`graph save`, the web
download) wants transparency so a plot can sit on any page (ADR-0055).

A transparent dark-palette document only works on a dark canvas, and
the IDE surfaces do not provide one. VS Code and JetBrains painted a
hard-coded white background behind the inline SVG; Visual Studio's
results page is white by default; the system viewers that open the
hand-off files draw white unless told otherwise. Measured against
white, the dark palette's text lands near 1.1:1, its axes near 1.0:1,
and its curves between 1.8:1 and 2.6:1: every element below every
threshold, so a light-theme user saw an essentially blank box with a
few label halos. The palettes themselves are sound; the measured
ratios in `docs/accessibility.md` all clear 3:1 for curves and axes
when a document sits on the canvas its palette was drawn for. The
defect was the missing canvas, not the colors. The Obsidian plugin had
already fixed its own side of this by painting `#141416` behind every
graph it shows; the other seven clients had not.

## Decision

The documents the language server answers `epher/run` with are
self-sufficient. Core gains `with_canvas`, which paints the palette's
background as the document's first drawn layer, sized from the
document's own viewBox so the 3D letterboxed frame and the legend band
are covered too. The shell's run renders every pane document through
it, and `epher/run` takes an optional `palette` parameter naming one
of the three themes (`light`, `dark`, `night`, case-insensitive); dark
stays the default, matching the launch theme (ADR-0025), and an
unknown name falls back to it.

Clients that know their theme ask for the palette drawn for it: VS
Code by the active editor theme's kind, JetBrains by
`JBColor.isBright()`, Visual Studio by the luminance of the shell's
tool-window background. Those three stop painting a background behind
the graph, so no pane can contradict the document it inlines. The
text-first editors change nothing: the painted canvas makes the
hand-off file legible in whatever viewer opens it. Visual Studio's
results page also stops guessing the scheme with a media query and
pins itself to the same theme reading the run used, so the page and
its graphs always agree.

The export path keeps ADR-0055's transparency unchanged: the web
download, `graph save`, and the clipboard copy still emit transparent
documents, and `run_script` (the hosted facade behind the Obsidian
plugin) keeps its documents byte-for-byte what they were.

## Consequences

- Every surface the extensions draw on - editor pane, tool window,
  results page, system viewer - shows the contrast the palette was
  checked for; the ratios in `docs/accessibility.md` hold for run
  documents, not just exports.
- A pane that wants a graph to blend into its own chrome sends the
  palette matching its theme; a mismatch paints a card, still legible.
- The one-copy rule (ADR-0099) extends one step: the canvas a run
  document paints is the palette's own `--bg` token, so a theme color
  change lands in exports, the live stylesheet, and the run documents
  together or CI fails.
- Tests pin the contract in core (canvas placement and size), the
  shell (palette and paint selection), and the language server (the
  parameter, its default, and its fallback).
