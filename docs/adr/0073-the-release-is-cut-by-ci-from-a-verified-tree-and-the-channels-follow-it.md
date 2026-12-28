# ADR-0073: the release is cut by CI from a verified tree, and the channels follow it

Date: 2026-10-10

Status: Accepted (amends ADR-0062's "a tag push is the last act of a
promotion"; extends ADR-0061's channel story with the process that
keeps every channel honest; amended 2026-11-10 by ADR-0082, which
retires the per-PR Apple-silicon gate and moves arm64 verification to
the release and staging builds).

## Context

The release trains of 2026-10-10 failed five times out of eight
attempts, and the full ledger (docs/research/
ci-reliability-and-build-time-plan.md) reduces to five mechanisms, not
to flaky infrastructure:

1. **Tags were cut from local state.** A `;`-chained command pushed
   v0.5.74 at the wrong commit (caught, cancelled), and v0.5.78 landed
   on a stale local branch head, spending the whole 25-minute desktop
   matrix building 0.5.77 code before the binary version checks failed.
2. **The train bump was a hand-maintained sweep.** The jetbrains
   fallback's `DEFAULT_VERSION` sat outside every bump list; the
   release-time version-lock guard failed v0.5.73, v0.5.74, and
   v0.5.75 correctly, but only after each tag was burned, and nobody
   noticed for two trains.
