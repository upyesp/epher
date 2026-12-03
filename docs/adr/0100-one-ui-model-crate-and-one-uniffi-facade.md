# ADR-0100: one UI model crate and one UniFFI facade serve every frontend; theme tokens and the System theme live in the model

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0053 (rung 1 of the ladder gains the UI model crate;
  rung 2 gains UniFFI), ADR-0017 (a fourth theme, System; theme colours
  become data in the UI model)

## Context

epher grows from five frontends to seven: the iOS app (SwiftUI) and
the Android app (Jetpack Compose) join the CLI, the REPL, the TUI, the
desktop app and the web app (ADR-0098), and every feature lands on
every frontend that can host it within one release train (ADR-0099).
Two facts about the tree make that growth a structural problem rather
than two more apps.

- **The UI model exists twice, partly, inside two drawing crates.**
  `crates/web/src/lib.rs` (11,938 lines of Yew, compiled to wasm) and
  `crates/tui/src/lib.rs` (7,918 lines, ratatui 0.29 over crossterm)
  each hold part of it: the TUI its own `Theme`, `MenuAction`, `App`,
  `banks()` and `keypad_hint_key`, the web crate its counterparts.
  Keypad bank and hint data, menu structure,
  suggestion order and result composition (`answer_fits_at`,
  `three_d_width_range(mobile)`, `three_d_default_width(mobile)`)
  live in these two crates, each partly. A third and a fourth copy
  would follow the same path.
- **Core has no door a native app can call.** `epher_core` has no FFI
  of any kind (no wasm_bindgen exports, no uniffi, no cbindgen); its
  only wasm touchpoint is a `cfg(target_arch = "wasm32")` use of
  `js_sys::Date` in `astro.rs`. `Session`
  (`crates/core/src/lib.rs:9846`) holds `Env`, history, def/const
  sources, script scope and `DisplayPrefs`, and `Env` holds
  `Rc<HashMap, ...>`, `Rc<Cell<u64>>` and `Rc<Cell<u32>>`
  (`crates/core/src/lib.rs:219-230`), so `Session` is `!Send`. The
  command kernel, `epher_shell` (`classify`, `prepare`,
  `message(prepared: &Prepared, localizer: &Localizer) -> String` at
  `crates/shell/src/lib.rs:439`, `run_command<S: Storage>`,
  `history_step`), is consumed by cli, tui, web and lsp, all Rust
  crates in the same build as core.
- **Themes are token sets painted twice.** ADR-0017 defines Light,
  Dark and Night as CSS custom properties for the web and as explicit
  ratatui colours for the TUI, with the contrast ratios recorded
  separately in the CSS comments and in `docs/accessibility.md`.

ADR-0053's reuse ladder governs both needs: rung 1, another crate in
this workspace; rung 2, a public crate that beats or matches what we
would write; rung 3, our own code, with the reason written down.

## Decision

- **`epher-ui` (crates/ui) is the UI model.** It holds the
  UI-agnostic presentation logic every frontend composes: keypad
  layout, banks, keys, per-key hint keys and sizes; menu structure;
  suggestion order; result composition (which answers stay inline and
  which go to the result view, per-kind line-width defaults); graph
  view defaults; and the theme tokens. It must never hold anything
  that draws: no Yew, no ratatui, no CSS, no SwiftUI, no Compose, no
  platform type. It answers questions (which keys and hints make up
  this bank, whether this answer fits at this width, which colour the
  accent is in this theme) and each frontend paints the answer.
- **The migration is a strangler, not a big-bang.** The web and TUI
  crates move piece by piece: a piece of keypad, hint, menu,
  suggestion, result-composition, graph-default or theme data moves
  into `epher-ui` when it is touched, and from then on both crates
  read it from there. Each move is behaviour-preserving and lands with
  its own test. The first slices are the ones the walking skeleton
  needs on both phones; nothing is extracted ahead of the feature
  that needs it, and neither crate is rewritten.
- **`epher-mobile` (crates/mobile) is the one FFI facade.** It wraps
  `epher_core::Session`, `epher_shell`, `epher_store`, `epher_guide`
  and the `epher_i18n` `Localizer`, and nothing else: the apps compose
  the same crates the CLI and the TUI compose, behind generated Swift
  and Kotlin instead of a Rust call. The `Session` is confined to one
  thread. Because `Session` is `!Send`, the facade creates it on one
  thread and executes every call that touches it on that thread; no
  `Session`, `Env` or `Rc` inside them crosses a thread boundary, and
  nothing in the facade needs them to be `Send`. How calls reach that
  thread is left to the implementation; the confinement is the
  decision.
- **UniFFI is the rung-2 pick.** UniFFI, a public crate, generates
  the Swift and Kotlin bindings from the facade's Rust signatures. A
  hand-written C ABI is rung 3, our own code, and is the fallback only
  if UniFFI fails a concrete need; the failure is written down (an
  amendment here or a research note under `docs/research/`) before
  any of that ABI is, as ADR-0053 requires of rung 3.
  `epher-mobile` is a native-only crate: it compiles into the two apps
  and nothing else, and the web crate keeps calling `epher_core`
  directly.
