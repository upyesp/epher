# ADR-0035: Mobile PWA usability: the onscreen keypad is the primary input, and a drawn plot slides into view

Date: 2026-08-25 (amended 2026-08-26)

Status: Accepted

## Context

This ADR is the mobile PWA's usability contract: on a touch viewport
(under 880px, the same breakpoint ADR-0029/0030/0031 use) the onscreen
keypad is the primary way to enter expressions, the result of every
command must land where the user can see it without extra gestures, and
a touch on the graph must act on the graph, not the navigation around
it. The keypad's focus discipline below came first; later amendments
folded in the graph pane's auto-slide, first codified in ADR-0029,
the 3D swipe rotation, the kind-aware width slider, the slide back
after a clear, and the per-kind width memory, so the contract reads as
one piece.

On the mobile PWA every on-screen keypad press ended by refocusing the
expression entry, ADR-0016's rule, "focus returns to the input so typing
continues". On a desktop that is pure convenience: the pointer hands the
keyboard the focus it needs for the next keystrokes. On a touch device it
is a bug: programmatic focus of a textarea opens the soft keyboard, so
each tap of the keypad (which occupies the bottom of the fixed viewport,
ADR-0016) summoned the device keyboard, which slid up and covered the
keypad the user was pressing.

The project had already accepted the mirror image of this fix once:
ADR-0030 blurs the entry after the mobile auto-slide to the graph pane
because a freshly drawn plot should not sit under a keyboard. The keypad
press was the same problem at higher frequency, every press, not just
plot draws.

## Analysis

- **The keypad is the keyboard's stand-in on touch.** The whole point of
  the on-screen keypad on mobile is to *replace* typing; summoning the
  device keyboard after each press defeats it. When the user wants to
  type, they tap the entry, that is the gesture that should open the
  keyboard.
- **Desktop behavior is load-bearing.** ADR-0016's focus-return matters
  with a physical keyboard: click a function, keep typing. Nothing about
  the desktop should change; the fix is conditional on the layout.
- **The tap itself already leaves the entry** in most mobile browsers
  (focus moves to the button, the keyboard closes). Blurring explicitly
  covers the rest (browsers/webviews that keep the entry focused through
  a button tap) and makes the close deterministic rather than incidental.
- **Composition must survive the blur.** Successive keypad presses build
  one expression, and the next insertion point must always be immediately
  after what was just inserted, including mid-string: with the caret
  between two characters, a press inserts there and leaves the caret right
  after the inserted token; a press over a selected range replaces the
  range and leaves the caret after the replacement. But the blur that
  closes the mobile keyboard is also the moment the DOM selection dies
  (Chromium zeroes it), and the button's mousedown default action steals
  focus *before* the click handler runs, so at press time the DOM
  selection is already gone, unreadable. The selection therefore lives in
  app state, not the DOM: a cell holding a `(start, end)` range. It is
  mirrored by a document `selectionchange` listener while the entry owns
  focus (every user caret move and selection drag fires it), refreshed at
  each keypad mousedown; the handler runs before the default
  focus-stealing action, the last moment the entry's true selection is
  readable, and updated by every keypad action, by history picks, and by
  guide code loads (both put the cursor at the end of what they load).
  Keypad presses read the cell alone; keyboard activation of a keypad
  button (Tab + Enter) skips mousedown and relies on the mirror. On
  desktop the entry is refocused after each press, so the DOM and the
  cell stay in step either way.
- **Scope.** Every keypad action takes the same path, `Text`, `Call`
  (functions), `Backspace`, `Clear`, and `Submit` (`=`), so one change
  in the shared handler covers all of them. The `mobile_layout()` gate
  is the same 880px breakpoint ADR-0029/0030/0031 use, so the behavior
  tracks the layout flip.
- **The keypad is the primary input on touch; the device keyboard opens
  only for a touch inside the entry.** That rule extends to everything
  that loads text into the entry from outside it: picking a history
  line and clicking a guide code button load the text with the cursor
  at its end, and on mobile they do *not* refocus the entry; the
  floating keyboard stays closed, and the keypad composes from the
  loaded text. (The earlier "picks keep focus because loading a line to
  edit requests the keyboard" reading is reversed: the pick itself is
  the edit gesture, and the keypad is what edits.) Desktop keeps
  ADR-0016's focus return for both.
