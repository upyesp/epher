# ADR-0101: the landing hero is an accessible inline SVG graph (supersedes 0083)

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-18

## Context

ADR-0083 made the landing hero a real composite capture of all five
surfaces. At the hero's rendered size the montage is illegible: five
overlapping screenshots squeezed into roughly 437×247 on a desktop
viewport and ~360px wide on a phone become unreadable thumbnails, and a
raster cannot retheme with the page, adapt to width, or describe
itself to a screen reader beyond one `alt` string. The front-page
review (spec #373) flagged the surface as the page's centerpiece
failing its job.

## Decision

The landing hero is an inline SVG figure plotting y = x² − 5x − 6
(ticket #377) — the same quadratic the terminal card's second command
solves, so the hero demonstrates the product's actual output. The
figure styles itself from the theme's CSS custom properties (light and
dark, no bitmap), carries `role="img"` with a localized `<title>` as
its accessible name and a localized `<desc>`, and a localized visible
caption: `hero-figure-title`, `hero-figure-desc`, and
`hero-figure-caption` in all eight catalogs, with the static English
markup as the no-JavaScript fallback. `site/img/hero.png` remains the
`og:image` (and `twitter:image`): link previews keep showing a real
capture of the surfaces.

## Consequences

- **ADR-0083 is superseded for the landing hero**: no `<picture>`, no
  `hero.webp` on the page, and the `hero-shot-alt` catalog key is
  removed. ADR-0083's record stands unchanged.
- **The og:image remains a real capture**: refreshing the preview
  still means re-shooting the surfaces and regenerating `hero.png`.
- **The figure is styled text, so it keeps the site's accessibility
  bar**: label contrast is recorded in `docs/accessibility.md`
  (ADR-0009's values-recorded gate), labels hold a readable size at
  320px viewports, and geometry or color changes re-verify both.
