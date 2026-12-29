# Accessibility (WCAG 2.2 AA): audit and fixes

Living audit of epher against WCAG 2.2. Target: **Level AA** for the web/PWA
(and the Tauri shell, which wraps the same page). The TUI and CLI live in
terminals, so the applicable criteria are the keyboard-operability,
understandability, and theme-respect ones; the terminal emulator owns the rest
(contrast, font zoom, screen-reader output).

Contrast ratios below are computed (WCAG relative-luminance formula); text
checks use 4.5:1, non-text (UI component boundaries, focus indicators) 3:1.

## Web / PWA (and Tauri shell)

### Perceivable

| Criterion | Status | Evidence / notes |
|---|---|---|
| 1.1.1 Non-text content | PASS | Icon is a favicon (no alt needed). The entry is a native `textarea` (`aria-label="expression"`, ADR-0039's hints give every keypad key an accessible name: the `=` key announces ": Calculate the result"); the form submits on Enter. The graph SVG is `role="img"` with a `title` and an `aria-label` naming the plotted expression, and a visible caption (`y = <source>`) sits above it, the TUI pattern, ported (ADR-0009). The exported/SVG document keeps the same `role`, `title`, and `aria-label`, so a saved file is accessible outside the app too (ADR-0020). |
| 1.3.1 Info & relationships | PASS | Native `form`/`input`/`button`, `ul` history, `h1` (visually hidden: the app name). Keypad tabs are an APG tablist (`role="tab"`/`tabpanel`, `aria-selected`, `aria-controls`); each button's accessible name is its token label. The menu bar (ADR-0017/0032) follows the APG menubar pattern: a vertical `role="menubar"` rail (`aria-orientation="vertical"`) of top-level `role="menuitem"` icon buttons with the menu name as `aria-label` and tooltip, `aria-haspopup="menu"`/`aria-expanded`, dropdowns as `role="menu"` with `menuitem`/`menuitemradio` items (`aria-checked` marks the active theme and language, with a non-color ✓ marker). The mobile hamburger panel is one `role="menu"` with File/Edit/Theme/Language/Help group labels; the graph pane's options row (ADR-0020) holds the display toggles as real labelled `input[type="checkbox"]` form controls and the plot's adjustment sliders (ADR-0041's tuning strip) as `input[type="range"]` controls, focusable, keyboard-adjustable (arrows), each named by an `aria-label` whose words also appear in the tooltip, with `focus-visible` rings; the guide overlay (ADR-0018) is a `role="dialog"` with `aria-modal`, a labelled heading, an imperatively focused Close button, and a keyboard-scrollable body (`tabindex="0"`). The macOS-only "install the epher command" button (ADR-0011) is a native `button` after the status region; its outcome reports through the existing `role="status"` live region. |
| 1.3.2 Meaningful sequence | PASS | One fixed screen (ADR-0016): top bar (menus) → input → answer → history → keypad, top to bottom; the graph pane follows in DOM order. |
| 1.4.1 Use of color | PASS | No color-only information (result is text; errors are text). The graph's curve palette pairs each color with a visible caption at the curve's end (saved SVG) and the legend naming every expression (live pane), and the slider/checkbox row carries text labels (ADR-0020, ADR-0023). |
| 1.4.3 Contrast (AA) | PASS | All three themes (ADR-0017) record their ratios in the CSS comments at each token. Dark: `--text` on `--bg` 17.0:1; `--muted` history on `--bg` 6.6:1; `--on-accent` on `--accent` 10.0:1. Light: text 15.9:1, muted 6.3:1, accent-as-text 4.5:1 on the canvas / 4.8:1 on the panel, `--on-accent` 4.8:1. Night: text 12.1:1, muted 7.6:1, accent 7.4:1 / 7.1:1, `--on-accent` 7.2:1. TUI night text 12.1:1, hints 7.6:1, selection 7.2:1; TUI light result 5.9:1. SVG exports (ADR-0099) wear core's `SvgColors`, and the web palette test pins it to these same stylesheet tokens, so the recorded ratios hold for exported plots too. The web's fourth menu choice, System (ADR-0017 amendment), renders exactly the dark or the light token set above, whichever `prefers-color-scheme` names, so its ratios are those rows'. |
| 1.4.4 Resize text 200% | PASS | Fixed viewport with internal scroll regions; `overflow-wrap: anywhere` on results. |
| 1.4.10 Reflow | **FIXED** | Below 880px the panes stack as swipeable full-width panes (scroll-snap + pane-switch buttons); desktop column + graph side by side from 880px. Found 2026-12-03: the top bar's min-content is localized (381px in es/pt, 368 fr, 345 de/ar, 341 en, 328 hi) and exceeded 320px in seven of the eight locales, scrolling the hamburger off-screen (RTL spilled it on the left) — the old "no horizontal scroll at 320px" claim had only ever been asserted for the guide pages. Fixed: the pane-switch is shrinkable (ellipsis, 44px floor, full label stays as the aria-label) and below 360px the brand word goes visually-hidden (mark and accessible name stay). Asserted per locale at 320px by the deep suite. On touch, a 3D plot captures both swipe axes (touch-action: none) so a swipe rotates the surface instead of navigating away; the pane-switch buttons stay the non-gesture route back (ADR-0035); the 2D plot keeps pan-x, so the swipe-back gesture survives there. |
| 1.4.11 Non-text contrast | **FIXED** | Input boundary was 1.2:1 vs the page background (invisible field). Dark borders 3.5:1 vs `--bg`, 3.1:1 vs `--panel`; light borders 3.5:1; night borders 3.4:1 / 3.3:1. Focus indicators: see 2.4.7. Curves ≥3:1 in every theme, dark: accent 9.9:1, `#4da3ff` 7.0:1, `#ffb340` 10.3:1, `#c39dff` 8.4:1; light: accent 4.5:1, `#1e66c8` 5.2:1, `#9a5b00` 5.1:1, `#7a4bd6` 5.2:1; night: accent 7.4:1, `#ffb340` 11.6:1, `#ff9e8a` 10.3:1, `#e0483e` 5.1:1. |
| 1.4.12 Text spacing | PASS | No fixed line-heights that would clip. |
| 1.4.13 Content on hover | N/A | No hover-triggered content. |