- **A drawn plot must be seen, not discovered (ADR-0029).** The mobile
  layout holds the calculator and graph panes in a horizontal strip,
  the graph is one slide away. A user who submits `graph x ^ 2` and
  stays on the calculator would otherwise have to go look for their
  result. When a submitted `graph` or `graph3d` command draws a plot,
  the submit path slides the strip across to the graph pane; the same
  discrete instant jump the pane-switch buttons use (reduced-motion by
  construction, WCAG 2.3.3). Only successful draws slide: errors,
  `graph clear`, and plain evaluations leave the view alone, and the
  desktop layout (panes side by side, no strip) never scrolls. The
  slide pairs with ADR-0030's blur: dropping the entry's focus closes
  the device keyboard so the fresh plot is not sitting under it, and
  the plot is ready for touch rotation.
- **A swipe on a 3D graph rotates it, horizontally included.** With
  the graph pane in view, a swipe gesture on a 3D surface must orbit
  the surface, whichever axis the finger moves along: the vertical
  swipe already rotated (the strip only scrolls horizontally, so the
  browser never claimed it), but a horizontal swipe was captured by the
  strip's own pan and slid the pane back to the calculator; the graph
  the user was manipulating vanished mid-gesture. The 3D SVG therefore
  declares `touch-action: none`, and the rule's selector needs the
  extra specificity (`.plot-box svg.graph3d-svg`) because the 2D rule
  `.plot-box svg` (0,1,1) outranks a bare class (0,1,0), the original
  selector silently lost and the swipe kept panning. The 2D plot keeps
  `pan-x`: a 2D graph does not orbit, so a horizontal swipe there
  remains the swipe-back-to-the-calculator gesture, and the pane-switch
  buttons are the always-available spelling of that same move.
