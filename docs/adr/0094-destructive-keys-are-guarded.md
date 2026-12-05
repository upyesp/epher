# ADR-0094: destructive keys are guarded

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-11-25

## Context

A keyboard audit of the 0.9.24 TUI found two destructive gestures that
fire instantly:

1. `q` quits the TUI whenever the entry is empty; the footer hint
   names it (`q quit`). `q` is an ordinary letter. A user who focuses
   the history list and then decides to type, or who clears the entry
   to start over, quits the whole screen with no confirmation and no
   transition. Ctrl+C stays the terminal's own emergency exit and the
   File menu keeps its Quit item (ADR-0023), but a bare letter that
   tears down the app is below the bar every other surface sets:
   the REPL, the desktop app, and the PWA have no equivalent.
2. Ctrl+L and the trash glyph in the history heading (ADR-0041) erase
   the entire history, whole sessions of work included, with no
   confirmation and no undo. The history lives in the shared store
   (ADR-0010), so the clear also propagates to every open frontend
   the moment it lands.

No other part of epher destroys work on a single unmodified keypress.

## Decision

**Destructive keys confirm themselves in the status line, not in
dialogs.**

- `q` on an empty entry shows `Press q again to quit` in the status
  tier (ADR-0079 amendment); a second `q` quits. Any other key, a
  submission, or Esc cancels the pending quit. Ctrl+C and File → Quit
  stay immediate.
- The first Ctrl+L, or a trash click, clears the history and the
  status line offers `History cleared · Ctrl+L restores`; the cleared
  entries are kept in memory and a second Ctrl+L restores them. The
  clear still propagates to the shared store immediately, so the store
  stays truthful, and the restore propagates the same way. The offer
  stands until the next evaluation replaces the status line.

## Alternatives considered

- A confirmation dialog or yes/no prompt for both actions (rejected:
  modal cost for everyday gestures; the status line is already the
  app's channel for "the app speaking", and ADR-0033's no-layout-budget
  rule favors reusing it).
- Rebinding quit to Ctrl+Q only (rejected: `q` in place with a
  confirmation keeps the discoverable, documented spelling and costs
  one extra press exactly when it matters).
- An undo stack for the history (rejected: one restore slot covers the
  real accident, "I cleared everything", without generalizing into a
  command history the store does not model).

## Consequences

- Quitting by `q` is two presses; the hint line changes to match
  (`q quit` keeps its place, the status line does the explaining).
- Ctrl+L becomes reversible at zero modal cost: no dialogs, no focus
  changes, no new surfaces, localized through the existing catalogs.
- The trash click and Ctrl+L share the guard, so the icon and the
  chord cannot drift apart.

## Amendment (2026-12-04): the web app's destructive gestures join the guard (issue #316)

The context above said the desktop app and the PWA had no equivalent
of the TUI's destructive keys; the web app had grown its own by then:
the trash beside the history list, the typed `clear history`, and the
typed `reset`, all single-activation, and `reset` did not even reset:
the shell answered the success line while the session kept every
definition. The web app now runs the same two-step shape: the first
activation arms with a localised line in the result pane's live
region (`web-guard-clear`, `web-guard-reset`), the same action again
performs, and any other interaction cancels; a document-level capture
listener owns the cancel, so no handler has to remember to disarm.
Clear history keeps its one-slot restore, the activation right after
a confirmed clear brings the entries back (`web-history-cleared`
offers it, `web-history-restored` confirms it), and reset is now a
real session mutation on confirm. The REPL stays out (a typed command
is not a stray keypress) and the TUI's own guards are unchanged: the
shell's catalogue still names the actions, the guard lives per
frontend.

### Refinement (2026-12-05): what counts as the confirming interaction (issue #351)

The amendment as shipped could not do what it said. The armed slot was
render-local, so no arm survived to its confirmation and nothing on
the web ever performed: the trash looked dead on the PWA and the
desktop shell while the TUI kept deleting, which read as an
unexplained inconsistency between surfaces. And exempting only Enter
made the typed confirmation unreachable, because typing the confirming
command is keypresses and each one cancelled the arm before the Enter
could carry it. The web runs the amendment's contract with these
rules:

- The armed slot survives renders (the codebase's stable-slot
  pattern), so the arm waits for its confirmation.
- Keys in the entry are composition of the typed confirmation, not
  cancelling interactions; Escape anywhere is an explicit cancel.
- The submit decides: the armed gesture's own command performs, and
  any other submitted piece, evaluation or command, cancels.
- A guard line publishes the session itself, and the submit's
  epilogue stands down for it; the pre-loop snapshot must not
  resurrect what the guard removed.
- The trash stays two activations on the web while the TUI's trash
  clears on one. The guard lives per frontend and the surfaces say so
  in their own words: the TUI's status line offers the restore, the
  web's live region asks for the confirmation.

`scripts/browser/web-guard.mjs` pins the whole contract in a real
browser, the way the unit tests on `guard_outcome` alone could not
see the wiring.
