# ADR-0108: the trail behind each planet is a wider, fading line

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-29

## Context

ADR-0015's solar amendment (2026-08-29) put a trail behind each planet
"for motion context": the arc of the body's own ellipse ending at its
dot, 48 samples of the orbit's 512, so about 9% of the orbit. The trail
was drawn exactly like the orbit it rode: the same colour, the same
width, the same depth-shaded opacity, on top of the orbit line. It read
as nothing at all. A still frame could not show which way a planet was
going, and at a play's pace the recent path, the one thing the trail
exists to show, was invisible under the orbit.

## Decision

- **The trail is a fading, wider stroke behind each planet.** In the
  SVG renderer (`epher_core::graph_svg::solar_parts_in`) each trail
  splits into at most `SOLAR_TRAIL_CHUNKS` (6) consecutive chunks that
  share their end points, so the stroke never gaps at a boundary, with
  round caps (`stroke-linecap="round"`). A short arc gets fewer chunks,
  one segment at least.
- **The opacity ramps linearly from a faint tail to the orbit's own
  opacity at the head.** A chunk's opacity is the line's depth-shaded
  opacity times a fade that runs from `SOLAR_TRAIL_MIN_FADE` (0.12) of
  it at the tail to all of it at the dot, so the trail's head
  disappears into the orbit where the planet is and its tail is barely
  there.
- **The stroke is a fixed multiple of the orbit's.** A chunk's width is
  `SOLAR_TRAIL_WIDTH` (1.6) times the orbit's, so the trail stands off
  the orbit line it rides. Orbit lines keep their existing opacity and
  width (`THREE_D_PX_PER_WIDTH × stroke_width`, non-scaling), and the
  chunks join the orbits in the painter's sort, far lines first.
- **The trail's length is unchanged** (the ADR-0015 amendment's 48
  samples of the body's ellipse ending at the dot); this decision is
  about how the arc is drawn, not how much of it.

## Consequences

- The recent path and the direction of travel read against the orbit:
  a faint tail growing to the orbit's own weight at the planet. At a
  play's pace the eye can follow a planet from its trail.
- The pane, the web Copy SVG and Save PNG export, and the TUI's
  `solar3d save` draw the same parts, so the trail looks the same
  wherever the scene is drawn. The TUI's ASCII renderer draws trails as
  glyph segments and has no opacity; it is untouched.
- A trail costs up to six polylines instead of one; at nine planets
  that is under sixty short polylines, re-rendered as one innerHTML
  string, which the 3D pane already handles for a thousand-line mesh.
- Core test `solar_trails_fade_and_outrun_the_orbit_stroke`
  (`crates/core/tests/graph_svg.rs`) pins the chunk count, the shared
  boundaries (round caps), the 1.6× width, the tail at 0.12 of the
  orbit's opacity, the head at the orbit's opacity, and a fade that
  steps up monotonically.
