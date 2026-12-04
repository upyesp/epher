# ADR-0099: the SVG export wears core's palette, and a web test keeps the stylesheet honest

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-04

## Context

Issue #325: the SVG export's palette (`SvgPalette` in core's
`graph_svg`) carried the three themes' colours as literals whose doc
comment promised they mirror the web stylesheet's `--accent`,
`--curve-*`, `--text`, and `--muted` custom properties. Nothing
enforced the promise: a colour change in the stylesheet silently left
exports (desktop, CLI, web download) on the old palette. Triage also
corrected the claim that the TUI was a third copy: it holds no colour
data (its hex values are contrast notes in comments only).

## Decision

One copy of the export's seven colour slots per theme stays in core:
`SvgPalette::colors()` returns a public `SvgColors` struct whose fields
are named after the custom properties they mirror, and the export
draws only from it. The drift mechanism is an equality check where the
other copy lives: `crates/web/tests/palette.rs` parses
`crates/web/index.html`'s theme token blocks and curve rules and fails
the build on any disagreement, in either direction.

No palette module below the core, as the triage sketch suggested. The
export already takes the palette as an argument at every call site, so
there is no call-site gap to close; web already depends on core; and
the only crate entitled to read the stylesheet is web itself, so the
check sits there rather than widening the reuse ladder (ADR-0053) by
one crate for a single comparison.

## Consequences

- A colour change must land in both copies or CI fails; the failing
  assertion names the theme and slot, so the fix is mechanical.
- The palette is public data instead of a private tuple; anything
  outside core can read exactly the values the export draws.
- The contrast tables in `docs/accessibility.md` describe the
  frontends; an export wears precisely the checked palette of the
  theme it names, so those ratios hold for exports too.
