# ADR-0103: mobile navigation is a four-tab bar, results activate the Result tab, and the keypad hides behind the keyboard

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0016 (the frozen digits bank now spans four frontends;
  keypad data comes from the UI model), ADR-0035 (its mobile contract
  stays for the PWA; the native apps carry the same guarantees through
  native idioms), ADR-0056 (the result pane becomes the Result view),
  ADR-0060 (the grab-bar dock has no native counterpart; the keypad
  yields to the soft keyboard)

## Context

The iOS app (SwiftUI) and the Android app (Jetpack Compose) are the
sixth and seventh frontends (ADR-0098), and they contain no WebView.
None of the web app's DOM is available to them, and the web's phone
layout is made of DOM (ADR-0016, ADR-0029, ADR-0030, ADR-0035): under
880px the calculator and result panes form a horizontal scroll-snap
strip (`mobile_layout()` is width-based,
crates/web/src/lib.rs:1011-1017), a hamburger menu holds the menu bar,
the entry blurs after keypad presses and after the auto-slide to the
result pane, and the keypad docks behind a grab bar (ADR-0060). ADR-0035
also records that the soft keyboard cannot be emulated by the browser
harness; CI runs Chrome for Testing only.

What the apps must keep is the contract those mechanisms serve, not
the mechanisms. ADR-0035 makes the onscreen keypad the primary input
on a phone, shows a result without a gesture, and never lets a pick
summon the keyboard. ADR-0056 keeps a short single answer (about 24
characters on a phone) in the answer panel under the entry and sends a
long answer, table or transcript to the result pane, a live region.
ADR-0097 has a history entry record what was typed and what came back,
which is what a history row shows and what a pick loads.

The UI model crate, `epher-ui` (crates/ui), owns the keypad layout,
banks, keys, hint keys, menu structure, suggestion order, result
composition, graph view defaults and theme tokens. The apps render what
it supplies and keep no layout of their own.

v1 is phones only, portrait only.

## Decision

**Navigation is a bottom tab bar with four tabs: Calculator, Result,
History and Guide.** Settings, Constants, Example scripts and Scripts
(save/load) sit on the Calculator's toolbar menu (the ellipsis menu on
iOS, the overflow menu on Android); they are menu items, not tabs.

**Calculator is the root.** It holds the entry, the inline short
answer (ADR-0056's short-answer rule) and the keypad with its banks.
The app opens on it.

**Result is the result pane as a view.** It holds the latest long
answer or plot. A drawn plot or a long result activates the Result tab
by itself (ADR-0035's auto-slide), and the switch is announced to
screen readers as a view change.

**History is its own tab.** The Calculator carries no inline history
list. Tapping a row loads that entry's expression (what was typed,
ADR-0097) into the entry and switches to the Calculator tab with the
keyboard closed (ADR-0035's pick rule).

**System back closes the topmost screen or sheet, then returns from
Result to Calculator, then exits.**

**The keypad hides when the soft keyboard shows.** It returns when the
keyboard closes. The grab-bar dock (ADR-0060) has no native
counterpart: there is no handle and no docked state.

**The keypad is the UI model's data rendered with native buttons:**
the same banks, keys, order and per-key hints as the web. The digits
bank stays frozen under ADR-0016's owner-approval rule, which now
spans four frontends. A key press gives a light haptic that follows
the system keyboard's own haptic setting. The destructive-key guard
(ADR-0094, TUI-only today) comes to all four frontends under the
parity ledger (ADR-0099).

**The three ADR-0035 guarantees, spelled natively:**

- *The keypad is the primary input.* A native keypad button never
  opens the soft keyboard; only a tap in the entry does. The web
  reaches the same end by blurring the entry after every keypad press;
  in the apps nothing has to be undone.
- *A result is seen without a gesture.* The Result tab activates by
  itself on a plot or a long answer; a short answer stays under the
  entry.
- *A pick never summons the keyboard.* A history row, an example and
  a handoff link (ADR-0105) all load an expression and leave the
  keyboard closed.

### Alternatives considered

- *A segmented control or top tabs.* Four destinations, one a plot and
  one a long list, do not fit a segmented control at phone width, and
  top tabs take the height above the entry away from the entry and the
  keypad, the two things the Calculator exists to show. Both platforms
  put top-level navigation at the bottom, where a thumb reaches it.
- *Reproducing the pane strip.* A horizontal paged strip could be
  rebuilt natively, but the strip is the web's answer to having no
  navigation at all: Result and History sit off-screen until the user
  swipes, and the auto-slide exists only because the result is not
  visible. Tabs keep both destinations on screen and turn the
  auto-slide into a tab switch the screen reader can announce.
- *The hamburger menu.* The PWA folds its menu bar into a hamburger
  because the bar does not fit a phone. Both platforms have a standard
  place for secondary actions on a toolbar, with their own accessible
  roles, and Settings, Constants, Example scripts and Scripts are
  actions, not destinations.

## Consequences

- There are two epher layouts on a phone: the PWA's pane strip and the
  apps' tab bar. Both honour the same three guarantees. The parity
  ledger (ADR-0099) records features, not layout, so the two layouts
  are not a parity gap.
- Ledger items opened or widened here: the destructive-key guard is
  TUI-only today and is owed to the other three frontends; the frozen
  digits bank rule now governs four frontends, so a change to it needs
  the owner's approval on each.
- The keypad's hiding is tied to the keyboard and stores nothing; it
  is not a setting and not a session state to restore.
- Portrait only in v1. Landscape is out of scope until a later ADR.
- The web app keeps its layout unchanged: ADR-0035's strip and
  ADR-0060's grab bar stay as written for the PWA and the desktop app.
