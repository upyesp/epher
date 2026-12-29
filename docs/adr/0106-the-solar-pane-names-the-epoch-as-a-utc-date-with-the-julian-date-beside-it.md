# ADR-0106: the solar pane names the epoch as a UTC calendar date with the Julian Date beside it

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-29

## Context

The `solar3d` pane drew the sky at an instant and never said which one.
An astronomer thinks in calendar dates; the time knob printed a bare
Julian Date (`2461404.057`), which has to be converted by hand to know
the day being watched. The pane could not show a date either, because
nothing below the frontends formatted one: the `date`, `time` and `iso`
builtins (ADR-0037) already convert a Julian Date by Meeus chapter 7
with a rounding-and-carry rule, but that conversion was the language's,
not a label a pane could reuse, and a frontend formatting dates by hand
is how two surfaces drift apart.

Two further facts shaped the decision. The knob's JD was printed at
three fixed decimals (`2461404.057`, `2459031.500`), and the epoch line
and the knob would have shown the same instant in two spellings unless
one spelling was chosen for both. And a Julian Date is not always
convertible: the language's conversion refuses a date before its epoch
(JD 0) and any non-finite input, and a label must never be the reason a
pane fails to draw.

## Decision

- **Core owns the conversion and the spelling, and no frontend formats
  a date or a Julian Date by hand.** `epher_core::astro::jd_date_time(jd)`
  returns `YYYY-MM-DD HH:MM` through the same Meeus ch. 7 conversion
  `date`/`time`/`iso` use, with their rounding and carry behaviour, so
  the pane and the language always agree. It is to the minute: a pane's
  epoch line and knob do not need seconds, and a play tick moves the
  inner planets by hours at the least. Years before 1 keep
  astronomical numbering's sign (`-4712-01-01 12:00` is JD 0). A
  Julian Date before the epoch, or one that is no number at all
  (NaN, infinite), is an error.
- **One Julian Date spelling.** `jd_label(jd)` prints `JD ` and the
  number with at most three decimals (about a minute and a half of
  time), trailing zeros dropped: `JD 2459031.5`, `JD 2461404.057`,
  `JD -1`. The epoch line and the knob's value share it, so the two
  can never disagree in precision.
- **The epoch label.** `solar_epoch_label(jd)` is
  `YYYY-MM-DD HH:MM UTC · JD <jd>`, for example
  `2020-07-01 00:00 UTC · JD 2459031.5`: the date for the astronomer,
  the JD for the script that asked for it. When `jd_date_time` errors,
  the label degrades to `jd_label` alone (`JD -1`) instead of an error
  on the pane.
- **Where the pane shows it.** The web pane prints the drawn scene's
  epoch label in an epoch line under its "Solar system" title (a
  `<p class="solar-epoch">` carrying `solar_epoch_label(scene.jd)`),
  and the time knob's value cell goes through
  `epher_web::solar_knob_value` (`SolarKnobValue`): the cell's text is
  the calendar date and UTC time (`date_time`), the Julian Date sits in
  an adjacent muted span (`jd`), and the cell's `title` is the epoch
  label; a JD the calendar refuses degrades to the Julian Date alone
  in both places (`jd: None`). Below 880 px the JD span is hidden so
  the track keeps its length, the JD staying in the cell's title and
  in the epoch line. Both follow the value during a scrub and a play,
  so the date always names what is drawn.

## Consequences

- A Julian Date before the calendar epoch shows as the JD alone; the
  pane, the knob, and the play still work, and nothing on the pane
  errors over a label.
- The date agrees with `date(jd)`, `time(jd)` and `iso(jd)` to the
  minute, including the carry of a JD that rounds up to the next minute
  or past midnight, because it is the same conversion.
- The knob's value cell is wider than the three-decimal number it
  replaced; the pane's layout gives the row the room.
- Core test `the_epoch_label_names_the_date_and_the_julian_date`
  (`crates/core/tests/solar_span.rs`) pins the format, the shared JD
  precision, the carry, the negative year, and the degradation; web
  tests
  `a_solar_time_knob_shows_the_date_and_time_with_the_julian_date_beside_it`
  and `a_solar_time_knob_degrades_to_the_julian_date_before_the_calendar_epoch`
  (`crates/web/tests/graph.rs`) pin the knob's value cell.
- The TUI gains no date row in this decision: its ASCII renderer
  draws the scene's glyphs and has no epoch line, and its play span
  rules (ADR-0090/0091) are untouched.
