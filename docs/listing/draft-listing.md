# Draft Obsidian listing for epher

Draft of 2026-12-09, prepared from
[obsidian-marketplace-listing-anatomy.md](../research/obsidian-marketplace-listing-anatomy.md)
(the measurement of the top-15 listings) and
[obsidian-plugin-feasibility.md](../research/obsidian-plugin-feasibility.md)
(publication path and rules). This document holds all three surfaces a listing
is fed from (the manifest, the directory-side fields, and the README), plus
the screenshot set, a compliance check against the official rules, and the
decisions taken on 2026-12-09. The text below is written for **upyesp/obsidian-epher** and
assumes the 0.9.34 release (Live Preview) ships before submission.

**Published 2026-12-10** at <https://community.obsidian.md/plugins/epher>, version
0.9.35 after the review fix described in §6. The in-app catalogue syncs daily,
so the entry appears in Obsidian's Community plugins browser within a day. What
the form turned out to be is recorded in §2 and §6; two of the 2026-12-09
choices could not be applied literally and were mapped to what exists.

Screenshots were captured from the real plugin (0.9.34 build) running in
Obsidian on macOS, at exactly 1200×800 as the directory spec requires. They
live in [`screenshots/`](./screenshots/) and are shown inline where the README
body references them.

## 1. Manifest

The listing renders `manifest.json` from the repo's default branch HEAD. Two
fields change against the current manifest; the rest are unchanged.

```json
{
  "id": "epher",
  "name": "epher",
  "version": "0.9.34",
  "minAppVersion": "1.4.0",
  "description": "Evaluate math inside your notes: values beside each statement, graphs under them, diagnostics on the line that caused them.",
  "author": "epher contributors",
  "authorUrl": "https://epher.org",
  "isDesktopOnly": false
}
```

**Proposed description** (123 of 250 characters allowed, replacing the current
93-character one):

> Evaluate math inside your notes: values beside each statement, graphs under
> them, diagnostics on the line that caused them.

Why this shape: 9 of the top 15 open with an action verb ("Track tasks…",
"Run AI agents…") and the median description is 80 characters. The chosen
variant keeps the action-verb opener, stays near the median, and the colon
list names the three visible outcomes: exactly what the screenshots then
show.

Alternative, two-sentence (131 characters), the Tasks/Copilot/Claudian
pattern:

> Evaluate math inside your notes. Values sit beside each statement, graphs
> under them, and diagnostics on the line that caused them.

## 2. Directory-side fields ("Edit listing")

These are web-form fields that never touch the repo. They can be sharpened
after launch (Dataview's listing diverges from its manifest, proving they are
editable later).

- **Short description** (one line under the plugin name):

  > Evaluate math and graphs inside your notes.

- **Long description** (paragraph above the README excerpt):

  > epher turns `epher` code fences into live math. Every statement's value
  > appears beside it, graphs draw under the line that made them, and mistakes
  > point at the line that caused them. Every fence in a note compiles into
  > one script, so a definition serves every later fence. The math engine is
  > WebAssembly inside the plugin: no network, no accounts, works offline
  > on desktop and mobile.

- **Payment type**: Free (no payments of any kind; `fundingUrl` stays absent,
  the documented-correct choice when a plugin takes no donations).
- **Categories**: `Math` primary, `Charts` second, as chosen on 2026-12-10.
  The taxonomy decided on 2026-12-09 ("Science & Math" + "Productivity") no
  longer exists: the live tree has groups (Appearance, Data, Developers,
  Formats, Knowledge, Media, Organization, Sharing, Workflow, Writing) over
  leaves such as Math, Science, Charts, Visualization and Code. Math covers
  the evaluation, Charts covers the graphs; both are editable later.
- **Icon**: the directory has no icon upload. It renders a glyph from
  Obsidian's built-in Lucide set, chosen in the Edit-listing form; epher's
  entry uses `sigma` (the epher mark is kept as a brand asset in the plugin
  repository, `docs/listing/icon/`, but it is not uploaded anywhere).
- **Screenshots**: the five desktop images below (1200×800 each). The mobile
  set (5× 900×1600) needs a device; capture before submission.

## 3. README

The body below is copied verbatim from the plugin repo's `README.md` as it
ships at PR #10 (the README swap, ticket #4); that copy is canonical, so edit
it there and mirror it here. Only the image paths differ: `screenshots/` here
is the same directory as `docs/listing/screenshots/` in the plugin repo.