- **The width slider follows the graph kind on mobile, and remembers
  each kind's value independently.** On the small screen the thickness
  slider's range was the layout's alone (ADR-0031): 0–0.2 step 0.01
  for every graph, which is right for a 3D wireframe but starves a 2D
  curve of the desktop's 0.1–4 step 0.1 range. A 3D surface therefore
  keeps the thin range with its 0.1 default, while a 2D-only graph
  gets exactly the desktop slider, range, step, and the desktop
  default (1.0). A single shared width was wrong: one remembered value
  applied to every new graph, so a width picked for a 2D curve re-
  shaped (or got re-clamped onto) every later 3D surface and vice
  versa. The widths are therefore stored per kind (`epher-line-width-2d`
  / `epher-line-width-3d`, falling back to the legacy shared key and
  then the kind's default), each kind renders with its own value, a
  2D curve at 2.5 stays 2.5 while a 3D surface sits at 0.15, and the
  slider shows and edits the kind in view (3D while any surface is
  plotted). Desktop keeps its one shared width, unchanged.
- **A cleared graph pane is nothing to look at, slide back.** The
  mirror of the draw slide (ADR-0029): on mobile, once the graph pane
  has been emptied the view slides back to the calculator. The Clear
  Graph button always empties the pane, so it always slides back; the
  `graph clear` and `graph3d clear` commands slide back exactly when
  they leave the pane empty; a `graph3d clear` with a 2D curve still
  plotted keeps the pane in view, because there is still a graph to
  look at. The submit path knows both facts at the right moment: it
  remembers whether the pane had content before the loop and whether
  anything remains after it.

## Decision

`on_keypad` no longer refocuses unconditionally. After a press it checks
`mobile_layout()`: on touch layouts it blurs the entry (closing the
device keyboard, explicitly and always), and on desktop it keeps
ADR-0016's refocus exactly as before.

Every keypad press inserts at the stored selection, a mid-string caret
lands the insertion there, a selected range is replaced, and moves the
insertion point to immediately after what was just inserted. Because the
mobile blur zeroes the DOM selection, the selection lives in a cell that
the `selectionchange` mirror and the keypad mousedown refresh keep
current, and each action rewrites it to its new position; a press on an
unfocused entry therefore still lands on the right spot, without ever
summoning the soft keyboard. `C` and `=` reset the cell to 0, history
picks and guide code loads set it to the end of the loaded text.

History picks and guide code loads follow the same touch rule: on
mobile they set the text and the cursor cell but do not refocus the
entry, so the device keyboard stays closed; on desktop they focus the
entry as before.

On mobile, a submitted command that draws a plot slides the graph pane
into view immediately: the `graph` and `graph3d` success arms emit the
graph-pane scroll from the submit path, only under `mobile_layout()`,
and drop the entry's focus at the same moment (ADR-0030) so the
keyboard closes over nothing the user needs. The slide is the pane
switch's own discrete jump; nothing else, errors, clears, plain
evaluations, or any desktop submit, moves the view.

With the graph pane in view, a swipe on a 3D surface orbits it on both
axes (`touch-action: none` on the 3D SVG, with the selector specificity
needed to beat the 2D `pan-x` rule); the 2D plot keeps `pan-x`, so
swiping back to the calculator works exactly there and the pane-switch
buttons cover the same move everywhere.

On mobile the width slider's range is the graph kind's: a 3D surface
keeps ADR-0031's 0–0.2 step 0.01 with the 0.1 default, a 2D-only graph
gets the desktop range (0.1–4 step 0.1) and the desktop default. Each
kind remembers its own width, stored under its own key and restored
when its kind is in view, and each kind's plot renders with its own
value; the slider shows and edits the kind in view. Desktop keeps one
shared width, unchanged.

On mobile, a clear that empties the graph pane slides the view back to
the calculator: the Clear Graph button always (it empties the pane by
definition), and the `graph clear` / `graph3d clear` commands exactly
when nothing remains plotted.

## Consequences

- On mobile, the keypad is a closed system: presses compose, submit,
  clear, and backspace without the device keyboard ever appearing, and
  history picks and guide code loads enter text the same way; the
  result panel stays visible because nothing slides up to cover it.
  Touching inside the entry is the only gesture that opens the
  keyboard for typing.
- Desktop behavior is byte-identical to ADR-0016.
- The Playwright battery pins the contract in a headless browser (the
  soft keyboard itself cannot be emulated, so the test asserts the
  honest proxy): on a mobile viewport, after a keypad press the
  textarea does not own focus; on a desktop viewport it does, and typed
  keys land in the entry. Insertion-point behavior is asserted
  behaviorally on both layouts: consecutive presses compose; a
  mid-string caret (positioned by keyboard, then blurred by the press
  itself) inserts at the caret and the next press lands immediately
  after the just-inserted token; a selected range is replaced and the
  next press continues right after the replacement; `C` and `=` reset
  the insertion point to 0. On a mobile viewport a history pick loads
  the expression without the textarea gaining focus and a following
  keypad press composes at the end of it; on a desktop viewport the
  pick focuses the entry.
- The `mobile-scroll` suite (v0.4.17, ADR-0029) pins the auto-slide:
  mobile `graph` and `graph3d` submits slide (the strip's scroll
  reaches the graph pane and the pane-switch state follows), `graph
  clear` and failed graphs do not slide, and desktop submits never
  scroll. Focus stays with the entry's rules above, on mobile the
  slide drops it, so the keyboard closes over the fresh plot.
- The `mobile-graph` suite pins the new rules with CDP-dispatched
  touch swipes and slider reads: a horizontal swipe across the 3D plot
  rotates the mesh without moving the strip, a vertical one rotates
  too, a horizontal swipe on a 2D plot still slides the strip back to
  the calculator; the Clear Graph button and the clear commands slide
  the view back exactly when the pane ends up empty (a `graph3d clear`
  with a 2D curve left does not); the width slider carries the 3D
  range (0–0.2/0.01, default 0.1) or the desktop range (0.1–4/0.1,
  default 1.0) with the graph kind, each kind renders its own
  remembered width (2.5 and 0.15 side by side), flips restore each
  kind's value, both survive a reload, and desktop attributes stay
  byte-identical. The suite types commands with focus({preventScroll})
  because the browser's own caret reveal would otherwise scroll the
  strip during the test.
- `docs/accessibility.md` records the behavior; no guide change; the
  guide never described the web keypad's focus handling, only its
  contents.

## Amendment (2026-08-27): the arrow-key 3D hint is not displayed on touch layouts

The 3D pane hints "Drag to rotate · arrow keys rotate · non-zero rotation
sliders spin" under every plot. On a touch layout the arrow keys do not
exist, rotation is the swipe this ADR already defines, so the hint
advertises an unavailable affordance. The hint is not displayed under the
mobile media query (<880 px): `.graph3d-hint { display: none }` hides it
for touch layouts (and screen readers, `display: none` removes it from
the accessibility tree, so mobile users never hear about arrow keys
either). Desktop, the TUI, and the web at ≥880 px keep the hint.

## Amendment (2026-08-27): two line-width sliders on every display, and the examples page stages code into the app on touch

The kind-aware width slider (amended above) tied the range to the mobile
layout; desktop kept one shared width. The slider is now **two controls
on every display, one per graph kind, only the kind in view shown**: 2D
0–4 step 0.1 (default 1.0), 3D 0–0.2 step 0.01 (default 0.1). Desktop
remembers each kind independently too (`epher-line-width-2d` /
`epher-line-width-3d`, legacy shared key seeds both), and each kind
renders its own value. Placement: desktop, the pane toolbar right of
**Copy SVG**; mobile, its own row below the toolbar (the `.graph-width`
flex-basis under the 880px media query), where it stays a
finger-friendly target. This supersedes ADR-0031's mobile-range
paragraphs and the earlier per-kind-on-mobile clause of this ADR.

The Examples page hands examples to the app on touch (ADR-0036
amendment): a tap on an example copies it, stages it under the
`epher-example` localStorage key, and opens `/pwa/`, where the app
consumes it into the entry with the cursor at its end, on mobile
without summoning the device keyboard, the same rule as guide code
loads. The copy button still only copies.

## Amendment (2026-08-28): the app fits the space the browser actually shows

Mobile browsers reserve screen area for their chrome, the address bar
on top, and on browsers like Microsoft Edge a navigation bar at the
bottom, and an installed PWA hands that space back. The Calculator
page must never be obscured by either, in the browser or installed.

The web app now detects the available space and sizes its layout to it
(ADR-0016's fixed viewport stays fixed to the *visible* area):

- The viewport meta uses `viewport-fit=cover`, so the layout may reach
  the screen edges and `env(safe-area-inset-*)` report real insets.
- A tiny head script tracks the **visual viewport** (`height` and
  `offsetTop`, updating on its resize/scroll events and on window
  resize) and publishes them as CSS custom properties `--avail-h` and
  `--avail-top`. Browsers without `visualViewport` fall back to
  `window.innerHeight`; the CSS falls back to `100dvh` when the script
  has not run.
- The app root is sized to `--avail-h` (the area that is actually
  visible right now) and pushed below an overlapping top bar by
  `--avail-top`; the top bar and the keypad are additionally padded by
  `env(safe-area-inset-top)` / `env(safe-area-inset-bottom)` for
  notches and gesture bars. Menus and overlays size against the same
  property instead of the raw viewport.

Because the visual viewport already accounts for every kind of chrome,
expanded or collapsed address bars, Edge's bottom navigation, and the
full screen of an installed standalone PWA (the manifest already uses
`display: standalone`), the same code covers all of them, and the
layout updates live when the chrome appears or hides.

The reported height is clamped to the layout viewport, and the
measurement is refreshed on window resize, orientation change, and
`pageshow` (back/forward cache restores), so a browser whose chrome
state changed keeps the app fitted. The `.epher` height declaration
list is ordered fallback-first (`100vh`, then the variable): the last
declaration wins the cascade, and a trailing `100vh` would pin the app
to the full viewport and hide the keypad's bottom row under bottom
chrome on Edge and Firefox on Android.

## Amendment (2026-08-30): text-styled buttons carry an underline

Buttons that read as plain text - Clear graph, Copy SVG, Clear
history, the guide's Close, and the mobile Calculator/Graph pane tabs -
were indistinguishable from static labels until hovered. They now
carry an underline (with a 3px offset), so "you can act on this" is
carried by more than color (WCAG 1.4.1) and survives the hover-less
touch layouts this ADR governs. True form controls (checkboxes,
sliders, the keypad's keys) keep their existing affordances. See
ADR-0038 for the same-day changes these buttons sit beside.

## Amendment (2026-09-03): long results slide the result pane into view

The pane-switch tab and the pane's label read "Result" now (ADR-0056):
the pane renders graphs and long answers alike. The slide contract
grows one trigger to match: a submission whose answer is too long for
the answer panel, a pasted script's transcript, a table, a long
number, slides the result pane into view exactly as a drawn plot
always has, and drops the entry's focus for the same reason (the
keyboard must close so the answer can be read). Short single answers
change nothing: they stay in the answer panel on the calculator pane.

## Amendment (2026-09-04): the pinch belongs to the graph, on every engine

Two fingers on a plot zoom the app, never the page: the plots claim
the gesture for themselves (`touch-action: none`), the camera answers,
and the zoom slider follows the fingers (the 2D pane since ADR-0038;
the 3D scene's pinch drives the same slider state). One engine fact
needed recording: some touch stacks - iOS WebKit's gesture recognizer
among them - cancel the pointer stream the moment a second finger
lands, even under `touch-action: none`. The 3D scene therefore also
listens to touch events directly (ADR-0057): the same distance ratio
zooms the camera through them, the two streams mutually exclude, and
the slider's value is the single source of truth either way.

## Amendment (2026-09-04): one finger orbits, two fingers pinch - and the touch layout keeps its width range

The pinch amendment's implementation taught two corrections to the code,
and the graph-controls review left one contract half-kept:

- **A touchstart marks `touch_active` only when two fingers are down.**
  Marking every touchstart stood the pointer stream down for a single
  finger too - and the touch path implements only the pinch, so the
  swipe-orbit died on real touch hardware while desktop mice kept
  working (found on a phone; desktop-only tooling missed it). The touch
  streams' contract is now exact: one finger belongs to the pointer
  stream's orbit, two fingers to the touch stream's pinch, and
  `touch_active` clears as soon as fewer than two fingers remain, so the
  next single-finger gesture orbits again.
- **The touch layout's 3D width range is reinstated** (with
  ADR-0057's live-cell reading of the zoom): 0-0.2 step 0.01 with the
  0.1 default - one screen px at ADR-0055's 10x non-scaling factor -
  matching the per-kind clause above. ADR-0055's desktop revision
  (0-0.4 step 0.05, default 0.2) applies on the desktop layout, and the
  pure helpers `three_d_width_range(mobile)` /
  `three_d_default_width(mobile)` carry the split so native tests can
  pin it (the same take-the-layout-as-an-argument shape as
  `answer_fits_at`). Each layout clamps the remembered per-kind width
  into its own range on restore and on a layout flip.

## Amendment (2026-09-12): the mobile tuning strip wraps zoom under width, vertical under horizontal

The 3D and solar tuning strip carries four controls: line thickness,
horizontal rotation, vertical rotation, and zoom, in one flex-wrap row
(ADR-0041). On a phone the row wraps into two rows of two, and the DOM
order decided the pairing: thickness, horizontal, vertical, zoom
wrapped as thickness/horizontal over vertical/zoom - zoom landed under
the horizontal rotation and vertical rotation under the width slider,
pairing controls that have nothing to do with each other.

On mobile (the same 880px gate this ADR uses throughout) the strip's
DOM order becomes **thickness, horizontal, zoom, vertical**, so the
wrap reads as two deliberate rows: zoom under the width slider, and
vertical rotation under the horizontal rotation - each row now pairs
the controls a user adjusts together (the plot's look, then its
orientation). The sliders themselves, their handlers, resets, and
icons are untouched; only the order changes.

Desktop keeps the one-row h, v, z order byte-identical - with all four
controls visible at once the pairing question does not arise.

## Amendment (2026-12-29): the automatic slide takes a quarter of a second

The slide contract above moved the view with the pane-switch buttons'
own discrete jump. On a phone the jump read as a page swap: the
calculator vanished and the result pane was simply *there*, with nothing
to show that the two are neighbours on one strip the finger can swipe
between. The user may not realize the graph sits beside the calculator
rather than replacing it, and the slide back after a clear was just as
abrupt.

**When the app itself moves the view, the strip slides for a quarter of
a second; the buttons stay instant.** Every automatic slide takes the
same path, to a drawn plot, to a table or a long answer, back to the
calculator after a clear, and to the calculator for the `history`
command and a guide example load: an ease-in-out over 250 ms
(`AUTO_SLIDE_MS`), one pane visibly moving aside for its neighbour. The
pane-switch buttons keep the instant jump: a press there is the user's
own move, named and asked for, and an instant answer to it is the right
one. Desktop never scrolls, as before.

- **Why a quarter of a second.** Long enough to read as motion (at 60 Hz
  about fifteen frames; the ease-in-out spends its first and last frames
  under a pixel a frame and its middle third covering most of the
  distance), short enough that the result is not held back: the answer
  is already rendered under the slide.
- **Reduced motion keeps the jump (WCAG 2.3.3).** The slide is motion
  triggered by the user's submit and not essential, so under
  `prefers-reduced-motion: reduce` the automatic slide is the instant
  step it was. The question is asked at slide time through the same
  `match_media` the spin loop uses; the stylesheet's global guard cannot
  reach a script-driven scroll, so the browser regression asserts the
  jump under emulated reduced motion directly.
- **Snap lifts for the slide only.** The strip's `scroll-snap-type: x
  mandatory` would pull every intermediate position back to a pane edge,
  so the slide adds a `sliding` class (`.panes.sliding {
  scroll-snap-type: none }`) for its duration and removes it on its last
  frame, which lands exactly on the pane's snap point.
- **A touch settles the slide at once.** A finger landing on the strip
  mid-slide ends it on the pane under the finger: on the calculator's
  remaining width (a tap on the keypad while the view is leaving it) the
  strip settles back on the calculator, on the result pane's revealed
  width it completes at once. The gesture, a swipe or a tap, then
  proceeds from a still strip instead of racing the animation, and the
  superseded slide's frames never move the strip again (a generation
  counter in a thread-local ends them). The pane-switch buttons end a
  running slide the same way, and a new automatic slide supersedes the
  one running. Outside a slide the touch handler does nothing.
- **Pure pace, pinned off-wasm.** `auto_slide_offset(from, to,
  elapsed_ms)` is the eased offset and `pane_at(scroll_left, width, x)`
  reads the pane under a point; both are plain functions with native
  tests (the endpoints, offsets that only ever hold or advance, the
  quarter-time-under-a-tenth-of-the-distance ease-in, the mirrored
  reverse direction; the pane index by strip position).

This supersedes the "the same discrete instant jump the pane-switch
buttons use (reduced-motion by construction, WCAG 2.3.3)" clause of the
Analysis and the "The slide is the pane switch's own discrete jump"
sentence of the Decision. ADR-0030's blur-after-slide rule is unchanged:
the entry drops focus the moment the slide starts, so the keyboard
closes over the moving strip.

Consequences:

- `scripts/browser/mobile-slide.mjs` (the `a11y` job, the one browser
  suite that runs with motion allowed) pins the contract with a
  per-frame sampler on the strip: a drawn plot, a long number and a
  cleared pane each show intermediate positions and a `sliding` window
  of 200–600 ms; the strip rests exactly on the target with
  `scroll-snap-type` back to `x mandatory` and the pane-switch state
  following; the Calculator button produces no intermediate position; a
  touch on the calculator's width settles back and a touch on the result
  pane's width completes, and the strip then stays still; under
  emulated reduced motion there is no `sliding` window and no
  intermediate position. The sampler's cadence is whatever headless
  Chrome delivers (60 Hz down to about 10 Hz under load), so the checks
  rest on the class window and on at least one intermediate position,
  not on a frame count.
- The standing suites run with `--force-prefers-reduced-motion` and so
  still see the instant step (`mobile-autoslide` in `audit.mjs`, 40px
  tolerance after 900 ms, is unchanged).
- `docs/accessibility.md`'s 2.3.3 motion inventory gains the slide.
