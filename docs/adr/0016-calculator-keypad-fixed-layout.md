# ADR-0016: Calculator-style fixed layout with keypad input

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-08

## Context

The PWA/desktop UI was a single scrolling column (input, result, graph,
history), and the TUI a read-eval-print screen. Users asked for the app to
feel like a scientific calculator: clickable buttons exposing every function
the epher language supports, alongside the existing typed input, so every
task has two ways in (buttons for discovery, typing for speed).

Space is the problem: a scientific calculator's key surface is large (~50
functions + digits + operators), and the graph must stay on screen without
scrolling.

## Decision

**One fixed viewport, no page scrolling.** The app fills the viewport
(`100dvh`, `overflow: hidden` on `body`). The calculator column is, top to
bottom:

1. **Input** (fixed height), the existing textarea. First, so the user's
   entry point leads; the outcome follows (amended 2026-08-22: user
   feedback, the original answer-first order hid the input below the
   result panel).
2. **Answer panel** (fixed height, `aria-live`), the result of the last
   evaluation, always visible.
3. **History** (flex-1, `overflow-y: auto`, `tabindex="0"`), fixed size
   because its neighbors are fixed; scrolls internally.
4. **Keypad** (fixed height, ~5 rows), tabbed buttons.

**The graph area is a fixed pane.** Desktop (≥880px, the site's breakpoint):
the graph pane sits to the right of the calculator column, both fixed at
viewport height. Mobile: the two panes sit side by side in a horizontal
scroll-snap container, swipe left for the graph, right for the calculator,
plus two accessible pane-switch buttons (visible on touch layouts). The
panes are always 100% of the viewport width, so swiping is a full-pane flip.

**All graphs scale to fit the pane.** The 2D and 3D SVGs already carry
viewBoxes; the pane gives each an `xMidYMid meet` fit (`width: 100%;
height: 100%`), so every plot letterboxes inside its fixed box instead of
growing it. Pointer tracing compensates for the letterbox: the fitted
content box is computed from the viewBox ratio before mapping to data
coordinates. 3D orbit is delta-based and needs no change.

**Keypad design.** Buttons insert text at the textarea cursor, the
evaluator, separators, and error reporting stay exactly as they are for
typed input; `=` submits the form, `C` clears the entry, `⌫` backspaces.
Five tabs, five columns:

- **123**: digits, `+ − × ÷ ^`, parens, `, ; .`, `ans`, `C`, `⌫`, `=`
- **trig**: sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh
  deg rad atan2
- **ƒ**: ln log log2 logb exp sqrt cbrt root hypot abs floor ceil round
  trunc sign min max
- **nΣ**: gcd lcm mod fact ncr npr sum product mean median variance stdev
  frac dec big
- **π∇**: pi e tau phi x t ans graph graph3d table clear history

Functions insert `name(` with the cursor after the paren; constants and
variables insert their name; commands insert their keyword followed by a
space. Button labels are the language tokens themselves (the scripting
language is never localized, ADR-0007). After a press, focus returns to the
input so typing continues; buttons stay keyboard-reachable.

The tabs are a real APG tablist (`role="tab"`/`tabpanel`,
`aria-selected`); the keypad group is labelled. Every button is ≥44px
(WCAG 2.5.8); function rows sit 4–5 per row at ≥44px.

**TUI.** The terminal can't be clicked, but it gets the same two-way
surface: Tab toggles keypad focus, arrow keys move the highlight, Enter
appends the token to the input, Esc (or Tab again) returns to typing. The
keypad panel renders when focused (the graph panel shrinks by its height);
when closed the layout is unchanged. Keys are the same set, condensed to
4×5; graph commands insert their keyword.

**Window sizing.** The Tauri window grows to 1024×720 (min 900×640) so the
side-by-side graph is the default on desktop.

## Amendment notes

Recorded after the fact, per the ADR process (numbers immutable, earlier
records annotated, never rewritten):

- **The keypad evolved.** The bank list above is the original five
  (123, trig, ƒ, nΣ, π∇); ADR-0022 added `bin`/`oct`/`hex` keys and
  ADR-0024 moved them, with `frac`/`dec`/`big`/`!`, into a dedicated
  `0x` bank. The TUI keypad grew the same banks (ADR-0019, ADR-0024)
  and became an always-visible panel (ADR-0033).
- **The focus rule is desktop-only.** "After a press, focus returns to
  the input" still holds on desktop; on mobile the press must never
  summon the device keyboard, ADR-0035 (the mobile PWA usability
  contract) carries the touch rule.

## Consequences

- The app no longer scrolls vertically on any surface; content that can
  grow (history, graph chrome) scrolls inside fixed regions, which are
  keyboard-focusable (WCAG 2.1.1).
- The web app keeps its existing dark palette and contrast numbers
  (ADR-0016 changes layout, not tokens).
- Nothing changes for the CLI or the REPL; the scripting language is
  untouched; the keypad is a second spelling of the same input.
- The TUI gains ~40 lines of keypad state/rendering; its input remains a
  plain string (insertion appends at the end, where the terminal cursor
  already lives).

## Amendment (2026-08-30): the newline key, and the command keys go

Two rounds of use reshaped the banks (ADR-0038 amendment):

- **The digits tab's `ans` key moves out.** `ans` already lives on the
  π∇ tab; its slot becomes a **newline key (⏎)** that inserts a real
  newline into the entry - the touch spelling of Shift+Enter, so
  multi-line scripts compose without a hardware keyboard. The TUI's
  condensed digits bank mirrors this; its entry grows with the script
  (the ADR-0035 amendment) and submit splits on the newlines.
- **The π∇ tab's `clear` and `history` keys are removed.** They were
  implemented this round (they had been dead since ADR-0016), then the
  review round retired the keys: the same gestures already exist as
  Clear graph and the history list's focus. The two words remain
  language commands (the TUI submit path and `epher-cli -` still honor
  them); they are just not on the keypad.

## Amendment (2026-08-31): a percent key completes the digits grid (ADR-0042)

The digits tab gains a `%` key between `.` and the newline key, and the
TUI's digits bank takes the same seat, making that bank a true 5x5
instead of a ragged last row. The key inserts the language's `%` token -
the transparent /100 suffix - and inherits the auto-ans rule: on an
empty entry it inserts `ans%`. No other key moves.

## Amendment (2026-08-31): the digits grid was already full; freeze (ADR-0042)

The same-day ADR-0042 amendment above was wrong that the digits bank
had room: the web tab's = key spans two grid cells, so 24 keys fill
all 25 cells of the five-row grid, and the TUI's five rows already fit
the 80x24 frame exactly. Adding % as a 25th key scrolled the 123 tab.
The % key moves to the number tab; this ADR's layout is restored
byte-for-byte.

Policy, by direction of the project owner: the digits tab/bank is
frozen across all frontends. Any future change to it requires the
project owner's explicit approval before work begins.

## Amendment (2026-09-02): the banks cover the whole language (ADR-0055)

The web keypad grows from seven to ten banks, and the `123` tab stays
untouched. `nΣ` gains the seeded-random keys (`randint`, `random`,
`randseed`, `randn`); `ƒ` gains complex parts and calculus (`re`,
`im`, `arg`, `conj`, `derivative`, `integral`); a new **`data`** bank
carries the data-type keys (`[` `]` `{` `}` `"`) with the matrix and
value functions (`det`, `inv`, `transpose`, `rref`, `dim`, `str`,
`len`); a new **`dist`** bank carries the regression family, `anova`,
`ttestpaired`, and the distribution family; a new **`$`** bank carries
finance. Every bank except astronomy fits the fixed five-row grid, and
every new key has a hint in all eight locales.

## Amendment (2026-09-06): the TUI keypad matches the web, the file prompt edits like text, and the key-help hint tells the truth

Users read the TUI as a port of the desktop GUI and the PWA, and its
keypad being "a condensed grid" read as a missing feature rather than a
design choice, five of the web's ten banks simply were not there. The
condensed exemption is withdrawn: **the TUI now carries the same banks
in the same order as the web**, `123`, `trig`, `fn`, `num`, `data`,
`dist`, `fin`, `0x`, `var`, `astro`, with the complex-numbers and
calculus keys on `fn`, the seeded-random keys on `num`, and the full
astronomy bank (accessors, equinox/solstice functions, the JD readers
`date`/`time`/`iso`, the physics constants, and the unit-suffix keys,
which insert with a leading space; their labels carry a `·` so the
suffix form is distinguishable from the constant). The
`kp_bank_labels` mouse map grew to match. The `123` bank stays frozen
as before.

Two smaller corrections rode along with the same report:

- The file prompt (ADR-0017) pre-fills `epher-script.epher`, but its
  buffer had no caret: Backspace deleted from the end, and typed
  characters always appended, so the prefill could not be edited in
  place. The prompt now has a caret, Left/Right (and Home/End) move
  it, Backspace deletes before it, Delete removes under it, typed
  characters insert at it, and a click in the input row places it. The
  terminal cursor renders the caret position.
- The key-help overlay (ADR-0039) always showed "Arrows scroll · q or
  Esc closes", even for banks short enough not to scroll, which made
  the arrows half a lie. The scroll half now appears only when the
  list actually overflows.

## Amendment (2026-10-23): the TUI keypad scrolls its tall banks like the web

The 2026-09-06 amendment gave the TUI the web's ten banks in order, but
the panel kept its fixed eight rows (bank tab plus five key rows), and a
plain paragraph renders only what fits: seven of the astronomy bank's
twelve rows; thirty-four keys, the physics constants and unit suffixes
among them; drew nowhere. The bank was present and its keys answered
to arrow travel (blind: the highlight moved into rows the screen never
showed), so the TUI read as missing keypads on Windows, macOS, and
Linux. The GUI's grid scrolls inside its fixed
five-row window (ADR-0039); the TUI now does the same, so every key is
visible and reachable:

- The wheel over the keypad scrolls the grid a row per notch, the web
  scrollbar's pace.
- Arrow travel scrolls the highlight into view (the browser's
  scroll-into-view); the offset resets when the bank changes.
- A click maps its visible row through the draw-time scroll offset.
- A thumb rides the panel's right border, sized and placed like a real
  scrollbar, so the hidden rows are discoverable.

(Reported from use on Windows, macOS, and Linux: the TUI read as
missing keypads the GUI had.)

## Amendment (2026-12-03): the frozen digits bank spans four frontends

ADR-0098 adds the iOS and Android apps; their keypads carry the same
banks, keys and hints as the web, supplied as data by the UI model
(ADR-0100, ADR-0103), and the owner-approval rule for the digits bank
applies to all four.
