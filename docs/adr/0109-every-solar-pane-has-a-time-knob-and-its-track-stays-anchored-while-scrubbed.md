# ADR-0109: every solar pane has a time knob, and its track stays anchored while it is scrubbed

- **Status:** accepted (amends ADR-0090 and ADR-0091: the universal knob and the anchored window supersede their constant-only and value-centred clauses)
- **Deciders:** epher maintainers
- **Date:** 2026-12-29

## Context

ADR-0090 and ADR-0091 gave the solar pane's time knob time-scale
semantics, and ADR-0015's control-parity clause gave the pane a slider
row per constant its time expression references: `const t = now();
solar3d t` plays. Three defects followed from that shape:

1. **A literal pane had no knob.** `solar3d jd(2020, 7, 1)` and
   `solar3d now()` reference no tunable constant, so the pane showed no
   time knob at all, and the only way to move time was to retype the
   expression. The ADR-0090 promise ("drag the knob, watch the planets
   move") held only for one spelling of the command.
2. **The knob could not be scrubbed.** The row's window was recomputed
   around the LIVE value on every render, so every input re-centred the
   track on the new value and the thumb snapped back to the middle.
   Pointer moves compounded: the 2026-12-29 probe measured one 50% to
   80% drag moving the date +34,301 days, about 94 years, on a knob
   whose window is a quarter of that wide.
3. **The range input had no accessible name.** The visible label was
   not linked to the input, so a screen reader announced an unnamed
   slider (WCAG 2.4.6, 4.1.2).

## Decision

- **Every solar pane has a time knob.** When the time expression
  refers to tunable constants, the pane keeps its constant knob rows
  as today: their values are the constants, and the scene follows the
  expression. When it refers to none, the pane shows a synthetic
  anonymous `t` knob whose value is the scene's Julian Date. The `t`
  knob exists exactly when the pane has a solar scene and its time
  expression has no tunable constant; it is anonymous, writing no
  session constant and adding no history entry, and moving it rebuilds
  the scene at the chosen instant directly, leaving the submitted
  source text unchanged in history.
- **The knob's window is the sweep band's** (ADR-0107,
  `solar_time_span_for_band`); a fixed band's window does not depend on
  the shown orbit.
- **The window is anchored while it is scrubbed.** Its centre is the
  pane's drawn instant at the moment the pane is drawn, or the instant
  at the last structural change: a legend toggle, a frame preset, a
  sweep-selector change, a fresh submission, or the start of play.
  While the user drags, the track's min and max stay fixed and the
  value moves within them, so the pointer position maps proportionally
  to the date and the thumb stays under the finger. Pressing play
  freezes its own window from the current instant, as before; a legend
  or band change re-spans a running play without stopping it (the
  ADR-0091 rule, kept). The anchoring rule lives in a pure web helper
  so it is tested without a browser.
- **This supersedes "the window follows the value" for the solar knob
  only.** Curve knobs keep the ADR-0015/0055 window behaviour.
- **The knob has an accessible name.** Every solar time knob's
  `input[type=range]` carries `aria-label` = `solar3d-knob-label`
  ("Time (Julian Date)") followed by the knob's name, the play
  button's `aria-label` pattern; the play button's `aria-pressed` and
  label are unchanged.
- **The knob's value reads as a date** (ADR-0106): the value cell shows
  the calendar date and UTC time with the Julian Date beside it, and
  the epoch label as its title, so the scrub reads in calendar terms.

## Consequences

- `solar3d jd(2020, 7, 1)` and `solar3d now()` are scrubbable and
  playable like `solar3d t`; the submitted expression stays in history
  exactly as typed.
- A drag is linear: 50% to 80% of the track moves the date by 30% of
  the window, once. The knob re-centres only on a fresh pane, a legend
  toggle, a preset, a band change, or the start of play, so the
  ADR-0091 re-span and refit still land on those changes.
- The ADR-0091 re-span on a legend toggle re-anchors the window as a
  structural change; the reduced-motion press (ADR-0090, one twentieth
  of the span) rides along on the band's span, unchanged.
- The TUI gains no knob row: its time control stays the space bar
  (ADR-0015), and its play span keeps the ADR-0091 rule.
- Web helper tests pin the anchored-window rule (track min and max do
  not follow the live value while scrubbing; re-centre on a structural
  change); the browser regression pins the epoch line, the date on the
  knob, the accessible name, a knob on a literal pane, and a real
  50% to 80% pointer drag landing at 80% of the same window.
