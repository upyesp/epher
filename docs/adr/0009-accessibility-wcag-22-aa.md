# Accessibility: WCAG 2.2 AA for the web/PWA, keyboard-first terminals elsewhere

- Status: accepted
- Date: 2026-08-13

Accessibility is an architecture constraint, not a styling afterthought. The
web/PWA, and therefore the Tauri shell, which wraps the same page, targets
**WCAG 2.2 Level AA**, verified per criterion in `docs/accessibility.md`. The
TUI and CLI target the criteria that a text application controls: full
keyboard operability, a visible focus/cursor, palette-based colors that respect
terminal themes (including high-contrast ones), and text alternatives inside
the app (e.g. a graph caption) since the terminal emulator owns font size,
zoom, and screen-reader output.

Consequences for the architecture:

- **Native controls first.** The web frontend uses a real `form`/`input`/
  `button`, `ul` history, and a single `h1`, no ARIA roles on divs, no custom
  widgets. Keyboard activation, focus order, and names come for free.
- **Contrast is a review gate.** Text 4.5:1, non-text (field boundaries, focus
  indicators) 3:1, computed from the WCAG relative-luminance formula; the
  values for the current theme are recorded in `docs/accessibility.md` and
  must be recomputed whenever colors change.
- **Status messages via live regions.** The result area is
  `role="status"`/`aria-live="polite"`; errors additionally set
  `aria-invalid` + `aria-describedby` on the input. Errors never rely on color
  alone.
- **i18n and a11y move together.** The `lang` attribute must track the
  Localizer-resolved locale (ADR-0008) and `dir="rtl"` when Arabic is active;
  labels and placeholder text move to Fluent catalogs at the same time as
  locale detection lands in the web app.
- **Verification.** The axe-core scan in the headless-Chrome suite
  (`scripts/a11y/audit.mjs`, puppeteer + axe-core, the trains
  project's harness ported) is the automated leg: it scans the
  wcag2a/2aa/21a/21aa/22aa rule tags across the app's states, desktop
  dark/light/night switched through the app's own Theme menu, the
  graph pane with 2D and 3D plots drawn, the guide overlay open, and
  the mobile layout (baseline, hamburger open, and after the
  auto-slide); alongside a Chromium-accessibility-tree layer that
  asserts what macOS screen readers consume, and a computed-contrast
  layer over the theme tokens. The real-screen-reader leg
  (`scripts/a11y/voiceover-audit.mjs --vo`, GuidePup driving
  VoiceOver, run under Terminal) asserts what VoiceOver speaks to a
  keyboard user. The policy is zero violations; axe's only allowed
  "incomplete" results are color-contrast on targets it cannot resolve
  (symbol-glyph buttons, whose contrast the suite computes itself from
  the WCAG relative-luminance formula and asserts >= 4.5:1; plot-SVG
  text, which the palette audit below covers; and elements behind an
  open overlay, which the uncovered baseline scans cover). The hand
  audit in `docs/accessibility.md`, contrast math per theme,
  keyboard and screen-reader walkthroughs, remains the human leg
  that catches what static rules cannot. (Amendment 2026-10-25: the
  suite was first recorded as a Playwright suite; it ships as the
  puppeteer harness the project actually runs.)

## Amendment (2026-11-03): every app surface is in scope, the screen
## reader leg always runs, and fixes are cross-platform

When Pete asks for accessibility tests, the run always includes the
real-screen-reader leg (VoiceOver); it is never skipped or deferred for
convenience. The tested surfaces are the website, the PWA, and, on
macOS, the Tauri desktop GUI, the TUI, the REPL, and the CLI.

A defect found on macOS is assumed to exist in the Windows and Linux
builds as well, because every surface ships from one shared source
tree: the shell wraps the same page on all three desktop systems, and
the TUI, REPL, and CLI are the same Rust crates everywhere. Fixes
therefore land on every platform in the same change; a macOS-only
patch is not acceptable. Where a platform genuinely cannot share a
fix, the divergence must be recorded in the change that introduces
it.

The web harnesses (`scripts/a11y/audit.mjs`, `site-audit.mjs`,
`voiceover-audit.mjs`) already cover the website and the PWA. The
native-surface leg (desktop GUI, TUI, REPL, CLI under VoiceOver)
starts as a scripted manual walkthrough recorded in
`docs/accessibility.md` until a harness for it lands.

## Amendment (2026-12-03): features too, and two more screen readers

ADR-0099 widens the same-change rule from fixes to features (within one
release train, on every frontend that can host the feature) and names
the mobile legs: XCUITest accessibility audits and the Android
Accessibility Test Framework on every pull request, and real-device
VoiceOver (iOS) and TalkBack walks per train. The iOS and Android apps
are native UIs (ADR-0098), so the "same page" reasoning above covers
the web app, the PWA and the desktop shell, not the phones.
