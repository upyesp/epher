# ADR-0102: each mobile app owns a sandboxed Native Store, and the Store gains forward-only migrations

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-03
- **Amends:** ADR-0002 (the Native Store now includes one Store per
  phone, shared with nothing else), ADR-0010 (the desktop opens its
  Store through the same migration door)

## Context

ADR-0002 defines two physical Stores with one schema: the Native
Store, shared on one device by the CLI, the TUI and the desktop app,
and the Web Store in the browser sandbox. ADR-0010 makes the desktop's
native process the owner through a `DocStore<FsStore>` rooted at
`default_store_dir()`, and its 2026-08-27 amendment makes the shared
store a publish/subscribe contract: the long-lived frontends watch the
store directory through `epher_store`'s `watch` module (`notify`
behind the `fs` feature) and reload in place. Its 2026-11-27 amendment
sets the unreadable-store rule: the desktop refuses to save what it
could not read, and a frontend whose reload fails warns once and keeps
the session in memory authoritative.

`epher_store` today: the `Storage` trait (`get`, `put`, `list`,
`remove`) over bytes with two impls, `FsStore` (feature `fs`, which
also pulls in the `notify` watcher) and `MemoryStore`; `DocStore<S:
Storage>`; files `<kind>/<name>.json` with kinds function, constant,
script and setting; settings documents history, language, session,
theme, pois, exact, format and separators; an atomic write through a
`.json.tmp` file renamed over the target; `default_store_dir`
resolving `EPHER_STORE_DIR`, then `$HOME/.epher`, then on Windows
`%USERPROFILE%\.epher`; and a `watch` module running a `notify`
watcher thread (`PollWatcher` on iOS, inotify on Android). No
migration mechanism exists. ADR-0097 made the history format change
one-way (a pre-0097 binary cannot read the new list) and relied on
the read path accepting both forms.

The iOS app and the Android app (ADR-0098) each run in a platform
sandbox with an application-support directory of their own. No
environment variable and no home directory applies there, no other
epher process exists on the phone to publish to or subscribe from,
and the Store a build writes outlives the build, so a Store laid down
under a newer schema may be opened by an older binary.

## Decision

- **Each app owns a sandboxed Native Store.** The iOS app and the
  Android app each open a `DocStore<FsStore>` through `epher_store`
  (behind ADR-0100's facade), with the same files and the same schema
  as every other Store (ADR-0002): the same `<kind>/<name>.json`
  layout, the same settings documents, the same atomic write. The
  Store root is supplied by the app: the platform's
  application-support directory. `EPHER_STORE_DIR` and `$HOME/.epher`
  do not apply on a phone, and `default_store_dir` is not called
  there.
- **One Store per phone, shared with nothing else.** Each is a Native
  Store in ADR-0002's sense with exactly one participant. The
  publish/subscribe of ADR-0010 has no second participant there, so
  no watcher runs on phones; `FsStore` without the watcher is the need
  ADR-0100 names for the `fs` feature split.
- **A schema-version marker sits at the Store root: `version.json`,
  holding the schema number.** The first schema number is 1, for the
  layout as it stands today: the four kinds, the settings documents
  listed above, and the history of ADR-0097, whose read path accepts
  both forms. A Store without the marker is schema 1.
- **Migrations are forward-only, in `epher_store`, run at open before
  any write, and idempotent.** Opening a Store reads the marker. A
  number lower than the binary's schema runs the migrations from that
  number to the binary's, one step at a time, and writes the marker
  once at the end; each step is a no-op on a Store it has already
  transformed, so a process that dies between the last step and the
  marker write re-runs that step harmlessly on the next open. An
  equal number does nothing. No binary ever migrates a Store
  backward. The door is implemented once, in `epher_store`, not in
  the facade and not in an app.
- **A newer schema opens read-only.** A Store whose marker is higher
  than the binary understands opens read-only: reads succeed, every
  write through the Store is refused, and the frontend warns once.
  This extends the unreadable-store rule of ADR-0010's 2026-11-27
  amendment from a file the frontend cannot parse to a Store the
  binary cannot understand.
- **The desktop and the other native frontends open through the same
  door.** The desktop's `DocStore<FsStore>` (ADR-0010), and the CLI,
  REPL and TUI on the same Native Store, open through the same
  migration door, so the next format change after ADR-0097 is a
  migration and not a one-way cost.
- **Explicit export is the only way data leaves a phone.** Portability
  between devices stays explicit file export (ADR-0002); there is no
  cloud sync and no watcher to sync with.

### Alternatives considered

- **A separate schema for phones.** Breaks ADR-0002's one schema for
  no gain; declined.
- **Migrations in the facade or in each app.** Three implementations
  and none for the desktop; declined.
- **The marker as a settings document.** The settings documents are
  user data; the schema number is not a setting. A root file keeps
  every `<kind>` listing untouched.
- **The ADR-0097 approach again: a tolerant read and no marker.**
  Works for one format change, and gives a binary no way to know the
  Store is newer than it. The tolerant read of history stays inside
  schema 1; it is not the mechanism for the next change.
- **A watcher on phones.** `notify` runs on both platforms; with no
  second participant it would watch an empty room. Declined.

## Consequences

- ADR-0002's count changes: the Native Store is one Store per device
  shared by the CLI, the REPL, the TUI and the desktop app, plus one
  Store per phone, shared with nothing. One schema still covers all
  of them.
- Every native frontend gains a launch-time door: open, read the
  marker, migrate forward if needed, never write before that. A
  migration that is not idempotent, or a binary that writes before
  the door, is a defect against this ADR.
- The marker is written by the first migration; a schema-1 binary
  writes no `version.json`, and an unmarked Store is read as schema 1
  whichever binary opens it.
- Binaries older than this ADR do not read the marker and are not
  protected by it; ADR-0097's one-way cost stands for them. Every
  binary from this release train on is covered: an older one meets a
  newer Store read-only, with one warning, instead of clobbering it.
- ADR-0010's 2026-11-27 known limitation stands for a frontend left
  open while the Store changes under it; the door covers the restart
  that amendment prescribed, since the older binary is read-only from
  its next open.
- `epher_store`'s `fs` feature must separate `FsStore` from the
  watcher before the apps can open a Store (ADR-0100); the desktop
  keeps its watcher through the same crate.
- No cloud sync. A user who changes phones carries their work by
  exporting it, as ADR-0002 has always provided.
