# ADR-0099: every feature lands on every frontend that can host it, within one release

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0009 (the same-change rule covers features, not only
  fixes, and names the two mobile screen readers), ADR-0030 (the
  frontend count is seven, per ADR-0098)

## Context

ADR-0009's 2026-11-03 amendment made one rule for fixes: a defect found
on one platform is assumed on the others, fixes land on every platform
in the same change, and a platform that genuinely cannot share a fix
records the divergence. Features never had such a rule, and the two UIs
have drifted:

- The TUI has no trace (ADR-0014), no sliders (ADR-0014, ADR-0015: a
  terminal offers no continuous pointer control) and no legend
  (ADR-0015).
- The destructive-key guard is TUI-only (ADR-0094: "the REPL, the
  desktop app, and the PWA have no equivalent").
- Core evaluation errors are English `thiserror` strings in every
  frontend, although ADR-0007 says errors are localised.
- The web has no System theme; ADR-0017's three themes are chosen by
  hand.

With two UIs that drift was tolerable. ADR-0098 makes it four, and the
owner's drivers for the apps (a store listing that is the same epher,
v1 parity with the web) depend on the phones matching the web. Four
rules were weighed:

1. Keep the fixes-only rule and let features arrive whenever each
   frontend gets to them: the status quo, with drift compounding on
   four UIs.
2. Features in the same pull request on every frontend: zero drift,
   but every feature PR would touch four UIs and four harnesses, which
   is unreviewable and stalls the web.
3. Features in the same release train, one PR per frontend under a
   parent issue, with a ledger of what is pending and what a platform
   cannot host.
4. Rule 3, plus closing every existing gap before any new feature.

## Decision

**Strict parity.** Every feature lands on every frontend that can host
it within the same release train, meaning the same `VERSION`: not
necessarily the same pull request.

- **Per-frontend PRs under one parent.** A feature is one parent issue
  with a sub-issue per frontend (`docs/agents/issue-tracker.md`), each
  carrying the `parity` label and the target version as its milestone.
  The release train's `verify` job fails while a `parity` issue in that
  milestone is open.
- **Cannot-host is recorded, never silent.** What a platform genuinely
  cannot host is recorded in the change that introduces the feature,
  as ADR-0009 already words it for fixes. The first entries are the
  TUI's sliders and System theme (a terminal owns its palette), and
  the PWA's lack of OS-level file association.
- **Platform behaviour is not a feature.** Navigation chrome, keyboard
  avoidance, the back gesture, the share sheet, haptics, Dynamic Type
  and safe areas are the native spelling of contracts every frontend
  already honours (ADR-0035's keypad and pick rules, ADR-0056's result
  routing) and are exempt from the count.
- **The rule starts with the first mobile release.** Today's known
  gaps are ledgered now and either closed before that release or
  recorded as cannot-host: the TUI's trace and legend, the
  destructive-key guard on all four, localised core errors, the web's
  System theme, the "seven frontends" wording, and the privacy page's
  sentence for the apps.
- **Which frontends the rule spans.** The four UIs: the web app (the
  PWA and the desktop shell are one Yew crate), the TUI, the iOS app
  and the Android app. The CLI, the REPL and the language server
  receive language and shell features through the core and shell
  crates as they do today; a UI-only feature does not apply to them.
- **Accessibility follows the same clock.** XCUITest accessibility
  audits on iOS (iOS 17 or later) and the Android Accessibility Test
  Framework in instrumented tests run on every pull request, and
  real-device VoiceOver and TalkBack walkthroughs are recorded in
  `docs/accessibility.md` for every release train. ADR-0009's rule that
  the VoiceOver leg always runs now names both mobile screen readers.

## Consequences

- The web waits for the slower UI within a train. One PR per frontend
  keeps each review the size it is today; the parent issue is where
  the feature is judged done.
- ADR-0009's same-change rule is widened from fixes to features, and
  its screen reader leg spans VoiceOver on macOS and iOS and TalkBack
  on Android.
- The parity ledger starts with real work, not a formality: the items
  listed above are open today.
- The repository gains a `parity` label and a `verify` step that reads
  the milestone; `docs/agents/triage-labels.md` gains the label.
- Rule 4 was rejected because it would freeze the web behind the TUI's
  terminal limits; rule 2 because it trades drift for paralysis; rule
  1 because four UIs make its cost permanent.