### Operable

| Criterion | Status | Evidence / notes |
|---|---|---|
| 2.1.1 Keyboard | PASS | Native input + keypad buttons; Enter activates from the field; every keypad and menu button is reachable and activatable; the menu bar closes on Escape and every item is an ordinary tab stop (ADR-0017); the guide overlay closes with Escape and its Close button takes focus on open (ADR-0018); scrollable regions (result box, history box, graph pane, mobile menu panel, guide body) carry `tabindex="0"` so their content is keyboard-scrollable; the TUI keypad is always on screen and takes focus with Tab, switches its banks with Tab/Shift+Tab, moves with arrows, inserts with Enter, and returns focus with Escape (ADR-0019, ADR-0033); the TUI also takes the pointer (ADR-0034); on touch layouts, on-screen keypad presses never summon the device keyboard; they insert, compose, and submit without refocusing the entry, which only a tap on the entry itself focuses (ADR-0035): menus and popup items, keypad bank tabs and cells, and history lines all click, and the graph panel drags (2D pan / 3D orbit), wheels (zoom), and double-clicks (reset view); the TUI menus open with F9, move with arrows, activate with Enter, close with Escape; the TUI guide pager scrolls with Up/Down/PgUp/PgDn/Home/End and closes with Esc/q. The destructive gestures are two-step on the web (ADR-0094 amendment) as in the TUI: the first activation of the history clear (trash or typed) or the typed `reset` arms with a localised line in the result pane's live region, the same action again performs, any other interaction cancels, and a confirmed clear keeps its one-slot restore. |
| 2.1.2 No keyboard trap | PASS | Keypad buttons are ordinary tab stops; the TUI keypad focus closes with Esc (Tab cycles its banks, ADR-0019); both menu systems close with Escape; dropdowns hold no focus; the guide overlay closes with Escape or the Close button, which holds focus on open. |
| 2.3.3 Animation from interactions | PASS | Motion inventory: short color/opacity transitions (120–240ms), a one-shot guide-hit flash, and the mobile automatic pane slide (ADR-0035 amendment, 2026-12-29): when the app itself moves the view (a drawn plot, a long answer, a cleared pane) the strip eases across in 250ms through requestAnimationFrame, with `scroll-snap-type` lifted for the slide's duration and a touch settling it on the pane under the finger; the pane-switch buttons stay the instant `set_scroll_left` step. Under `prefers-reduced-motion` the automatic slide is that instant step too (asked at slide time). A global `prefers-reduced-motion` guard ("no animations exist today; guard any future motion") zeroes every animation/transition duration, forces `scroll-behavior: auto`, and drops the keypad-clip height transition; the deep suite sweeps computed styles under a reduced-motion browser and fails on any duration above the guard's 0.01ms floor or an infinite iteration count. The slide is script-driven, so a style sweep cannot see it: `scripts/browser/mobile-slide.mjs` (a11y job, motion allowed) asserts the slide's intermediate positions and its ~250ms length, the instant buttons, the touch settle, the restored snap points, and the instant jump under emulated reduced motion. |
| 2.4.1 Bypass blocks | N/A | Single screen; nothing to skip. |
| 2.4.2 Page titled | PASS | `<title>epher</title>`. |
| 2.4.3 Focus order | PASS | Document order: menu rail → input → answer → history → keypad → graph pane; on mobile the pane switch buttons follow the menus in the same top bar. |
| 2.4.4 Link purpose | N/A | No links. |
| 2.4.6 Headings & labels | **FIXED** | Entry has `aria-label`; the keypad's bare `=` key is named by its hint: ": Calculate the result" (ADR-0039). |
| 2.4.7 Focus visible | **FIXED** | Was: no styles (browser-default ring on a dark theme, inconsistent). Now: `:focus-visible` accent outline (9.9:1 vs `--bg`, 8.9:1 vs `--panel`); the accent button gets an inset dark-teal ring (10.0:1 on the accent surface; an outer ring would not contrast). |
| 2.4.11 Focus not obscured | PASS | No sticky/overlay content (AA; 2.4.12 AAA not targeted). |
| 2.5.7 Dragging movements (AA) | PASS | The drag-operable surfaces — 2D pan, 3D orbit (both `touch-action: none`), wheel zoom, the mobile pane swipe — each have a single-pointer/keyboard spelling: the tuning-strip sliders (ADR-0041) are `input[type="range"]` (single-pointer actuation on the track, arrow keys on focus, named by `aria-label`), double-click resets the view, and the pane-switch buttons are the non-swipe spelling of the swipe (ADR-0016). Asserted while a 2D and a 3D plot are live (named sliders present) and in the swipe layout (pane-switch present) by the deep suite. |
| 2.5.8 Target size (AA) | PASS | Keypad buttons ≥44×44px in a 5-column grid (64px with captions on, ADR-0041); tab buttons ≥44px wide and ≥34px tall, the hints toggle ≥40×34px; the history trash is a standard 44×44px icon button beside the heading (ADR-0041); menu bar buttons ≥44px and menu items ≥40px tall; guide example buttons are ≥44px tall and the graph toolbar's icon buttons (Clear, Copy SVG) ≥44px; the tuning strip's sliders (ADR-0041) sit on ≥32px rows with wide 7.5rem tracks; legend checkboxes ≥32px tall, the graph options ≥40px tall; the install-cli button is ≥48px tall (padding `0.5rem 1rem` on `0.95rem` text, ~48px). |

