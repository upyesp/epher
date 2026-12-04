# ADR-0098: an error carries a stable message key and typed arguments beside its English Display

- **Status:** accepted (implemented the same day)
- **Deciders:** epher maintainers
- **Date:** 2026-12-04

## Context

ADR-0007 says the UI is localised and the scripting language never is.
The evaluation errors a frontend shows after a failed submission are UI
text by that reading, yet every surface renders the error's English
`Display` (`error: unknown name: tax`), in the TUI, the web app, and the
CLI alike. Issue #321 triaged the gap and chose typed keys over
translating prose.

The sixteen `EpherError` variants split by payload. Ten carry
structured data (`UnknownName(String)`, `ConstantNameTaken(String,
&'static str)`, ...), four carry free-form English prose (`Parse`,
`Type`, `Domain`, `Dimension`, raised at 234 sites), and two carry
nothing. The prose variants cannot translate until each of their
messages is keyed one by one; the structured variants can start now.
`epher_i18n` deliberately does not depend on `epher_core`, and core does
not depend on `epher_i18n`: the Localizer's `lookup_args(key, args)` is
the generic seam between them. The English `Display` text is load
bearing beyond the screen: the CLI, logs, piped output, and the history
seed all read it, and tests pin its exact spelling.

The tracer bullet (#328) proves the mechanism on one error, unknown
name, end to end: key in all eight catalogues, the TUI rendering
evaluation errors through the Localizer, and this record.

## Decision

**A localisable error exposes a stable message key and typed arguments
beside its English Display, and the frontend that owns a language
renders through that key.** Four parts:

- **The accessors.** `EpherError::message_key() -> Option<&'static str>`
  and `EpherError::message_args() -> Vec<(&'static str, String)>`
  (ADR-0098's typed keys, the #321 triage decision: each variant maps to
  a fixed key, never a lookup on its English prose). Display is
  untouched, byte for byte, and no caller outside core changes: the
  accessors are additive, and no payload shape moves. A variant without
  a key yet reports `None`; the prose carriers gain keys ticket by
  ticket (#331 the numeric Type cluster, #332 the rest of Type, #333
  Parse), and #334 retires the interim with a contract test.
- **The key naming convention.** A key is `err-` plus the variant name
  in kebab case (`UnknownName` -> `err-unknown-name`); argument names
  match the catalogue placeholders exactly (`{ $name }`). The keys are
  `&'static str` constants in core, so a catalogue edit can never
  silently detach from the code. The fluent entries live in a shared
  "Evaluation errors" section of all eight catalogues; the seven
  non-English entries are machine-translated drafts, each section
  carrying the marker `# Machine-translated drafts; a native pass is
  owed.` (the read-only-strings precedent from the withdrawn mobile
  branch, made uniform here). The catalogue test
  `error_keys_exist_in_every_locale` holds every locale to the same
  key set, so a missing translation fails a test instead of falling
  back silently.
- **The render seam.** `Session::set_error_renderer` installs the
  frontend-owned renderer: a closure receiving the error and returning
  the complete line the user reads, `error: ` prefix included. `None`
  (the default, and every non-interactive path) keeps the Display line,
  which is the English-fallback rule for logs, the CLI, and piping.
  Interactive frontends install the renderer wherever they resolve
  their Localizer (TUI: startup, the `language` command, the menu, the
  keypad, and store reloads), so a language switch relocalises error
  lines at once. A renderer that meets a keyless variant returns the
  Display line itself (the TUI helper `error_line` does), so partially
  keyed errors still read uniformly. The Localizer gained `Clone`
  (rebuild from the locale; the fluent bundles do not clone) so a
  renderer can own one.
- **History still records what came back.** An interactive session's
  history holds the localised line, exactly what the user saw (ADR-0097),
  with the `error: ` prefix intact, because the result tiers of ADR-0079
  key on that prefix. Recall strips the prefix, not the message, so a
  localised answer re-runs like an English one.

## Consequences

- A session with an installed renderer is single-threaded (the closure
  holds a Localizer, whose fluent bundles are not `Sync`). Every
  current frontend is single-threaded around its session; a future
  thread-bound frontend crosses the seam with its own actor or channel,
  as the withdrawn mobile facade already planned.
- The CLI, scripts, and piped output never localise: they install no
  renderer. Core tests pin the English lines (`error: unknown name:
  tax`), so a regression breaks loudly.
- The graph samplers skip erroring points by design, so a cartesian
  curve over an unknown name samples empty and raises nothing; the
  eager paths (data-plot arguments, the solar3d time expression) are
  where unknown names surface, and they localise through the same
  helper.
- Non-English error text is machine-drafted until a native pass walks
  the `err-` sections; the marker keeps the debt visible in the
  catalogue itself.
- Each converted variant adds one `err-` key row and one match arm; the
  catalogue test and the placeholder test grow with it. The interim
  state (some variants `None`) is deliberate and time-boxed by #334.

## Amendment: the prose carriers hold keyed messages (2026-12-04, ticket #331)

The decision above rejected changing payloads, and the tracer bullet
kept `Type(String)` intact. Converting the first prose batch (the
numeric Type cluster, #331) showed the interim as data loss: a raised
`Type` error knew only its finished English sentence, so its key and
arguments had to be reconstructed or re-baked by every later reader.
The prose carriers now hold data instead of prose, decided here so the
choice lives beside the original rather than in a shadow record:

- **The payload.** `Type` carries a `KeyedMessage`: the stable key, the
  English template, and the typed arguments (`Vec<(&'static str,
  String)>`). The variant name is unchanged; `message_key()` and
  `message_args()` now read the payload directly. The other prose
  carriers (`Parse`, `Domain`, `Dimension`) move to the same shape in
  their own tickets (#333, #332); until then a `KeyedMessage` without a
  key reports `None`, exactly like the old interim.
- **The English template stays in core.** The template travels with the
  raise site as a string literal with `{name}` slots, and `Display`
  substitutes the arguments in one pass (values are never re-scanned,
  so Debug reprs with braces survive byte-identically). English Display
  remains the one true text for logs, the CLI, and the pinned tests;
  the 240 eval tests pass unmodified, which is the byte-identity proof.
- **Key naming.** A multi-message variant appends a slug per message
  (`err-type-cannot-promote-decimal`); single-message variants keep the
  bare `err-<variant>` form of the original decision.
- **The compile sweep.** Evolving the payload moves every raise site at
  once (the reason the original decision gave for rejecting this).
  Unconverted sites keep their prose through `From<String>`/`From<&'static
  str>`, so the sweep is a mechanical `.into()` (212 sites in #331) that
  each later batch replaces with real keys. External matchers (cli,
  shell, tauri) needed only construction fixes; none read the payload.
- **Catalogue rows.** Each new key lands in all eight catalogues under
  the shared "Evaluation errors" section, the seven non-English rows
  marked as machine drafts by the existing section marker; the sweep
  test `error_keys_exist_in_every_locale` holds every locale to the key
  set automatically.

The rejected alternative stands corrected, not reversed: Display stays
derivable and byte-identical, and only the four prose carriers move at
all, each ticket by ticket, with #334 retiring the interim contract.

## Amendment: Parse carries keyed messages (2026-12-04, ticket #333)

The second prose carrier moves to the same form #331 chose for `Type`:
`Parse(KeyedMessage)`. The tokenizer and expression parser (49 raise
sites) and the graph, table, and data-plot command parsers (24 raise
sites) now hold keys and typed arguments; the ticket's estimate of "49
sites, about a dozen messages" covered only lib.rs and undercounted the
distinct messages: the real set is 73 sites and 59 distinct messages,
and the acceptance criterion is every distinct parse message, so both
files converted.

- **Keys.** `err-parse-<message-slug>`, mirroring the English Display
  template byte for byte (the placeholder arguments carry the Debug
  reprs the prose used to bake, such as `Some(Number(2.5))`, so the
  240 eval pins and the prefix tests stay green unmodified).
- **Literal braces in the catalogue.** FTL text has no brace escapes,
  so rows like `expected '{'` spell the brace as the string-literal
  placeable `{ "{" }` (and `{ "}" }`); core's own templates stay
  plain `{`/`}` because `KeyedMessage`'s Display only substitutes
  known argument names.
- **Defensive sites stay keyed with no trigger.** The destructuring
  pattern errors never surface through `parse_script` (the pattern
  grammar is tried first and rewound on any deviation), and the
  huge-number `invalid number` sites have no short trigger; they are
  converted and covered by the locale sweep, not by a raise-site test.
- **Catalogue.** The 59 keys land in all eight catalogues under the
  shared "Evaluation errors" section, inserted before the `err-type`
  rows so parallel tickets (#332) appending Type keys do not collide;
  the seven non-English blocks are machine drafts covered by the
  section's existing marker.

Remaining prose carriers: `Domain` and `Dimension` (5 sites).

## Alternatives considered

- **Translate the Display string at render.** Look up the English
  prose in a table per locale. Rejected at triage (#321): it keys on
  display text, which this repo treats as derived and unstable
  (ADR-0097's lesson), and it cannot fill placeholders reliably.
- **Give core a locale.** `Session` holds a language and localises
  inside core. Rejected: core would depend on the catalogues (either a
  new edge to `epher_i18n` or a hand-rolled catalogue inside core), and
  the CLI and logs would localise or need an escape hatch; the
  English-fallback rule would have to be punched through every path.
- **Change the payloads to carry keys.** `UnknownName { key, name }`
  instead of `UnknownName(String)`. Rejected: Display would no longer
  be derivable, every constructor and matcher across core would move at
  once, and the #334 contract would arrive before the first localised
  message did.

## Related

- ADR-0007 (localise the UI, never the scripting language)
- ADR-0008 (fluent catalogues, negotiation, English fallback)
- ADR-0079 (result tiers; the `error: ` prefix)
- ADR-0097 (history records what came back, not a display string)
- Issues: #321 (parent), #328 (this tracer), #329 (web render), #330
  (structured variants), #331, #332, #333 (prose batches), #334
  (contract)

## Implementation notes (2026-12-04)

Landed in #328: the accessors on `EpherError`; `err-unknown-name` in
all eight catalogues (seven marked as drafts) with
`error_keys_exist_in_every_locale` and the en/de placeholder tests;
`Session::set_error_renderer` with `render_error` at every flatten site
in `submit`, `submit_quiet`, `submit_all`, and `submit_entry`; the TUI
installs the renderer at its five Localizer sites and renders the
direct graph, solar, and surface error paths through `error_line`.

## Amendment: the Type carrier is fully keyed (2026-12-04, ticket #332)

The first amendment's interim is over for the Type variant: every Type
raise site now constructs `KeyedMessage::new` with a stable
`err-type-<slug>` key and typed arguments, so the variant's payloads
carry only data. The 194 remaining prose sites outside #331's numeric
cluster converted in one sweep (arithmetic and combine, matrix, string,
graph, astronomy, finance, calculus, control flow, and the long tail);
identical English templates share one key, which lands the Type family
at 161 catalogue entries per locale on top of #331's 11. Display stays
byte-identical: the 240 eval pins pass unmodified, and the few messages
containing literal braces (the npv/irr examples, the destructuring
hint) render them through the same one-pass substitution that leaves
non-slot brace runs alone. The catalogue test sweep holds all 161 keys
in the seven draft locales; the native pass remains owed. Parse,
Domain, and Dimension keep the keyless interim until #333 and #334.

## Amendment: the interim retires, every error is keyed (2026-12-04, ticket #334)

The contract is complete: no error variant carries formatted English
prose as data. The last three prose carriers moved to the #331 form,
and the interim that let them ride prose retired with them.

- **The last carriers.** `Domain`, `Dimension`, and `Io` now hold
  `KeyedMessage` like `Type` and `Parse`: 113 Domain raise sites
  (the `domain_error` helper's 108 callers plus 5 direct
  constructors) resolved to 103 keys, identical English templates
  sharing one key; 7 Dimension sites resolved to 5 keys; and Io's 8
  sites (7 in the CLI, 1 in the tauri shell, all wrapping OS error
  text) resolved to one key, `err-io`, whose `{ $error }` argument
  carries the OS text as data, the way `{ $name }` carries a name.
- **The interim constructors are gone.** `From<String>`/`From<&'static
  str>` for `KeyedMessage` are removed, so a keyless message can no
  longer be built; `key()` keeps its `Option` shape only so
  `message_key()` can hand the renderer seam its fallback contract,
  and `message_key()`/`message_args()` match exhaustively, which makes
  a future prose variant a compile error rather than a silent
  regression. The old pinning test ("a variant without a key yet
  reports none") became a sweep asserting all sixteen variants report
  a key.
- **The catalogue holds the whole set.** 109 new keys land the error
  catalogue at 351 keys in each of the eight locales, and the sweep
  test asserts that total explicitly, so dropping a key or a locale
  fails a test. The seven non-English blocks are machine drafts under
  the established marker; the native pass remains owed. Two message
  shapes whose English embeds a variable word (`cannot { $op }`,
  `never { $event }s`) localise through multiline select expressions
  with whole-sentence branches, per the #330 precedent and the
  fluent-rs single-line-select constraint.
- **Display stays byte-identical.** The 240 eval pins and every
  prose-pinning test stayed unmodified and green; payload access in
  the six eval tests that read a `Domain`/`Dimension` message gained a
  `to_string()` on the same pinned text, and two test-only helpers
  construct their `Parse` placeholder through `KeyedMessage::new`
  because the prose constructors they used no longer exist. The
  frontends' keyless-fallback fixtures ("5 m + 3 s" kept the English
  line) became keyed-fixture tests: with no keyless variant left, the
  last prose carrier localising through the catalogue is the fact
  worth pinning, and the Display fallback survives as the renderer
  seam's contract, pinned in core.
- **English Display for logs and piping still produces today's text.**
  Nothing outside the catalogue changed wording; `Display` still
  renders the variant prefix plus the English template with arguments
  substituted, so the CLI, logs, and history read exactly what they
  read before.

With this amendment the mechanism is whole: every error a frontend can
surface carries a stable key, typed arguments, and a byte-identical
English Display beside them.
