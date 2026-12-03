# ADR-0101: native UI strings come from generated catalogs; feedback composed in Rust stays in Rust

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0008 (catalogs are still the single source, but the
  iOS and Android apps carry derived native catalogs instead of Fluent
  compiled into Rust)

## Context

ADR-0008 makes the Fluent catalogs (`.ftl`) the single source of UI
strings, compiled into every frontend artifact at build time, with a
thin locale-detection layer per frontend (`sys_locale` on native,
`navigator.languages` on web), a per-user `language` setting as the
override, and `SUPPORTED_LOCALES` as the code list. `epher_i18n` holds
fluent 0.17 and `fluent-langneg`, 8 locales (en, zh-CN, hi, es, fr,
ar, de, pt) embedded with `include_str!`, 383 message keys in
`en.ftl`, of which 130 are `key-hint-*`; `Localizer::resolve(preference,
detected)` negotiates, and the i18n parity test (ADR-0039) fails a
locale that drops a message.

Strings reach a user from three places today:

1. **Static chrome**: menus, labels and the 130 key-hint messages,
   read from the catalogs by the frontend that draws them.
2. **Feedback the Rust side composes**: `epher_shell::message(prepared:
   &Prepared, localizer: &Localizer) -> String`
   (`crates/shell/src/lib.rs:439`) formats `saved`, `saved-script`,
   `language-set`, `theme-set`, `reset-ok`, `history-cleared` and
   `nothing-to-save` as finished strings, which the web app displays
   as it receives them.
3. **Core evaluation errors**: English `thiserror` strings such as
   `unknown name: {0}`, which no frontend localises.

The iOS app (SwiftUI) and the Android app (Jetpack Compose) draw
their chrome through the platforms' own string systems, Xcode String
Catalogs (`.xcstrings`) and Android `strings.xml`, and resolve the
device's locales their own way. Fluent compiled into a Swift or Kotlin
binary would be a second string system on each phone, beside the one
the platform already runs.

ADR-0007 localises the UI and never the scripting language; its list
of what is localised includes errors.

## Decision

- **Class 1, static chrome, comes from generated catalogs.** The iOS
  and Android apps carry Xcode String Catalogs (`.xcstrings`) and
  Android `strings.xml` derived from the `.ftl` files at build time.
  The `.ftl` files stay the only place a string is written (ADR-0008);
  the native catalogs are output, never edited.
- **The generator's output is committed, drift-checked and
  parity-tested.** The generated `.xcstrings` and `strings.xml` live
  in the tree; CI regenerates them and fails on any diff, the way
  `scripts/check-version-lock` guards the version copies; and the i18n
  parity test (ADR-0039) is extended to the generated catalogs, so a
  locale that drops a message fails for the apps exactly as it fails
  for the Fluent catalogs.
- **Class 2 keeps coming from Rust.** The feedback
  `epher_shell::message` composes today keeps being composed there and
  crosses FFI as the finished string, through the `Localizer` the
  facade wraps (ADR-0100). The web and the TUI are untouched, and the
  apps show the same `saved` and `theme-set` messages the TUI shows.
- **Class 3 stays English in v1.** Core evaluation errors remain
  `thiserror` strings; the apps display them as they arrive, as every
  frontend does today.
- **Locale detection follows ADR-0008's thin layer, twice.** The
  platform passes its detected locale list into
  `Localizer::resolve(preference, detected)` over FFI for the
  Rust-composed class; the generated catalogs follow the platform's
  own locale resolution. `sys_locale` and `navigator.languages` keep
  their roles on the other frontends.
- **The in-app language override (ADR-0008) is honoured on both
  platforms.** When the `language` setting is set, it is the
  preference for both classes on that phone: the Rust `Localizer`
  resolves to it, and the app resolves its native catalogs to it as
  well. Layout direction follows the resolved locale, so Arabic lays
  out right-to-left in both classes.

### Alternatives considered

- **Compile Fluent into the apps and resolve every string over FFI.**
  One resolver for all three classes, at the price of an FFI call per
  label and a string system beside the platform's own; declined.
- **Hand-maintained native catalogs.** A second source beside the
  `.ftl` files, drifting with every edit; declined.
- **Localise core errors in this train.** A cross-frontend change
  (ADR-0099) that no frontend has taken on alone; recorded on the
  ledger instead.

## Consequences

- ADR-0008's single source stands; what changes is where its output
  lives. The web crate (the PWA and the desktop app), the CLI, the
  REPL and the TUI keep Fluent compiled into the artifact; the two
  apps carry the derived native catalogs, committed, drift-checked and
  parity-tested, and stay offline-complete with no fetch.
- A translator edits `.ftl` files only. A dropped key fails twice: the
  parity test on the Fluent catalogs and the extended parity test on
  the generated ones.
- ADR-0007's statement that errors are localised is not yet true for
  evaluation errors, in any frontend, and this ADR does not make it
  true. Localising them is a cross-frontend ledger item, not mobile
  work; the parity rule (ADR-0099) is what it answers to when it is
  taken up.
- The `Localizer` crosses FFI (ADR-0100) with `resolve` and the
  message formatting, so the apps need no Fluent runtime of their own.
- Two locale resolutions run on each phone and must agree: the
  override is applied to both, and a phone with no override follows
  the platform in both.

## Amendment (2026-12-03): the counts, and the key names the catalogs use

The Context above gives 383 message keys in `en.ftl`, of which 130
are `key-hint-*`. Both figures were wrong when the record was written.
`crates/i18n/locales/en.ftl` holds 428 keys, of which 251 are
`key-hint-*`, and all eight locales hold the same 428. The decision
is unaffected; the generator refuses to run on a mismatch anyway.

The record did not say what a native catalog calls a key, and that
turned out to need a rule rather than a guess. The first generator
kept each id's case, which Android rejects (a resource name must match
`[a-z0-9_]` and not start with a digit), and which Xcode would collide
on, because four pairs differ only by case: `key-hint-g` and
`key-hint-G`, `key-hint-m_p` and `key-hint-m_P`, `key-hint-l_P`, and
`key-hint-t_P`. The rule now, shared by both catalogs:

- replace `-` with `_`, then lowercase every letter;
- append `_upper_<lowercased letters>` when the id carried capitals,
  so `key-hint-G` becomes `key_hint_g_upper_g` and `key-hint-g` stays
  `key_hint_g`.

The suffix depends on the id alone, so adding a key never renames an
existing one. The generator still hard-errors if two ids fold to one
name. Both catalogs carry the same names, which is what lets a reader
move between them.