### Understandable

| Criterion | Status | Evidence / notes |
|---|---|---|
| 3.1.1 Language of page | **FIXED** | The landing page's static `html lang="en"` was updated at runtime by app.js, but the PWA never touched `lang` or `dir`; a runtime language switch (or a stored non-English preference) left the document `lang="en"` and LTR, so screen readers kept the wrong voice and Arabic never mirrored. Now a `use_effect_with` keyed on the localizer's locale sets `lang` and `dir` (`rtl` for Arabic) at boot and on every switch (ADR-0008); verified per locale by the deep suite. The guide pages set both per locale at build time. |
| 3.2.1/3.2.2 On focus/input | PASS | Focus lands in the field on load (intentional: it is the whole app); submit only updates the result region. |
| 3.2.3/3.2.6 Consistent navigation & help | PASS | The PWA is one fixed screen (ADR-0016) — the menu rail/hamburger, entry, and Help (guide) sit in the same place every launch; the site's header is one shared component, so nav and the Docs/help link keep the same relative order on every page. |
| 3.3.1 Error identification | **FIXED** | Errors already appear as text (announced); now also `aria-invalid="true"` + `aria-describedby="epher-result"` on the input while an error is showing. |
| 3.3.2 Labels | **FIXED** | The input always had an `aria-label`, but it (and the placeholder) were hardcoded English; a Spanish VoiceOver user heard "expression" mid-Spanish UI. Now localized via the `entry-label` / `entry-placeholder` Fluent keys (8 locales). Placeholder is a hint only. |
| 3.3.3 Error suggestion | PASS | Core error strings are descriptive ("division by zero", "unknown name …"). |
| 3.3.7 Redundant entry | N/A | Single step; history shows prior entries. |

