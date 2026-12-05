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

## Amendment (2026-12-04): the harnesses get homes - headless in CI, VoiceOver on the Mini (issue #323)

Three harnesses were ADR-referenced but ran in no workflow. Decided
per script:

- `deep-audit.mjs` (1.4.10 per-locale reflow, 2.5.8, 1.4.12, 2.4.11,
  forced colors) and `history-walk.mjs` (the ADR-0093 regression) run
  in `a11y.yml` beside the standing suites, headless on the same
  `ubuntu-latest` runner and the same `_site` artifact; a failure
  blocks the deploy like the rest of the AA gate.
- `voiceover-audit.mjs`, `native-desktop-vo.mjs` and
  `native-terminals.mjs` need a logged-in macOS GUI with Terminal as
  the TCC responsible process - a hosted runner has no such session.
  They run via `vo-audit.yml` on the Mac Mini's self-hosted runner,
  which starts the same `scripts/a11y/run-a11y.sh` unattended entry
  point a human uses (Terminal hosts the run; the TCC reasoning is in
  docs/accessibility.md). The job fires only on `workflow_dispatch`:
  the suite takes the Mini's screen over for its whole run, so it is
  never scheduled and never triggered by a push. `verdict.sh` decides
  pass or fail from the run log, because `automation-run.sh` always
  exits 0. A public-repo caution recorded with the decision: the
  runner machine executes only this dispatch-only workflow, so fork
  pull requests never reach it.

## Amendment (2026-12-04): the desktop shell announces through the OS screen-reader channel (issue #345)

The 2026-11-03 amendment made the macOS desktop shell carry the
answer's announcement on focus, believing the shell's webview cannot
announce live regions. The first dispatched vo-audit runs showed both
halves of that mechanism are unreliable in practice: the webview's
live-region announcements come up only sometimes (two dispatched runs
silent, one speaking, same build and machine), and a programmatic
focus change inside the webview never surfaces as an accessibility
event through wry at all, so the focus fallback never announced
anything.

Decided:

- The shell (crates/tauri-app) gains an `announce` command that posts
  NSAccessibilityPostNotificationWithUserInfo with
  AXAnnouncementRequested on macOS and is a no-op elsewhere. The page
  calls it on the macOS shell when the answer lands; that native
  channel is deterministic where the webview's is not.
- In that same shell the answer region's live semantics are switched
  off (`aria-live="off"`), so the user hears the answer once, not
  twice. Browsers keep the live region: Safari announces it and the
  browser audits pin the mechanism; Chromium's macOS live-region gap
  stays an info in the PWA's screen-reader walkthrough.
- The shell also forces the web accessibility tree up at webview
  creation (the AXManualAccessibility key on WKWebView): the tree
  otherwise depends on the system marking the app
  accessibility-enhanced while it launches, a race an unattended
  launch can lose, and losing it silences every webview notification,
  not just live regions.
- Divergence note, as required by the 2026-11-03 amendment: the native
  announcement is macOS-only by nature; the Windows and Linux shells
  run Chromium, whose live regions reach their screen readers, so they
  need no replacement.

Enforcement stays with vo-audit's desktop leg: on a dispatched run,
the evaluated answer must be spoken after Enter.
