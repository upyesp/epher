# ADR-0107: a sweep selector pins the play cycle to a band, and the frame presets share the band names

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-29

## Context

ADR-0091 made the sweep one outer orbit: one play cycle completes the
OUTERMOST displayed body's orbit, and a legend toggle re-spans the
knob and refits the frame. The rule is honest, and with everything
checked, the pane's default, it is Pluto's ~248-year orbit: the inner
planets blur past, one pixel of the track is about a third of a year,
and the default frame fits Pluto's aphelion (104 AU), so Mercury
through Mars sit within about 3 px of the Sun. The ADR-0091 answer was
"uncheck the giants", which is five checkboxes to click and five to
click back, and the sweep and the frame were welded together: there was
no way to watch the inner planets move over a Mars year while the whole
system stayed on screen.

## Decision

- **Three bands, one enum.** `epher_core::astro::SolarBand` is `Inner`,
  `Giants` or `All` (`SolarBand::ALL` in that order). Its reference
  body (`reference_body`) is Mars (4) for `Inner` and Jupiter (5) for
  `Giants`; `All` has none and is the ADR-0091 rule itself. The
  terrestrials are bodies 1..4 (`is_inner`), the giants 5..8
  (`is_giant`), and Pluto (9) is neither.
- **A fixed band pins the sweep to its reference orbit.**
  `solar_time_span_for_band(jd, band, &full, &hidden)` is the drawn
  Julian Date ± half the reference orbit's period for `Inner` and
  `Giants` (Mars a little under two Earth years, Jupiter about twelve),
  read from the FULL scene so the sweep does not depend on whether the
  reference body happens to be checked. `All` delegates to
  `solar_time_span_for` over the shown orbits, as ADR-0091 decided. A
  degenerate reference orbit falls back to the shown-orbit rule, and
  the ADR-0090 month window remains the fallback when no orbit is
  shown.
- **The sweep selector only sweeps.** The web pane's sweep selector
  (`solar3d-sweep-label`, "Sweep"; the choices `solar3d-band-inner`,
  `solar3d-band-giants`, `solar3d-band-all`; default `All`) selects the
  knob window and the play band and nothing else: it never changes the
  hidden set or the frame. Changing it re-spans a running play without
  stopping it, and a fresh solar submission or `clear` resets it to
  `All`, like the hidden set.
- **The frame presets move the legend's checkboxes.** A labelled group
  of three preset buttons (`solar3d-presets-label`, "Show": Inner,
  Giants, All) beside the legend applies the band's hidden set
  (`SolarBand::hidden_bodies`: `Inner` hides Jupiter through Pluto,
  bodies 5..9; `Giants` hides Mercury through Mars and Pluto, 1..4 and
  9; `All` hides nothing) THROUGH the existing legend-toggle handler,
  so the ADR-0091 refit and re-span happen once, in one place, and the
  checkboxes stay the single source of what is shown. The presets
  partition the nine planets; Pluto belongs to neither band and stays
  with `All`.
- **The TUI is unchanged.** No sweep selector, presets or knob row is
  added there; its space-bar cycle keeps the ADR-0091 rule.

## Consequences

- The sweep selector and the presets are two different controls that
  share the three band names: one moves time, the other moves the
  legend. Choosing `Inner` in the sweep while every planet is checked
  keeps the whole system on screen and lets Mars travel; pressing the
  `Inner` preset instead shows only Mercury through Mars, and the
  ADR-0091 refit zooms the frame onto them.
- A fixed band is predictable regardless of the legend: unchecking
  Mars does not lengthen an `Inner` sweep.
- The ADR-0091 band rule sits beside its outermost-shown rule (amended
  by this ADR), and the ADR-0038 legend's checkboxes can now be moved
  by a preset as well as by hand (amended by this ADR).
- Core tests `a_fixed_band_pins_the_sweep_to_its_reference_orbit` and
  `the_show_presets_check_their_band_and_pluto_stays_with_all`
  (`crates/core/tests/solar_span.rs`) pin the reference bodies, the
  spans' independence from the hidden set, the `All` delegation, the
  fallbacks, and the partition.
- The new Fluent keys live in all eight locale catalogs; the
  locale-parity test is the gate.