### Robust

| Criterion | Status | Evidence / notes |
|---|---|---|
| 4.1.2 Name/role/value | PASS | Native elements only, no ARIA roles on divs. |
| 4.1.3 Status messages | PASS | Result is `role="status"` + `aria-live="polite"`, submit results and errors are announced without stealing focus. |

## TUI (terminal)

The terminal emulator provides font size, zoom, contrast themes, and
screen-reader output; the app must stay usable through them.

| Item | Status | Evidence / notes |
|---|---|---|
| Keyboard operability | PASS | All actions are keys (Enter evaluate, Esc clear, Ctrl+C / q quit); hints footer now shows them (`tui-hints`, localized). |
| Focus visible | **FIXED** | The terminal cursor now sits at the end of the input text every frame (was: wherever the shell left it). Width is unicode-aware. |
| Theme respect | PASS | No forced background colors; text colors are palette-based (`Color::Green` result, `DarkGray` hints), so user themes (incl. high-contrast) apply. |
| Screen-reader output | **FIXED** | The graph panel now carries a text caption (`y = <source>`) above the ASCII plot, so terminal screen readers announce what the plot shows. |
| Zoom/reflow | PASS | Layout is proportional (`Min(0)` history, fixed 20-row graph); 200% terminal zoom reflows. |

## CLI

Plain text in, plain text out, no ANSI colors, no interaction beyond stdin.
Theme-safe by construction; nothing to fix.

## IDE extensions (the language server's run documents)

Every extension renders a run's graphs from the same self-contained
SVG documents the server answers `epher/run` with (ADR-0102). Each
document wears one of the three themes' palettes and paints that
palette's canvas as its first drawn layer, so the ratios below hold
wherever the document lands: inline in a pane whose theme matched the
request, or in the system viewer an editor hands the file to. The
client mapping: VS Code sends the active editor theme's kind (light
themes get the light palette, dark and high-contrast the dark one);
JetBrains sends `JBColor.isBright()`; Visual Studio reads the shell's
tool-window background luminance; emacs, nvim, vim, and sublime take
the default dark canvas. The exports stay transparent (ADR-0055), and
their ratios are the web table's, per ADR-0099.

| Element (per theme, on the painted canvas) | Dark | Light | Night |
| --- | --- | --- | --- |
| text | 17.0:1 | 15.9:1 | 12.1:1 |
| tick labels (`--muted`) | 6.6:1 | 6.3:1 | 7.6:1 |
| curve 0 (the accent) | 9.9:1 | 4.5:1 | 7.4:1 |
| curve 1 | 7.0:1 | 5.2:1 | 11.6:1 |
| curve 2 | 10.3:1 | 5.1:1 | 10.3:1 |
| curve 3 | 8.4:1 | 5.2:1 | 5.1:1 |
| axes (foreground at 0.5) | 5.0:1 | 3.2:1 | 3.5:1 |

The gridlines (foreground at 0.15) and the region fills (curve color
at 0.18) sit below 3:1 by design: both are backdrop, the curve line
and its caption carry the information, which is the WCAG
1.4.1/1.4.11 reading the web table's entries already use. Every
document also carries `role="img"`, a `<title>`, an `aria-label`, and
a caption per curve, the ADR-0020 contract the exports always had.

## Native surfaces (scripted walkthroughs, ADR-0009 amendment 2026-11-03)

"Run the accessibility tests" covers every app surface and always includes
the real-screen-reader leg. The scripted harnesses:

- `scripts/a11y/native-terminals.mjs` (plus `tui_pty_drive.py`) drives the
  CLI and the TUI through a real pty: textual errors with real exit codes,
  zero ANSI escapes, the TUI keyboard hints footer, the textual result, the
  `y = <source>` graph caption above the ASCII plot, and no em-dash in any
  user-visible string. The REPL ships only in the unified `epher` binary
  (ADR-0011) on the same dispatch layer these checks cover.
