# ADR-0104: the Sun is pinned, the Moon leaves the solar scene, and the planets toggle by their body numbers

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-29

## Context

A 2026-12-29 review of the `solar3d` pane, from an astronomer's seat,
found three problems in the legend and the scene, none of them a
rendering bug:

1. **The Moon was in the list.** The scene carried a Moon dot at the
   Moon's heliocentric position, but no Moon orbit (sub-pixel at this
   scale). Two things followed. At the whole-system frame the Moon's
   silver dot sat within a pixel of Earth's blue one and of the Sun's
   yellow one, and because dots painted in scene order (Sun, planets,
   Moon last) the Moon *covered both*. And when Earth was unchecked,
   the Moon's dot stayed exactly where Earth had been: an orphan dot
   with no planet under it, which is what the user saw - "strange
   things happen when Earth is deselected", Earth appearing not to go
   away.
2. **The Sun could be unchecked.** The legend gave the Sun a checkbox
   like any planet. Worse, unchecking it - or unchecking everything
   but it - blanked the pane: the SVG renderer returned nothing for a
   scene with no orbit lines, so the dots (the Sun included) were
   never drawn. The one body every orbit is drawn around was the one
   body the pane could lose.
3. **The TUI's digits did not name planets.** The `v` chooser
   (ADR-0091 amendment) numbered the scene's *dots*: 1 the Sun, 2
   Mercury, 3 Venus … 9 Neptune, 0 Pluto, - the Moon. A user pressing
   3 for Earth (body 3 in `rise(3, …)`, ADR-0037) hid Venus.

## Decision

- **The Moon leaves the scene.** `solar_scene` builds ten dots: the
  Sun and the nine planets (Mercury..Neptune, Pluto). The ephemeris
  facade keeps body 11 - `body_name`, `body_color`, `rise`, `illum`
  and friends are untouched - only the 3D scene drops it.
- **The Sun is pinned.** `epher_core::astro::SUN_BODY` (10) and
  `solar_is_pinned` state the rule in the core; `SolarScene::shown`
  is the one visibility filter every frontend and every export render
  through, and it keeps the pinned body whatever the hidden list says.
  The web legend shows the Sun as a plain swatch with no checkbox
  (title "Always shown"); the TUI gives it no digit. The pane is never
  empty: with every planet hidden the Sun still draws in the full
  scene's frame (`solar_fit_scene`, shared by the pane and the
  exports), and `solar_parts_in` draws the dots even when no orbit
  line is shown. The Sun paints after the planets (both renderers), so
  at the whole-system frame the terrestrial dots cannot cover it.
- **Earth is an ordinary planet.** Nothing in the solar scene treats
  body 3 specially; it toggles like the others and leaves nothing
  behind.
- **The TUI digits are the planets' body numbers.** `1`..`9` toggle
  Mercury..Pluto (`solar_toggle_ordinal`), the numbers the legend row
  prints and `rise(body, …)` takes. `0` and `-` name nothing. The
  legend row lists the Sun by name first, then `n name` per visible
  planet; hidden planets leave no entry and never renumber another.

## Consequences

- "Earth deselected looks strange" is gone at the root: the orphan was
  the Moon, and the Moon is no longer drawn. Earth's blue dot is
  visible at the whole-system frame for the first time (it was under
  the Moon's).
- The Sun can no longer be hidden, by click or by key, and the
  ADR-0039/0040 "empty framed pane" no longer exists for the solar
  pane: the planets-hidden pane shows the Sun alone in the full frame.
  The browser regression (`scripts/browser/solar-animate.mjs`) pins
  that (nine planet checkboxes, the pinned entry, one dot named Sun).
- The TUI's legend row and digit keys finally agree with the DSL's
  body numbers; the `0` and `-` spellings are retired
  (`tui-solar-guard` reworded in every locale).
- The ADR-0038 amendment's "one checkbox per body" is now "one
  checkbox per planet, the Sun pinned"; the ADR-0091 amendment's
  numbered-dots rule is superseded by the body-number rule above.
- Out of scope, recorded for the follow-up: the dots' fixed radius in
  projected units (the ADR-0015 orthographic amendment) makes them
  cover the pane whenever the frame is narrower than a few AU, and the
  pane shows no calendar date. Both are unchanged here.