The listing shows an excerpt of the repo's `README.md`, with relative images
rewritten to resolve against the repository. The developer content the README
used to hold (BRAT trial steps, engine pin, build commands, rendering
contract, layout) now lives in the plugin repo's `docs/developing.md`.

---

# epher for Obsidian

![A trip budget note in Reading view: an epher fence with a value beside every statement](screenshots/epher-reading.png)

Evaluate math inside your notes. Write an `epher` fence and it evaluates in
place: values beside their statements, graphs under theirs, diagnostics on the
line that caused them. Every fence in a note shares one script, so a
definition in one fence serves every later fence. The engine is WebAssembly
inlined in the plugin itself (no network, no process, no per-platform binary),
so it works offline on desktop and mobile.

## Values beside every statement

Each statement's value appears at the end of its line, with the fence's source
syntax-highlighted:

````text
```epher
const nights = 7
hotel = 132 * nights
food = 48 * nights
train = 210
hotel + food + train
```
````

A `const` names a constant; a bare assignment names a value; a statement that
is just an expression shows what it evaluates to.

## Graphs under their statements

A `graph` statement draws the curve under its own line, with its roots,
maxima and minima labeled on the plot:

![A graph statement and its plotted curve, points of interest labeled](screenshots/epher-graphs.png)

A second `graph` in the same fence adds its curve to the same picture, so
plots build up statement by statement.

## Diagnostics on the line that caused them

A mistake does not stop the note. Values before the failure stay on their
lines, and the diagnostic appears under the statement that failed:

![An epher fence keeping its values, with a division-by-zero diagnostic under the failing line](screenshots/epher-diagnostics.png)

## Live Preview

The same rendering inside the editor. Results appear while you write, and a
fence you are editing shows its source until you leave it:

![The same trip budget in Live Preview, results rendered inline in the editor](screenshots/epher-live-preview.png)

## One script per note

Every `epher` fence in a note compiles into a single script. Define a function
or a constant in one fence, use it in the next. Editing a note re-evaluates
its fences together, so changing a definition refreshes its siblings.

## Offline on desktop and mobile