- `scripts/a11y/native-desktop-vo.mjs` walks the macOS Tauri desktop shell
  (WKWebView, so WebKit's accessibility tree, which no other suite covers)
  under real VoiceOver. Recorded divergence (the introducing change,
  2026-11-04): wry never forwards live-region events, so `role="status"` is
  silent in the desktop shell. The app therefore hands the answer to the
  reader the way that shell does deliver: after a submit it focuses the
  answer text itself (made script-focusable, never in the Tab order) and
  two seconds later returns focus to the expression entry unless the reader
  has already moved on, so the next expression can be typed straight away.
  Browsers announce the live region natively and keep focus in the entry
  untouched. Measuring this needs the real tree, not just speech:
  `A11Y_AX_DUMP=1 node scripts/a11y/native-desktop-vo.mjs` prints the
  focused element and every static text after Enter.

A defect found on macOS is assumed present on Windows and Linux (one shared
source tree); fixes land cross-platform in one change. First walkthrough
finding (2026-11-03): the examples welcome line carried an em-dash in all
eight Fluent catalogs (`tui-examples-welcome`, `web-examples-hint`); fixed
to a colon join, matching ADR-0081.

## Automated runs (unattended)

`bash scripts/a11y/run-a11y.sh` runs all five legs with no human in the
loop. It opens `scripts/a11y/terminal-runner.command` in Terminal.app,
waits for the run, prints the summary, and exits 0 only when every leg
passed (`--detach` returns at once; `--wait-unlock <minutes>` waits for an
unlocked screen instead of refusing). The same entry point is what the
self-hosted Mac Mini runner job (`vo-audit.yml`, manual dispatch only,
`scripts/a11y/verdict.sh` decides from the log) runs in CI: the runner
has no grants of its own and needs none - it only starts Terminal and
reads the log.

Why a Terminal window: VoiceOver automation needs Apple Events (System
Events, VoiceOver) and Accessibility grants, and TCC decides on the
*responsible process*. This Mac's TCC database is write-sealed under SIP, so
nothing under an agent's own ancestry can be granted them: unsigned senders
are denied silently, and PPPC profiles require an MDM enrolment. Terminal.app
is Apple-signed and Apple's TCC policy exempts it, so a run started inside
Terminal holds those grants without any prompt. `open -a Terminal <file>`
needs no grant of its own, which is what makes the unattended start work.
Guidepup's documented CI path (`npx @guidepup/setup setup --ci`) also ends
in writing TCC.db and `/private/var/db/Accessibility/*`, both sealed here.

Preconditions and lifecycle: the Mac must be logged in with an unlocked
screen (the trigger checks `CGSessionCopyCurrentDictionary` and refuses with
exit 2, because a locked session has no window to walk); the run holds the
machine awake with `caffeinate`; before reporting it quits the app, quits
VoiceOver, and closes the Terminal window it borrowed. A run therefore
leaves no active session behind. Log: `/tmp/epher-a11y-latest.log`.

Auto-lock is off on this Mac (it stands in a secure room, so a lock screen
buys nothing and silently breaks unattended runs). Set 2026-11-04 after the
machine locked itself eight minutes into an idle gap while waiting on CI:

| setting | value | how |
| --- | --- | --- |
| Screen saver idle start | never | `defaults -currentHost write com.apple.screensaver idleTime -int 0` |
| Password after screen saver / display off | never | `... askForPassword -int 0` (and `askForPasswordDelay -int 0`) |
| Display sleep, system sleep | off | `pmset displaysleep 0`, `pmset sleep 0` |
| Hot corners | all disabled | no `wvous-*` keys in `com.apple.dock` |
| Auto logout | off | no `com.apple.autologout.AutoLogOutDelay` |
| Auto login | on | `autoLoginUser` in `/Library/Preferences/com.apple.loginwindow`, so a reboot returns to a logged-in desktop |
| Terminal window restoration | off | `defaults write com.apple.Terminal ApplePersistenceIgnoreState -bool YES` and `NSQuitAlwaysKeepsWindows -bool false`; without these, every launch restores the previous run's windows and the borrowed-window pile grows run after run |

`session-lock.py` reads those keys back and reports when the configuration
has changed, and `run-a11y.sh` surfaces that as a note, so a settings change
cannot quietly break the next scheduled run.

The `epher-a11y` zsh alias and the `/Applications/epher-a11y.app` shim are
superseded by the trigger (the shim could never be granted anything -
unsigned senders are denied silently); the alias still works as a manual
fallback.

## Marketing site (epher.org: landing, About, Privacy, guide pages)

The 2026 redesign (teal accent replacing amber) keeps the same bar.
Contrast values are recorded in `site/styles.css` (single source of
truth); the design rationale and research live in
`docs/research/modern-ui-accessibility.md`.

| Criterion | Status | Evidence / notes |
|---|---|---|
| 1.4.3 Contrast (AA) | PASS | light: text 17.0:1, muted 6.4:1, links 5.5:1, primary button 5.5:1. dark: text 16.9:1, muted 6.6:1, links 12.5:1, primary button 11.4:1. Hero figure (ADR-0101: the landing hero is an inline SVG `role="img"` styled from the theme tokens; labels measured against the figure's `--panel` background): light POI labels 15.86:1, tick labels 6.12:1; dark POI labels 15.27:1, tick labels 5.97:1. |
| 1.4.11 Non-text contrast | PASS | Icons/rings ≥ 3.7:1 (light) / 11.0:1 (dark); interactive control borders and card edges 6.8:1 (light) / 3.5:1 (dark, 3.1:1 vs panel). |
| 1.4.1 Use of color | PASS | No color-only indicators; links are underlined. |
| 2.1.1 Keyboard | PASS | The disclosure (hamburger) nav is a native `button`; the Docs item is a second disclosure button with its own panel of links; links are real anchors; no pointer-only interaction. |
| 2.4.1 Bypass blocks | PASS | Skip link on every page; single `main` landmark. |
| 2.4.7 Focus visible | PASS | 3px `--ring` outline, offset 2px; accent-filled controls use an inset ring in their text color. |
| 2.4.11 Focus not obscured | PASS | Sticky header is translucent; focus rings on header controls remain visible. |
| 2.5.8 Target size (AA) | **FIXED** | All interactive targets were ≥ 44×44 CSS px except the hero's `try this` link at ≈23.5px tall; its vertical padding raised it over the 24px AA floor (2026-10-31). Nav links, buttons, icon buttons, select, docs toggle all ≥ 44px (2.5.5 best practice, not just the AA floor). |
| 2.3.3 Animation from interactions | PASS | Only 150 ms color transitions; all motion disabled under `prefers-reduced-motion` (the docs chevron rotates under the same rule). Smooth scrolling is also disabled under the preference. |
| 4.1.2 Name, role, value | PASS | Menu button: native `button` + visually-hidden label + `aria-expanded` + `aria-controls`; nav is a labelled `nav` landmark. |
| 3.1.1/3.1.2 Language | PASS | `lang`/`dir` track the active locale (RTL for Arabic) on all pages; guide pages bake both in at build time. |
| 2.4.5/ARIA APG nav | PASS | Disclosure pattern per the WAI-ARIA Authoring Practices, twice over: the hamburger nav and the Docs menu both use `hidden` to remove collapsed links from the tab order, Escape closes and restores focus, click-outside closes, link activation closes. A `<noscript>` style shows the links stacked when JavaScript is off. Desktop never hides the nav behind the button. |

## Known gaps (tracked elsewhere)

None at the moment: the UI is fully localized (ADR-0008) and the
automated axe scan runs in the `a11y` Playwright suite (ADR-0009).

## How to re-verify

1. **Contrast**: recompute ratios (formula above) after any color change; the
   3:1 boundary rule applies to borders and focus indicators.
2. **Keyboard**: Tab input → button; Enter evaluates; button activates via
   Enter and Space; no outline is removed without a `:focus-visible`
   replacement.
3. **Screen reader**: page reads h1, labeled field, result announcements;
   `aria-invalid` flips on errors.
4. **TUI**: cursor is visible in the input field; hints line shown; `graph`
   shows the caption; all keys work with a screen reader's pass-through.
5. **Automated** (`scripts/a11y/`, ported from the trains project's
   harness): `node scripts/a11y/audit.mjs` is the headless leg; an
   axe-core scan (the wcag2a/2aa/21a/21aa/22aa rule tags, zero
   violations required) of every state; desktop dark/light/night
   switched through the app's own Theme menu, the graph pane with 2D
   and 3D plots drawn, the guide overlay open, and the mobile layout
   (baseline, hamburger open, post-auto-slide); plus a
   Chromium-accessibility-tree layer that asserts what a screen reader
   consumes (named controls, the keypad tablist, the live status region
   announcing the answer, named tab stops) and a computed-contrast
   layer that recomputes every theme token (text 4.5:1, non-text 3:1)
   and the symbol-glyph buttons axe cannot resolve (>= 4.5:1).
   axe's unresolved color-contrast targets are either computed in the
   suite (glyph buttons) or covered by this audit (plot-SVG text) and
   the uncovered baseline scans. `node scripts/a11y/voiceover-audit.mjs
   --vo` is the real-screen-reader leg (GuidePup driving VoiceOver;
   run under Terminal via `~/.epher-vo-audit.command`): it asserts what
   VoiceOver speaks while a keyboard user tabs in; page structure,
   the expression field's label, the keypad keys' purposes, silent-stop
   freedom; and records result announcements as info (Chromium on
   macOS does not deliver aria-live to VoiceOver in any form; Safari
   does; the live-region mechanism itself is asserted by the AX
   layer). The website has its own leg,
   `node scripts/a11y/site-audit.mjs` (the landing, features,
   examples, scripts, guide, reference, IDE and privacy pages): the
   same axe scan plus the two AA perspectives; a blind screen-reader
   user (landmarks, one h1, named controls, the skip link as the
   first tab stop that really moves focus to #main, unique page
   titles, identical link text never going to different
   destinations, no silent keyboard stops) and a low-vision user
   (axe contrast with symbol glyphs self-computed, visible focus
   indicators on real keyboard stops, reflow at 320px, no uncontained
   overflow at 200% zoom, every zoom-scrollable region
   keyboard-reachable). `node scripts/a11y/deep-audit.mjs` adds the
   deep pass the standing suites don't cover: every guide LOCALE (the
   site suite walks guide/en only; CJK and Devanagari reflow, RTL
   baking), the PWA switched through all 8 locales the way a user does
   (Settings menu → language item; `lang`/`dir` asserted per locale,
   localized entry name intact, and the app's own reflow at 320px per
   locale — no page-level horizontal overflow and the hamburger inside
   the viewport on both edges, which the 2026-12-03 audit found failing
   in seven locales before the fix), WCAG 2.5.8 target size (24px, no
   inline-link exception for non-inline targets), 1.4.12 text-spacing
   override without loss, 2.4.11 focus-not-obscured on a real Tab walk
   (with a re-settle so a one-frame skip-link style swap doesn't read
   as an overlay), and forced-colors (Windows High Contrast) field
   boundaries; 2.5.7 single-pointer alternatives asserted while a 2D and
   a 3D plot are live plus the pane-switch buttons in the swipe layout;
   and the reduced-motion guard's 0.01ms floor read back on every
   element (2.3.3). Both suites gate every deploy in CI (the
   `a11y` job of the shared site build, which preview and pages
   publish jobs require). The real-screen-reader leg's own harness
   hardening (2026-10-31, first fully-clean run after the OS-session
   VO state cleared on reboot): `--window-size` is clamped by this
   Mac's small display work area (~800px), which silently flipped the
   app into its mobile layout; the leg now emulates 1280×900 via CDP;
   the Tab walk starts from the page's first stop (rewind to the rail
   brand) so it never misses the field mid-page; menu items are
   asserted through the real keyboard path (Tab to the menubutton,
   Enter opens, Tab into the items; programmatic clicks move neither
   focus nor the VO cursor, so nothing is spoken); a silent Tab stop
   on an element that has an accessible name in the AX tree counts as
   a poll-timing artifact (delivery is intermittent, not absent),
   only an UNNAMED silent stop fails. Baseline 2026-10-31: PWA 0
   failures, website 156 checks 0 failures, deep pass 101 checks 0
   failures, real VoiceOver 6/6 (result announcement stays an info:
   Chromium on macOS does not deliver aria-live to VoiceOver; Safari
   does; engine gap, not markup).