- **The generated bindings are committed and drift-checked.** The
  Swift package under `apps/ios` and the Android project under
  `apps/android` build from bindings that live in the tree, not from
  a generation step inside the app build. CI regenerates them and
  fails on any diff, the way `scripts/check-version-lock` guards the
  version copies, so a change to the facade shows up as a reviewable
  diff in the pull request that made it.
- **Theme tokens are data.** The colours of each theme move into
  `epher-ui` as data, one palette, from which the web's CSS custom
  properties (ADR-0017), the TUI's ratatui colours and the two apps'
  native colours are derived. The contrast table in
  `docs/accessibility.md` is computed once from those tokens, not
  transcribed per frontend.
- **System is the fourth theme.** Light, Dark and Night (ADR-0017)
  stay as they are; System follows the OS appearance. Both apps carry
  all four. The web crate gains System in the same release train, as
  the parity policy (ADR-0099) requires. The TUI keeps its
  terminal-driven themes and is recorded as cannot-host.
- **A Store without the watcher is a named need.** `epher_store`'s
  `fs` feature couples `FsStore` to the `notify` watcher; the facade
  needs `FsStore` (the files, the schema, the atomic writes) without
  the watcher, because nothing else runs on a phone to subscribe
  (ADR-0102). How the feature is split is left to the implementation;
  the need is decided here.

### Alternatives considered

- **Extract the whole UI model before any mobile work.** Delays the
  walking skeleton and is the big-bang the strangler replaces;
  declined.
- **A hand-written C ABI first.** Rung 3 ahead of rung 2; declined
  until UniFFI fails a concrete need.
- **Let each app keep its own keypad, menu and theme data.** The state
  that produced two partial copies today; declined.
- **System as an app-only theme.** Breaks parity (ADR-0099); the TUI
  is the one frontend recorded as cannot-host.

## Consequences

- Seven frontends compose one UI model. A keypad, hint, menu,
  suggestion or result-composition change lands in `epher-ui` once,
  and every frontend that renders it must render it in the same train;
  what a platform cannot host is recorded (ADR-0099). The web and TUI
  crates shrink as pieces move; neither is rewritten.
- One palette and one contrast table serve CSS, ratatui and the
  native colour sets. A colour change is one edit, and
  `docs/accessibility.md` recomputes from it instead of being
  re-transcribed.
- `Session`'s `!Send` is contained in the facade. If core ever makes
  `Session` `Send`, that is a core change with its own record; the
  one-thread rule stays correct either way.
- Two generated binding sets live in the tree. Building the apps needs
  no Rust toolchain; changing the facade does, and CI catches a
  binding that was not regenerated.
- The `fs` feature split in `epher_store` is prerequisite work for the
  facade, and the desktop (ADR-0010) keeps its watcher through the
  same crate.
- ADR-0053's rung 1 gains `epher-ui` and `epher-mobile` among the
  crates frontends compose, and rung 2 records UniFFI as its pick for
  the facade.

## Amendment (2026-12-03): how the facade settles `!Send`, and three functions that left `epher_core`

The Decision above allowed either an actor thread or UniFFI
unsendable objects. Only the first exists: UniFFI 0.33's proc-macro
asserts `Send + Sync` on every exported object and offers no
unsendable option, so `epher-mobile` owns the `Session` on a thread
of its own and takes requests as boxed closures, which makes
capturing a `Session`, `Env` or `Rc` a compile error rather than a
runtime hazard. The same constraint caught `epher_i18n::Localizer`,
which memoises in a `RefCell`: the facade carries only the locale
choice and rebuilds the bundle where a message is composed.

Moving result composition into `epher-ui` removed
`three_d_width_range`, `three_d_default_width` and
`THREE_D_DEFAULT_WIDTH{,_MOBILE}` from `epher_core`'s public surface,
a source break for any consumer outside this workspace. Nothing in
the workspace used them directly after the move, and `epher_core`
cannot re-export them without depending on the crate that sits above
it. The width defaults now live in `epher_ui::composition`.

## Amendment (2026-12-03): what has moved into the model, and what has not

The Decision above lists six things the crate holds. The Migration
section makes that a strangler, and this records where the sweep has
reached, so a reader does not mistake the list for a report.

Moved: the keypad banks, keys and hint ids; result composition (the
inline rule, the separator, the 3D width defaults); the theme tokens
for light, dark, night and System, with `contrast_ratio`.

Not moved, and still owned by the frontends: the menu structure, the
suggestion order, and the graph view defaults. The TUI still holds
`MenuAction`. ADR-0103 and ADR-0104 read "from the UI model" as the
target the apps are built against, not as today's state; each move
arrives with the ticket that needs it.

Two smaller gaps. The web's CSS custom properties stay hand-written in
`crates/web/index.html` and are locked to the tokens by
`crates/web/tests/theme.rs` rather than derived from them, so a token
change still needs the stylesheet edited, with the test as the guard.
And the System theme is selectable nowhere yet: the tokens and
`Theme::resolved` exist, but `epher_shell` rejects `system` as a theme
name, so the shell, the web app and both apps gain it together under
the parity item (#317) before the first mobile release, as ADR-0099
requires.
