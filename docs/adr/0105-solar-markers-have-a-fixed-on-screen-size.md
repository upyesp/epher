# ADR-0105: solar markers have a fixed on-screen size (planets 4 px, the Sun 6 px) at every zoom

- **Status:** accepted (reverses the ADR-0015 orthographic amendment's
  dot-radius clause for the solar markers; the other point rules stand)
- **Deciders:** epher maintainers
- **Date:** 2026-12-29

## Context

ADR-0015's orthographic amendment (2026-08-29) fixed the 3D dot rule:
"Dot radius no longer shrinks with depth - a fixed radius in projected
units scales with the window like everything else, so a dot marks a
position and zoom never resizes it relative to the geometry." That is
the right rule for a positioned point on a surface, where the dot is
part of the geometry. It is the wrong rule for the solar system, where
the dot is a marker on a chart and the frame can shrink by a factor of
a thousand. The solar renderer drew every dot with a flat radius of 3
projected units, and projected units are world units (AU):

1. **The dots swallowed the inner system.** The whole-system frame
   spans Pluto's aphelion, about 104 AU across the 640-unit canvas, so
   a 3-unit dot reads as a marker there. Tighten the frame to the inner
   system and the same 3 units are most of the pane: the 2026-12-29
   review measured the dots at 86% of the pane at the inner-system
   frame, Earth alone a solid blue pane. Every wheel zoom into the
   inner system hit the same wall, the opposite of what zoom is for.
2. **Markers and geometry differ in kind.** Orbits are curves, and
   zooming them should reveal their shape. A planet's dot says "here",
   and "here" should stay a dot at every scale.

ADR-0104 recorded the problem as the follow-up it left open.

## Decision

- **A solar marker is a fixed number of screen pixels across, at every
  zoom and in every pane size.** A marker's radius in view-box units
  is `px × 0.5 / scale`, where `scale` is the drawn scale of the view
  box in screen pixels per view-box unit: the letterbox scale
  `min(640 / w, 400 / h)` of the 640×400 export canvas
  (`graph_svg::solar_export_scale`), and for the live pane the scale
  measured from its SVG element (`min(css width / view-box width, css
  height / view-box height)` under `preserveAspectRatio="xMidYMid
  meet"`). The scale-aware renderer `solar_parts_in_scaled` takes that
  scale directly. The export (`solar3d_styled_in`) bakes it into the
  circles' `r` so the document stays self-contained and deterministic;
  the live pane renders through `solar_parts_in_live`, which tags each
  circle with `data-dot-px`, and re-applies `r = px × 0.5 / measured
  scale` after mount and on every resize. The four-argument
  `solar_parts_in` keeps its contract as the parts for the 640×400
  export canvas. A planet is `SOLAR_PLANET_DOT_PX` (4.0) px across and
  the Sun `SOLAR_SUN_DOT_PX` (6.0) px, whatever the frame or the zoom:
  the size of a star-chart marker, the Sun a little larger because it
  is the centre every orbit is drawn around. The dot's *position*
  still scales with the frame; only its size is fixed.
- **This reverses ADR-0015's projected-unit dot radius for the solar
  markers only.** The 2D points of interest and the 3D positioned
  points outside the solar scene keep the ADR-0015 rule untouched. The
  radius is printed in full rather than to three decimals like the
  positions, because at a deep zoom it is a few thousandths of a unit
  and a rounded print would resize the marker.
- **Nothing else about the dots changes.** They keep their `<title>`
  accessible names (the ADR-0015 amendment's labelled points), the
  body colours (ADR-0009), and the ADR-0104 paint order (the pinned Sun
  last). The TUI's ASCII renderer draws a glyph per dot and never had a
  radius; it is untouched.

## Consequences

- Zooming the solar pane changes the geometry and never the marker
  size: the inner planets stay separate dots at the whole-system frame,
  and a wheel zoom into the inner system opens the orbits instead of
  filling the pane with colour.
- The pane, the web Copy SVG and Save PNG export, and the TUI's
  `solar3d save` all render through the same solar parts, so the marker
  sizes are the same wherever the scene is drawn.
- Core test `solar_dots_keep_a_fixed_on_screen_size_at_every_zoom`
  (`crates/core/tests/graph_svg.rs`) measures every circle's rendered
  on-screen diameter (`2r × draw scale`) at the default view, 2× in,
  and 2× out, and holds each to a fiftieth of a pixel; the export test
  reads the 640×400 document's own group scale, and the scale-aware
  entry point is tested across several draw scales. The browser
  regression `scripts/browser/solar-animate.mjs` measures a planet
  circle and the Sun circle in CSS pixels at two zooms (about 4 px
  and 6 px).
- The sizes are constants in core, not a user setting: one marker size
  serves every frame, and the legend already carries nine checkboxes,
  so the pane gains no second marker-size control.
