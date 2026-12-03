# ADR-0104: graphs and the guide render natively from core data

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0018 (three renderers become five over one parsed
  structure)

## Context

ADR-0006 split graphing into a core sampler and per-frontend
renderers: core produces the data, each frontend draws it. The split
has held, and core already exposes everything a plot is drawn from.
`epher_core::graph` (crates/core/src/graph.rs) defines `SampledCurve`,
`InterestPoint`, `DataPlot`, `TableSpec` and the samplers.
`epher_core::graph_svg` (crates/core/src/graph_svg.rs) defines
`Geometry`, the segments and ticks, `Poi`, `TracePoint`,
`trace_nearest`, `SvgPalette`, `LegendEntry`, `layers_svg` and
`data_svg_styled`, and projects 3D surfaces to 2D line segments in
core. The web draws all of it as inline SVG, with no Canvas or WebGL
except for PNG rasterisation.

The guide has one source and three renderers (ADR-0018: one guide,
one source, three renderers): the website and the web app through
`render_html`, the terminals through `render_text`. `epher_guide`
(crates/guide/src/lib.rs, 712 lines) exposes `load`, `chapters`,
`render_html` (line 273) and `render_text` (line 447). The text
renderer works from a text-only `TLine` enum, and no structured block
type exists. The source is site/guide/<locale>.md, 8 files and 26,496
lines, and an `epher` code fence becomes a clickable example in the
HTML.

The iOS and Android apps (ADR-0098) have no WebView, so neither the
inline SVG nor the guide's HTML can be shown as they are, and a text
dump is not what a phone is for. The apps reach Rust through the
UniFFI facade, `epher-mobile` (crates/mobile). v1 includes SVG/PNG
export and the guide on both apps.

## Decision

**Graphs are drawn natively from the data core already exposes.** The
facade carries it as plain data: `SampledCurve`, `InterestPoint`,
`DataPlot` and `TableSpec`; `Geometry` with its segments and ticks,
`Poi`, `TracePoint` and `trace_nearest`; the palette (`SvgPalette`)
and the legend (`LegendEntry`); and a 3D surface as core's projected
line segments, which the apps draw as lines. Each app draws with its
platform's own drawing; the plot on screen is native drawing, not a
rasterised SVG.

**Interactions are native, per kind:** trace on a 2D plot (the nearest
point through `trace_nearest`), orbit and pinch on a 3D plot and on the
solar plot, and the sliders. Graph view defaults come from the UI
model (`epher-ui`, crates/ui).

**Accessible content is native content.** The captions and the
points-of-interest list are native accessible views; the list is a
native list of rows, not text drawn into the picture.

**Export goes through the existing producer.** SVG and PNG export call
`epher_core::graph_svg`'s SVG producer, and PNG rasterises that SVG
natively. The SVG producers stay for the web, the TUI and the CLI's
`graph save`; the apps are two more consumers of the one producer, so
an exported file is what every other frontend writes.

**ADR-0006 is unchanged:** core samples, each frontend renders. The
apps are two more renderers.

**The guide gains a structured block representation.** `epher_guide`
parses each chapter into a tree of blocks: headings, paragraphs,
lists, tables, blockquotes and code fences. A code fence carries the
`epher` source inside it, so the UI can stage it as a tappable
example. The facade exposes the tree over FFI, and both apps render it
with native views: native text for headings and paragraphs, native
lists and tables, a tappable example for a fence. The website and the
web app keep today's `render_html`, and `render_text` keeps serving
the terminals. ADR-0018's "one guide, one source, three renderers"
becomes five renderers over one parsed structure: two HTML, one text,
two native.

### Alternatives considered

- *A WebView for the graphs or for the guide.* ADR-0098 rules it out:
  no WebView anywhere in the apps. Beyond the rule, a WebView would
  bring the web's layout, theming and accessibility tree into the app
  for one screen, while the data it would display is already produced
  on the Rust side of the FFI boundary.
- *A native SVG library to show core's SVG.* The SVG is the web
  renderer's output, geometry and ticks folded into markup for a
  browser. The apps need the data behind it to drive trace, orbit, the
  points-of-interest list and export, so the picture alone would leave
  every interaction to be rebuilt against pixels. The producer is
  still used, for export.
- *Parsing the Markdown natively on each platform.* Two more parsers,
  in Swift and in Kotlin, would have to agree with `render_html` and
  `render_text` on every construct, including the `epher` fence
  convention that makes an example tappable. One parsed structure in
  Rust gives every renderer the same tree.

## Consequences

- Two new renderers of each kind: an iOS and an Android graph
  renderer, and an iOS and an Android guide renderer. ADR-0006's rule
  stands, so the parity ledger (ADR-0099) keeps the TUI's graph gaps
  as they are: no trace, no legend, and no sliders, which the TUI
  cannot host.
- The block tree may later back `render_html`. This ADR does not
  require it. Until then the tree and `render_html` are two readers of
  one source and must agree on the fence convention.
- Performance: SVG stays the web's path (no Canvas, no WebGL); the
  native apps draw from the same data with their platform's drawing,
  and rasterise only for PNG export.
- Bundle: the guide's source (8 files, 26,496 lines today) ships in
  each app because nothing is fetched in the background (ADR-0105), so
  the guide's size is paid in the build, not in a download.
- A new block kind is added once in Rust, and each native renderer
  must learn it before a release that uses it ships.
- `TLine` stays the text renderer's type; it is not the block tree.

## Amendment (2026-12-03): the facade's graph surface is partial

The Decision above lists what the facade carries for a graph. What it
carries today is the 2D curves, the view box and `trace_nearest`, plus
the guide block tree. Not yet exposed: ticks and geometry as separate
data, the points of interest, the palette, the legend, the 3D projected
segments, and the export calls.

That is deliberate, not an oversight: no app exists to consume the
rest, and the graph rung of #311 and #312 is where each lands, with a
test over a real plot. The list above stays the target. The guide half
is done: `epher_guide::blocks` parses every chapter of all eight
locales into the same tree the HTML and text renderers read.
