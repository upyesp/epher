# ADR-0098: the mobile apps are platform-native: no WebView, no wrapper

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0001 (two frontends compile the core natively on
  phones, through one facade), ADR-0030 (seven frontends, not five),
  ADR-0083 (the hero photographs seven surfaces)

## Context

The installable PWA is the only epher on a phone today, and it falls
short in four ways the owner named as drivers for native apps:

- **Work does not survive.** The web app keeps history, bindings and
  preferences in localStorage, but functions, constants and scripts are
  session-only in the browser (`crates/web/src/lib.rs:5209` answers
  "the web app keeps work in this session only"). A phone reclaims
  background apps constantly, so a user's functions vanish on the bus.
- **There is no store presence.** The app cannot be found in the App
  Store or on Google Play, and iOS shows a generic home-screen icon
  because the manifest's only icon is SVG.
- **The soft keyboard contract is unproven there.** ADR-0035's mobile
  usability contract was validated in Chromium emulation; CI has no
  WebKit engine, and ADR-0035 records that the soft keyboard cannot be
  emulated.
- **Platform integration is missing.** File pickers, the share sheet
  and opening `.epher` files have no browser path on a phone.

Five architectures were weighed against those drivers:

1. **A live-URL wrapper** around `https://epher.org/pwa/`. Least code,
   but offline-broken, session-only by construction, the variant both
   stores' minimum-functionality policies reject, and it would strand
   a new page on an old shell.
2. **A bundled WebView wrapper** (the Capacitor shape) with a Web Store
   landed in wasm. Durable persistence would arrive, but file, share
   and export logic would be duplicated in JavaScript plugins, the
   thing ADR-0010 rejected for the desktop, and a third Bridge kind
   would join `None` and `Tauri`.
3. **Tauri 2 mobile**: the existing desktop shell retargeted with
   `tauri ios init` and `tauri android init`. The highest reuse of
   all (the same Yew wasm, the same `Bridge::Tauri` seam and twenty
   commands, the same `epher_store` files in the sandbox), with known
   compile blockers in `crates/tauri-app` (a `#[cfg(desktop)]` call,
   the CLI/REPL/TUI dispatch in the same crate, `$HOME/.epher` as the
   store root).
4. **Platform-native UIs**, SwiftUI and Jetpack Compose, with the core
   linked as a native library through one facade.
5. **One Rust cross-platform native toolkit** (Slint, Makepad or
   similar) for both phones: a third UI codebase on a less-trodden
   mobile path with uneven mobile screen reader support.

The owner's product choice settled the first axis: the phone apps adopt
platform conventions for their navigation and chrome rather than
reproduce the web layout, so the web UI is not the phone UI. That
removes options 1 to 3, which keep the web UI by construction, and
option 5, which would trade a proven platform accessibility stack for
a toolkit's. Option 4 keeps ADR-0001's promise that logic exists once:
the language, the store, the shell commands and the catalogs stay in
the core crates and reach the phones through a facade (ADR-0100).

ADR-0053's reuse ladder asks for a written reason when a need is met
with our own code at rung 3. The two UIs are such code. This ADR is
that reason: the owner wants platform-native apps, every alternative
that reuses the web UI was rejected on that product ground, and the
rungs below are still taken wherever they apply (the UI model crate
and UniFFI at ADR-0100, the store and guide crates reused as they
stand).

## Decision

**epher gains two platform-native frontends, the iOS app (SwiftUI) and
the Android app (Jetpack Compose), built in parallel.** Neither
contains a WebView. The core reaches them as a native library through
the facade of ADR-0100. The web app keeps its own mobile layout
unchanged.

- **v1 scope.** Everything the mobile PWA does at phone width today
  (the keypad with its banks and hints, 2D, 3D and solar graphs with
  pinch and orbit, history with the arrow walk, the result pane, the
  guide in all eight locales, the constants browser, the example
  scripts, themes, the language menu and suggestions), plus durable
  saving of functions, constants and scripts, native file open and
  save, PNG and SVG export, and the platform share sheet. No
  mobile-only features.
- **Out of v1, explicitly.** OS-level "open with epher" (file
  association), widgets, Siri and Shortcuts, Watch, cloud sync, a
  whole-Store import or export beyond script files, tablet layouts,
  landscape, crash reporting and analytics, F-Droid, a custom URL
  scheme, and any restyling of the PWA.
- **Phones only, portrait only in v1.** The iOS app is listed for
  iPhone only and is not installable on iPad; the Android app is left
  unrestricted and runs the phone layout on tablets. iOS 17 or later;
  Android 10 (API 29) or later.
- **Identity.** Bundle ID and application ID are `org.epher.app` on
  both platforms, with debug builds suffixed `.debug`. The prefix
  matches epher.org and the Flatpak identifier `org.epher.Desktop`.
  The desktop identifiers stay as they are: changing Tauri's
  `com.epher.desktop` would move its data directory on Windows and
  Linux, and the MSIX identity is locked by the Microsoft Store.
- **Product facts.** Both apps are free, with no in-app purchases, no
  analytics, no crash reporting and no ratings prompts, as on every
  other frontend. Both stores' data-safety forms declare "Data Not
  Collected", and `site/privacy.html` gains a sentence for the apps.
- **Channels.** The Apple App Store, Google Play, and a direct APK on
  each GitHub release. F-Droid stays parked under the project's
  standing rule that marketplaces stay parked until the owner asks.
  There is no background content refresh: everything ships in the app
  and updates only through the stores (the train changes are
  ADR-0105).
- **Android signing.** Play App Signing is enrolled with a key the
  project generates and keeps, and the GitHub Releases APK is signed
  with that same key, so a sideloaded install and a Play install are
  interchangeable and update across channels.
- **Version.** The apps arrive inside the current 0.9.x line; the
  release that first carries them needs no special number.
- **The PWA's own gaps are its own.** The web app's missing locale
  detection, its soft-keyboard attributes and the Web Store of
  ADR-0002 are ledger items for the web frontend, not prerequisites of
  the apps.

## Consequences

- The UI count goes from two (web, TUI) to four. Every fix lands in
  four places in one change, as ADR-0009 already demands, and every
  feature lands on every frontend that can host it within one release
  train, as ADR-0099 now demands.
- ADR-0001's layout is amended: the core compiles natively for two
  more targets, as it does for the CLI and TUI, and through one
  facade; the Yew frontend is no longer the only mobile UI.
- There are seven frontends. The count changes on the website, in the
  eight guide locales, the man page and `--help`, and the hero of
  ADR-0083 is re-shot with seven surfaces.
- The frozen digits bank of ADR-0016 and its owner-approval rule now
  span four frontends.
- The toolchain and accounts are prerequisites the owner installs and
  pays for: Xcode, the Android SDK and NDK, a JDK, `cargo-ndk`, the
  UniFFI binding generator and the two mobile Rust targets; the Apple
  Developer Program (about $99 a year, which ADR-0076 declined for
  macOS until something justified it); the Google Play Console ($25
  once, and a closed test with real testers before production access
  for a new personal account, to verify).
- The rejected alternatives are recorded above so the question is not
  re-litigated without a new driver. The one thing this architecture
  cannot buy is a UI fix between store reviews; if that ever becomes a
  requirement, it is a new decision.
- The main risk is two UIs in flight at once. The UI model crate
  (ADR-0100), the two-platform walking skeleton that precedes feature
  work, and ADR-0099's parity rule are the mitigations.