3. **Promotion squashes forced a merge conflict every train** (#121,
   #129, #131): main's squash lineage and staging's lineage both touch
   the version lines, so each promotion needed a conflict-resolution
   push that re-ran the whole check suite.
4. **Channel publishes raced the release.** The tag-triggered channel
   workflows fired whether or not a release would ever exist; the
   mirrors carry 0.5.73/0.5.74/0.5.75 tags whose releases never
   published.
5. **Discovery was human and late.** The verification gauntlet
   (release, assets, mirrors, rock, tap) ran in a person's head after
   each train, and the jetbrains gap surfaced two trains late only
   because someone read the logs.

## Decision

### The release is dispatch-only, and the tag is cut by CI at the end

`release.yml` no longer triggers on `v*` tag pushes. It is a
`workflow_dispatch` with a `version` input (and a `dry_run` flag that
builds and preflights while publishing nothing). The `train` job
verifies, on the dispatched ref (main in production):

- the `VERSION` file equals the requested version, and every copy of
  the train version (the check-version-lock manifest: the two crate
  manifests, the lock entries, the zed manifests, the vscode
  package.json, the jetbrains fallback, the sublime placeholder)
  agrees with it;
- a fresh `epher-lsp` build reports that version (a tree that cannot
  produce the right binary fails in minutes, not after the desktop
  matrix);
- the tag is free, or points at the pinned sha (which makes re-running
  a failed release a no-op for the tag).

Every later job builds from that pinned sha. The tag is cut only in
the release job, after the installers exist, and the GitHub release
attaches to it. Local `git tag` + push is no longer a release act at
all: a tag pushed by hand publishes nothing.

### The version has one source, and the lock is checked on the PR

`VERSION` is the single train source. `scripts/train <version>`
rewrites every copy from one manifest; `scripts/check-version-lock`
fails on any drift; `version-lock.yml` runs the check on every pull
request into staging or main, so the class of failure that burned
three trains now fails the PR that would have caused it. The
release-time guard stays as defense in depth.

### The channels follow the release

The four tag-triggered channel workflows (sublime, epher.nvim,
luarocks, vim.org) now begin by waiting for a published, non-draft
release for their tag; after ten minutes they fail rather than ship.
With the tag cut only after the installers exist and the wait guard on
top, a failed release produces zero channel writes by construction.

### Verification is a job, not a ritual

`scripts/verify-release`, run as the release run's final `verify` job:
the release is published, the stable asset names are all attached
(including the versioned eclipse update-site zip, attached again since
the dispatch flow broke its `github.ref_type` gate), the four channel
workflows concluded success for the tag, the live p2 update site at
epher.org serves the train version (it once rode along at 0.5.79 while
every job stayed green), and both mirror repositories carry the new
version's stamp. Red here means the train is not out, whatever the
earlier green jobs said.

### Promotions merge instead of squashing

Promotion pull requests (staging into main) merge with a merge commit
from now on; squash stays for feature PRs. Squashed promotions put the
same content on main under a different ancestry, which is what forced
the per-train version-line conflicts. With a shared ancestry,
conflicts surface at PR time, where they are fixable before any check
runs. Feature history stays squashed; promotion history is one merge
commit per train.

### Superseded check runs cancel themselves

`concurrency` groups with `cancel-in-progress` on the check workflows
(macos-silicon and preview already had them; flatpak-build joined), so
a superseded run stops burning minutes instead of finishing late as a
stale "latest completed" a merge attempt then trips over.

### Deliberately deferred: carry-forward assets

Skipping the rebuild of channels whose subtree did not change between
releases (reusing the previous release's artifacts under the new tag)
would take a typical single-channel train from ~37 minutes to roughly
10 to 15. It is deferred until it matters enough to build carefully:
it must carry honestly (release notes say which assets were carried)
and never carry a channel whose build failed.

## Consequences

- The human release step is: dispatch `release.yml` on main with the
  version, watch one run end green with the verify job's summary.
  Re-driving is re-running the same run or dispatching the same
  version; the tag check makes both safe.
- Tags are immutable in practice: the dispatcher refuses a tag that
  exists at any other sha, and versions are never re-pointed (the
  standing rule from the nvim listing work).
- The burn ledger stops growing at v0.5.78: a stale or wrong tree
  cannot be tagged, a wrong version cannot pass the train job, a failed
  release cannot reach the channels, and a missed channel cannot pass
  the verify job.
- The version bump is one audited command (`scripts/train`) plus one
  CI check; the eight copies cannot drift silently again.
- Promotion history changes shape (merge commits instead of squash),
  which is visible but contained: promotion commits were already
  one-logical-unit events.
- v0.5.73 through v0.5.78 stay burned exactly as they are; this ADR
  changes how the next train goes out, not how the old ones are
  remembered.

## Amendment 2026-10-10, same day: enabling changes

Merge-commit promotions needed two settings flipped on the repository
and its main branch: `allow_merge_commit` at the repository level (it
was disabled outright), and main's `required_linear_history` dropped
(it forbids merge commits whatever the repository allows). Everything
else in main's protection is untouched: the required Apple-silicon
check, enforce-admins, the force-push and deletion guards.

## Amendment 2026-10-11: flatpak builds from the cut tag

The dry-run validation caught an ordering regression: the flatpak
manifest pins the release's tag and commit, so the bundle cannot build
before the tag exists. The flatpak job is a channel publisher like the
marketplace jobs now: it runs after the release job, builds from the
cut tag, and attaches the bundle itself. The verify job waits for it.

## Amendment 2026-10-11: the channels are dispatch-driven

The 0.5.80 train's verify job caught the last structural gap: a tag
pushed by the release run's own GITHUB_TOKEN fires no workflow events,
so tag-triggered channel workflows never ran. The four channels are
workflow_dispatch with a version input now (their tag-push triggers
are gone); the release job dispatches them after publishing, and the
verify job finds their runs in the dispatch window.

## Amendment 2026-11-10: the promotion gate retires (ADR-0082)

The required Apple-silicon check on main ("build and test on Apple
silicon") is gone, and `macos-silicon.yml` no longer runs on pushes or
pull requests. The verified-tree contract moves downstream: the
release run now carries an arm64 silicon job pinned to the same sha as
the installer build, and the release job waits for it before cutting
the tag; the staging build runs the same floor beside its installer
build. Pull requests merge without arm64 evidence; the compensating
habit is the staging draft before every promotion, and the hard stop
is the release's silicon job. Nothing else in this ADR changes: the
tag is still cut by CI, versions are still locked, and the channels
still follow the release.

## Amendment (2026-12-21): the Zed extension is not a train copy

The train-version copy list in the Decision section and the PR-lock
paragraph above describe the state before the Zed extension's server
release became independent (ADR-0066 as amended 2026-12-21). The Zed
extension's version is no longer a train copy: `scripts/train` does
not rewrite its manifests, and `VERSION` does not need to equal
`clients/zed/extension.toml` or `clients/zed/Cargo.toml`. The
strict-semver and manifest-agreement check for the Zed extension
remains in `scripts/check-version-lock`: both manifests must carry
strict `x.y.z` semver and agree with each other. The registry rule
that the extension version never decrease is enforced by Zed registry
submission, not by this repository's CI. Every other train-owned copy
and the release-time guard are unchanged.

## Amendment (2026-12-28): every extension and plugin carries the train version

The version-lock paragraphs above treat the version as a property of
files this repository builds: `VERSION` is the source, and the copies
are the ones the manifest lists. They never said what a user should
see, and the gap showed in two ways. The 2026-12-21 amendment let the
Zed extension keep its own semver, so the train published 0.9.50 while
its registry entry said 0.9.43. And three build-time fallbacks sat
outside the lock, stale since the 0.5.x trains (the JetBrains
`pluginVersion` default at 0.5.40, the Visual Studio `EpherVersion`
default at 0.5.65, the VS Code lockfile at 0.5.44), so a local build
of a 0.9.50 tree produced plugins labelled 0.5.x. The gauntlet read no
marketplace at all, so a listing that lagged, or never updated, passed
every check.

**Every extension and plugin epher publishes carries the train
version**, whatever the store or channel: the VS Code extension on its
Marketplace and on Open VSX, the Visual Studio and JetBrains plugins on
their marketplaces, the Eclipse update site, the Neovim rock and
mirror, the Vim, Sublime and Emacs packages, the Zed extension, and the
Obsidian plugin. The number a user sees names the train, on every
surface.

- **The lock covers every copy in the tree**, including the fallbacks
  CI overrides on every publish. `scripts/train` rewrites the Zed
  extension's two manifests, its registry entry and its own lockfile,
  the JetBrains and Visual Studio build defaults, the package.json in
  the JetBrains bundle, the VSIX manifest placeholder, and both root
  entries of the VS Code lockfile; `scripts/check-version-lock` fails
  the PR on any drift. A local build shows the number the store shows.
- **The Zed extension is a train copy again.** The 2026-12-21 amendment
  above is superseded in its version half: `extension.toml` and
  `Cargo.toml` carry the train version, and every train publishes a
  new extension version, trains that never touch Zed included. The
  resolution half stands (ADR-0066): the extension still downloads the
  newest `epher-lsp` release at runtime. The cost is accepted with eyes
  open. The registry entry is a manual pull request to
  `zed-industries/extensions` for each train
  (`clients/zed/listing/SUBMISSION.md`), and while the first
  submission awaits approval, every train moves it. The registry's rule
  that a version never decrease holds by construction: trains move
  forward and tags are never re-pointed.
- **The Obsidian plugin is covered by its own train.** It lands on the
  train version with every epher release (an hourly workflow in its
  repository re-vendors the engine and moves the plugin onto that
  train) and may run ahead by at most two patch numbers between trains,
  as ADR-0100 already allows. That allowance is unchanged.
- **The gauntlet reads the listings.** `scripts/verify-release` asks
  Open VSX, the VS Code Marketplace, the Visual Studio Marketplace and
  the JetBrains Marketplace which version they serve, inside one
  ten-minute window (a listing takes a minute or two to show an
  update), and fails the train when one is not at the train version.
  The two Visual Studio marketplaces are queried by name and by
  target, so one cannot answer for the other. LuaRocks, vim.org and the
  Zed registry have no listing to read this way (the Zed entry has
  none until the registry approves it); their publish jobs'
  conclusions and the tree lock stand for them, and the gauntlet's
  summary names the manual Zed step. The Obsidian plugin is not read
  here: its train is hourly and waits on a pull request, so it would
  fail a verify that finished earlier.

Consequences:

- A support thread can cite one number and it names the train,
  whatever surface the user is on.
- `scripts/train` has more to rewrite and the lock fails louder. A
  missed copy fails the PR, not the train, which is what the lock was
  for.
- A train where a marketplace lags for more than ten minutes fails its
  verify job although everything published. The fix is to re-run the
  verify job, as for any other late mirror.
- Zed-only work no longer needs a version decision: the extension takes
  the next train's number with everything else.
