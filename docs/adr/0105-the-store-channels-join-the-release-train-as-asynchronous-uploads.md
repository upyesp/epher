# ADR-0105: the store channels join the release train as asynchronous uploads

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0073 (two channels do not follow the tag within
  minutes; verify checks submission, not review), ADR-0092 (store
  versions are never pruned)

## Context

The release train (ADR-0073) cuts a release in CI from a verified
tree and the channels follow it. `scripts/train <version>` rewrites
VERSION and every copy of it (nine locations), and
`scripts/check-version-lock` runs in version-lock.yml.
.github/workflows/release.yml starts from a `workflow_dispatch`
version input and runs its jobs in file order: train, build, silicon,
flatpak, release, linux-repos, the marketplace jobs, snap,
microsoft-store and verify, where verify waits on every channel except
microsoft-store. store-publish.yml uploads the MSIX with `MSSTORE_*`
secrets under `environment: stores`. macOS builds are ad-hoc
codesigned only; no Apple signing secret exists. ADR-0092 keeps the
latest release and the two before it, and ADR-0095 deletes a finished
train's completed Actions runs.

The iOS and Android apps (ADR-0098) add channels that do not fit that
shape. An App Store or Play submission is reviewed by the store after
the upload is accepted, on the store's clock, and the outcome arrives
outside any workflow run. Both stores need signing material the
project does not have: an Apple distribution certificate with its
profiles, and a Play signing key. The apps are identified as
`org.epher.app` (debug builds suffixed `.debug`), beside
`com.epher.desktop` (Tauri), `org.epher.Desktop` (Flatpak) and the
MSIX identity the Microsoft Store locks.

What exists to build on: the repository is public, so GitHub-hosted
macOS runners are free; the `stores` environment already holds the
Microsoft Store secrets; the site is served from GitHub Pages at
epher.org, with the PWA under /pwa/ (pages.yml, site-build.yml); and
clients/<name>/listing/ holds store-listing collateral for the editor
extensions.

## Decision

**Channels.** The apps ship through the Apple App Store, Google Play,
and a direct APK attached to each GitHub release. F-Droid stays parked
(the standing rule: marketplaces stay parked until the owner asks).
Everything ships in the app and updates only through the stores; there
is no background content refresh.

**Signing.**

- *Apple.* fastlane match manages the distribution certificate and
  the profiles, with an App Store Connect API key. The Apple ID
  password never enters CI.
- *Android.* Play App Signing is enrolled with a key the project
  generates and keeps, and the GitHub Releases APK is signed with the
  same key. A sideloaded install and a Play install are therefore
  interchangeable, and each updates across channels.
- *Secrets.* Every store secret lives in the existing `stores` GitHub
  environment, beside `MSSTORE_*`.

**The train covers both app manifests.** `scripts/train <version>`
also rewrites the iOS marketing version and the Android `versionName`,
from VERSION. The Android `versionCode` is derived from VERSION as
`major * 1,000,000 + minor * 1,000 + patch`, which is monotonic: 0.9.31
is 9031 and 1.0.0 is 1,000,000. `scripts/check-version-lock` covers
both app manifests, so both are locked to VERSION like the nine
existing locations. The apps ship inside the current 0.9.x line.

**Store jobs are asynchronous uploads.** They run after the tag, wait
only for the upload to be accepted, and never for review. verify
checks that each store accepted the submission, not that it passed
review. ADR-0092's three-release pruning does not apply to stores: a
store keeps every version it is given. A store rejection is re-driven
by resubmitting, never by re-tagging; the tag stands.

**CI jobs for the apps run on every PR.** The walking skeleton builds
and runs on an iOS simulator on a macOS runner and on an Android
emulator on an Ubuntu runner, and the accessibility audits run with
it: XCUITest accessibility audits (iOS 17+) and the Android
Accessibility Test Framework in instrumented tests. The first
milestone, before any feature work, is that skeleton (entry,
evaluate, result through UniFFI, the UI model and the sandbox Store)
running on both real phones and in CI.

**Handoff links.** Both apps handle `https://epher.org/pwa/...`, as a
universal link on iOS and as an App Link on Android. The site serves
the association files from its `.well-known` directory. There is no
custom URL scheme. With an app installed, ADR-0038's share links
(`?expr=`) and the examples page (ADR-0036) open in the app and stage
the expression with the keyboard closed.

**Repo layout.** `apps/ios` (an Xcode project plus a Swift package for
the generated bindings) and `apps/android` (a Gradle project) sit at
the repository root; crates stay in `crates/`; store-listing collateral
lives under `apps/<platform>/listing/`, following the
`clients/<name>/listing/` precedent.

**Human prerequisites, outside CI.** The Apple Developer Program
membership (about $99 a year; ADR-0076 declined it for macOS until the
fee was justified, and the iOS app justifies it); the Google Play
Console account ($25 once; a new personal account must complete a
closed test with real testers before production access, to verify);
and the toolchain installs: Xcode, the Android SDK and NDK, a JDK,
cargo-ndk, the UniFFI binding generator, and the two mobile Rust
targets.

## Consequences

- A train is complete when the uploads are accepted, not when the
  stores publish. Two channels no longer follow the tag within
  minutes, which amends ADR-0073's rule that the channels follow the
  release; the APK, a plain release asset, still does.
- Store versions are never pruned. GitHub releases keep ADR-0092's
  window of three; the App Store and Play keep every version.
- The `versionCode` formula gives `minor` and `patch` three digits of
  room each. A value past 999 in either would collide with the next
  place; that is a new ADR if it ever comes.
- The `stores` environment holds three stores' secrets: `MSSTORE_*`,
  the Apple material and the Play key.
- GitHub-hosted macOS runners are free on a public repository, so the
  iOS jobs cost no paid minutes; the simulator and emulator jobs add
  wall-clock time to every PR.
- The site gains the association files under `.well-known` and a
  sentence about the apps on site/privacy.html.
- ADR-0076 deferred macOS notarisation until the Apple fee was
  justified. The iOS membership now exists, so notarising the macOS
  build becomes possible. It is not decided here; it is a ledger item.
- The first mobile release waits on steps only the owner can take:
  the two accounts, the certificates and keys, and the toolchain
  installs. Until they exist the store jobs cannot run.