The math engine is a WebAssembly build of [epher](https://epher.org) inlined
into the plugin. Evaluation happens inside Obsidian: there is no network call,
no helper process, and no binary to download per platform. Runs on desktop
and mobile, in light and dark themes:

![The graphs note in Obsidian's dark theme](screenshots/epher-dark-theme.png)

## Safe by construction

Two caps keep a runaway note from freezing Obsidian: a note may project at
most 200 statements and 128 KB across its `epher` fences, and over a cap
nothing evaluates: every fence shows its source plus a line naming the cap.
A crashing fence costs one line, not the plugin: the engine restarts fresh and
the rest of the vault keeps rendering.

## Settings

One switch, **Automatic evaluation**. Off shows every `epher` fence's source
only; on evaluates as you write.

## Install

Install **epher** from Obsidian's community plugins directory: open Settings →
Community plugins, choose Browse, and search for epher.

## License

[MIT](LICENSE), the same license as epher, the engine it embeds.

---

### Where the former README content went

The developer content that used to be the plugin README (BRAT trial steps,
engine pin table, `pnpm` commands, rendering contract, layout) moved to
`docs/developing.md` in the plugin repo, linked from a short contributing
note. The health score checks for a **contributing guide**: the plugin repo
now has a minimal `CONTRIBUTING.md` (created 2026-12-09: build from the
frozen lockfile, `pnpm check:vendor`, `pnpm typecheck`, `pnpm test`, PRs
against `main`); only 6 of the top 15 have one, so these health-score points
are already banked.

## 4. Screenshot inventory

All captured from the real plugin (0.9.34) in the gate vault, Obsidian on
macOS, 1200×800, ready for "Edit listing" upload and README use.

| file | scene | what it demonstrates |
| --- | --- | --- |
| `screenshots/epher-reading.png` | "Trip budget", Reading view, light | values beside statements, `const` + assignments, shared names across two fences |
| `screenshots/epher-graphs.png` | "Graphs", Reading view, light | `graph` statement, plotted curve, labeled root/maximum/minimum |
| `screenshots/epher-diagnostics.png` | "Diagnostics", Reading view, light | values survive a failure; `division by zero` diagnostic under its line |
| `screenshots/epher-live-preview.png` | "Live Preview", editor, light | rendered results inline in Live Preview, caret outside the edited fence |
| `screenshots/epher-dark-theme.png` | "Graphs", Reading view, dark | dark-theme rendering of fence and plot |

Optional: the five mobile screenshots (900×1600), captured from a phone or
tablet. The mobile pass is recorded (Android, Obsidian 1.15.1, 2026-12-10,
0.9.35); the capture has not been done, so the listing carries the desktop
set only.

## 5. Compliance check against the official rules

| rule (source in the anatomy note §4) | this draft |
| --- | --- |
| description ≤ 250 chars, ends with a period, action-statement style, no emoji | 123 chars, period, opens "Evaluate…" ✓ |
| name: Basic Latin, no "Obsidian"/"Plugin", not a core feature name | `epher` ✓ |
| id: lowercase-hyphen, no `obsidian`, cannot end in `plugin` | `epher` ✓ |
| `fundingUrl` only for financial support; remove if none | absent ✓ |
| README describes purpose and how to use; excerpt renders on listing | §3 body ✓ |
| LICENSE in repo root, license indicated | MIT, stated in README ✓ |
| disclosures for payment/accounts/network/telemetry | none apply: no network, no accounts, no telemetry ✓ |
| screenshots ≤ 5 desktop @ 1200×800 via Edit listing | 5 captured ✓ |
| sentence case; correct trademark capitalization | headings sentence case; "Obsidian", "Markdown", "WebAssembly" ✓ |
| release assets exactly `main.js`, `manifest.json`, `styles.css`; tag = version | already the release workflow's contract ✓ |
| repo name convention (13/15 contain "obsidian") | `upyesp/obsidian-epher` already follows ✓ |

## 6. Decisions taken (2026-12-09)

All eight open decisions from the first draft were answered:

1. **Manifest description**: the 123-character colon variant (§1); the
   two-sentence version is kept as the alternative.
2. **README scope** (verified-only): LaTeX input and 3D surfaces stay out of
   the copy until they render in the plugin's fences; revisit at each engine
   bump.
3. **Live Preview**: the section stays, gated on releasing 0.9.34 (PR #2)
   before submission.
4. **Mobile claims**: softened to "built for desktop and mobile" until the
   mobile checklist passed on a device, then raised to "works offline on
   desktop and mobile" (Android, Obsidian 1.15.1, 2026-12-10, 0.9.35). The
   manifest keeps `isDesktopOnly: false`.
5. **Icon**: the decision was to upload the epher mark. The form had no
   upload slot, so the mark became a brand asset only and the listing uses
   the Lucide `sigma` glyph.
6. **Categories**: the decided names no longer exist. Mapped to `Math`
   primary and `Charts` second, after checking the live tree.
7. **CONTRIBUTING.md**: created in the plugin repo on 2026-12-09.
8. **Author field** (unchanged): "epher contributors" with
   `https://epher.org` as authorUrl.

### Publication record

2026-12-10, one day after the draft:

- [x] Release 0.9.34 (upyesp/epher#367): PR #2 merged, release workflow run.
- [x] First submission (#9): published at
      <https://community.obsidian.md/plugins/epher>.
- [x] README swap (#4), icon assets (#5) and `CONTRIBUTING.md` on PR #10.
- [x] Train bot credential (#8) and `TRAIN_AUTO_RELEASE=true`, after #9 closed.
- [x] Review fix: the directory's scan failed 0.9.34 on an `innerHTML`
      assignment in `src/render.ts` (an Error; the rest were warnings). Fixed
      by parsing the highlighted markup and importing nodes, released as
      0.9.35, the second and last patch escape on engine 0.9.33.

Still open:

- [x] Mobile checklist on a device (#6): 0.9.35 on Android with Obsidian
      1.15.1, installed from the Community plugins browser, every section 14
      check green. The strong mobile claim is back.
- [ ] Optional: five mobile screenshots (900×1600).
- [ ] Review warnings kept as a follow-up: `createEl` instead of
      `document.createElement`, the settings-search API, the vendored Prism
      escapes, the CSS feature notes, and build attestations.

## Sources

- Measurement of the top-15 listings and the official rules:
  [obsidian-marketplace-listing-anatomy.md](../research/obsidian-marketplace-listing-anatomy.md)
- Publication path and listing layout:
  [obsidian-plugin-feasibility.md](../research/obsidian-plugin-feasibility.md)
- Screenshots captured 2026-12-09 from the 0.9.34 build in the gate vault via
  the running Obsidian's debug port; capture script kept outside the repos at
  `/tmp/epher-listing-shots/shots.mjs`.
