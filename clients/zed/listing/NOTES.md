# Zed listing captures; how they were taken (2026-09-29)

> **Historical record.** These captures were taken on 2026-09-29 with
> extension 0.5.57 and epher-lsp 0.5.57, before the 2026-12-21 Zed
> amendments: the independent newest-release downloader, the explicit
> binary override, the run task/runnable, and the current extension
> version 0.9.43. The current state and verification record are in the
> last section of this file.

All five deliverables in `clients/zed/images/` are exactly 1244x900, window-only
captures of Zed stable rendering on the headless rig (display :99, Xvnc
1920x1200x24, Mesa 25.0.7 software Vulkan, `ZED_ALLOW_EMULATED_GPU=1`). Dark
theme = Zed's default One Dark; buffer font size 15. No image was resized
except the GIF frames, which were already 1244x900.

## What was installed (historical, 2026-09-29)

- **Zed stable 1.21.0** (`/home/pete/.local/bin/zed`, build 33c95853).
- **epher extension 0.5.57** as a **dev extension**: command palette →
  `zed: install dev extension` → picked `/home/pete/code/epher/clients/zed`
  in the GTK folder chooser. Zed compiled it itself (wasm32-wasip2, ~9 s,
  `extension.wasm` written into the extension dir, covered by its
  .gitignore) and linked `~/.local/share/zed/extensions/installed/epher`
  back to the repo folder. Log line: `finished compiling extension
  "/home/pete/code/epher/clients/zed" in 9.16s`.
- **epher-lsp 0.5.57**, downloaded by the extension itself on first
  activation from the GitHub release `v0.5.57` into
  `~/.local/share/zed/extensions/work/epher/epher-lsp-0.5.57/epher-lsp`
  (the 0.5.49 per-version-dir fix confirmed working). Language server
  start is in Zed.log at `07:35:50`.
- Settings actually required (in `~/.config/zed/settings.json`); without
  these the buffer colors nothing and shows no answers:

```json
{
  "theme": "One Dark",
  "inlay_hints": { "enabled": true },
  "buffer_font_size": 15,
  "languages": {
    "epher": {
      "semantic_tokens": "full",
      "inlay_hints": { "enabled": true }
    }
  },
  "show_completion_documentation": true
}
```

The canonical `demo.epher` from `docs/research/capture-rig.md` lives in
`~/zed-demo/`. The demo project worktree must be **trusted** (Zed opens
single files in Restricted Mode; the language server does not start until
you click through the trust dialog).

## The shots

- `editor.png`; hero. Whole 1244x900 window, demo.epher open, all eight
  statement lines carrying live inline answers (`= 6371 km` … `= 1`),
  semantic-token coloring on, cursor parked at the end of
  `graph sin(x)`.
- `hover.png`; mouse hovered over `height` (line 12); popup reads
  "height: a variable in this document" plus the current value `= 4 m`.
- `completion.png`; new line at end of buffer, typed `sq`, `ctrl+space`;
  menu shows `sqrt`, `september_equinox`, `chisq_gof` from the catalog.
- `results.png`; see below.
- `demo.gif`; 9 frames (empty buffer → lines 1–7 typed one per frame →
  settled last frame), typed live with `xdotool type --delay 40`, one
  frame captured after each line completes, answers appearing as inlay
  hints; assembled with `convert -delay 50 -loop 0`.

## results.png, honestly

At capture time (extension 0.5.57) the extension exposed **no run
surface**: Zed's extension API has no commands, panels, or webviews
(ADR-0069), so results.png shows the **integrated terminal** running
the calculator over the same file;

```
/home/pete/code/epher/target/release/epher-cli /home/pete/zed-demo/demo.epher
```

It prints the same transcript the editor shows inline (`= 6371 km` …
`= 1`, `graph: sin(x)`), with the editor and its inline answers still
visible above. It is a real terminal run, not a mock pane.

Current extension (0.9.43): the extension ships
`languages/epher/tasks.json` and `languages/epher/runnables.scm`, so an
`.epher` buffer offers a runnable indicator and the task
`epher: run current file`, which runs `epher run $ZED_FILE` in the
integrated terminal (the `epher` CLI must be on PATH). Zed still has no
extension-API commands, panels, or webviews, so the historical terminal
shot remains a real run.

## Quirks a re-shoot must know

1. **xdg-desktop-portal must be running** or `install dev extension`
   silently shows no folder chooser: `XDG_RUNTIME_DIR=/run/user/1000
   DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus /usr/libexec/xdg-desktop-portal`
   and `/usr/libexec/xdg-desktop-portal-gtk` (both were started by hand
   here). In the chooser, navigate Home → code → epher → clients, select
   `zed`, press Select. The location bar (ctrl+L) flakes over xdotool;
   clicking through is deterministic.
2. **Inlay hints are hidden on the cursor's own line.** The answer for a
   line appears once the cursor moves off it (hint refresh debounce is
   ~1–2 s after the edit). For demo.gif each frame is therefore captured
   after pressing Return (cursor already on the next line), never before.
   Same trick applies to editor.png: park the cursor on `graph sin(x)`,
   which produces no answer, so every answered line is visible.
3. **Completion docs arrive as LSP `detail` strings** (see
   crates/projection/src/analysis.rs; `detail: signature + description`), so
   Zed renders them truncated in the menu rows and shows no separate docs
   pane. The popup in completion.png is exactly what a user gets; do not
   wait for a docs pane.
4. **Comment auto-continuation**: Zed inserts `// ` on Return after a
   comment line (the language config declares line comments). At capture
   time the extension did not yet declare a grammar; the current
   `extension.toml` declares `[grammars.epher]` pinned to
   `upyesp/tree-sitter-epher`, so a re-shoot also compiles/resolves the
   grammar through wasi-sdk. For the typed demo.gif,
   `"extend_comment_on_newline": false` was set during capture and
   reverted afterwards; a human typing the demo would hit this too.
5. **Historical CLI**: `/usr/bin/epher` on the capture box was stale
   0.5.38 with no `run` subcommand. The terminal run in results.png uses
   the repo release build `target/release/epher-cli` (0.5.57, matching
   the then-pinned server train). The extension version is no longer
   tied to the server release (ADR-0066 as amended 2026-12-21); a
   current box needs a recent `epher` CLI on PATH for the run task, and
   the extension downloads the newest `epher-lsp` independently.
6. **Cargo.lock churn** (still true on 2026-12-21): Zed's install-time
   compile, and any cargo command without `--locked`, rewrites the
   `epher-zed` version entry in `clients/zed/Cargo.lock`. The lock still
   records 0.5.49 against `Cargo.toml` at 0.9.43. Restore or revert the
   lock after builds/captures to keep the tree as found.
7. The trusted-worktree prompt and the first-run onboarding (theme/keymap
   page) both need clicking through on a fresh data dir; the update nag
   ("Failed to Update", no rsync on this box) appears in the title bar
   until dismissed.

## Current state and verification record (2026-12-21)

### Current extension state

- Extension version `0.9.43` in `clients/zed/extension.toml` and
  `clients/zed/Cargo.toml`; `scripts/check-version-lock` checks the two
  agree and are strict `x.y.z` semver.
- `clients/zed/extension.toml` declares `[grammars.epher]` against
  `https://github.com/upyesp/tree-sitter-epher` at rev
  `be8433c35d7eab04b99fa55f997f5c1dab1c9adc` (repository `main` HEAD
  when checked).
- `languages/epher/semantic_token_rules.json` exists for the custom
  `unit` semantic token type.
- `languages/epher/tasks.json` and `runnables.scm` provide the
  `epher: run current file` task and runnable.
- The extension resolves the newest `epher-lsp` release independently
  of its own version (server-version cache directories, pruning, a
  24-hour freshness-marker release recheck, offline cache fallback),
  documented in `clients/zed/README.md` and the ADR-0066 / ADR-0069
  amendments.
- `lsp.epher-lsp.binary.path` overrides the download and is validated
  through the worktree (including `~`, `~/...`, and `~\...` expansion
  from the worktree home directory); only the path is read from the
  binary table. Documented in `clients/zed/README.md`.
- Registry PR `zed-industries/extensions#7812` is still the stale
  0.5.57 submission (submodule `9e1da3c8021355b99b996cfc3fe654f29835b9c0`,
  `extensions.toml` `version = "0.5.57"`). It needs the exact public
  commit and matching version once approved. No push or comment was
  made.

### Local checks actually run (2026-12-21, macOS aarch64, Rust 1.99.1)

- `scripts/check-version-lock`: exit 0; both Zed manifests are `0.9.43`.
- Windows asset layout (#416 AC4): extracted the shipped v0.9.43 asset
  `/tmp/epher-zed-notes/assets/epher-lsp-windows-x86_64.zip` with
  `unzip -q /tmp/epher-zed-notes/assets/epher-lsp-windows-x86_64.zip -d /tmp/epher-zed-416-verify/epher-lsp-0.9.43`
  (archive lists one root entry `epher-lsp.exe`, 3966976 bytes; zip
  sha256 `b4b51f53cfe6f6d69c5f0f0559f42661dc7bae79f3e87e9f407ff5a855fca7d4`).
  `test -f .../epher-lsp-0.9.43/epher-lsp.exe` and `test ! -d` pass;
  Python `stat.S_ISREG(os.lstat(...).st_mode)` is `True` (`is_dir=False`,
  size 3966976, sha256
  `5e9ce358c209c7201e342af94b351c266ff5a919f7e5296dba7b05add907dc1b`).
  The regular file lands at the exact path handed to Zed after extracting
  the Zip into the version directory.
- Native tests:
  `cd clients/zed && CARGO_TARGET_DIR=/tmp/epher-zed-421-target-native cargo test --offline`
  → 34 passed, 0 failed (includes the task/runnable tests reading
  `languages/epher/tasks.json` and `runnables.scm`, the freshness-marker
  cache/recheck tests, and the tilde-path validation tests).
- Wasm build:
  `cd clients/zed && CARGO_TARGET_DIR=/tmp/epher-zed-421-target-wasm cargo build --target wasm32-wasip2 --release --offline`
  → exit 0, produced `epher_zed.wasm` (388K) outside the repo.
- Packaging: followed the `build-installers.yml` tar rules
  (`tar --exclude=./target --exclude=./*.wasm -cf - .` from
  `clients/zed`, unpacked under `epher-zed/`, zipped) into
  `/tmp/epher-zed-421-package/artifacts/epher-zed.zip`. Verified it
  contains `extension.toml`, `LICENSE`, `README.md`, `src/lib.rs`,
  `languages/epher/{config.toml,highlights.scm,tasks.json,runnables.scm,semantic_token_rules.json}`,
  has no `target/` or `.wasm` entries, and both `extension.toml` and
  `Cargo.toml` inside the zip say `0.9.43`.
- Listing payload/manifest consistency: checked the `[epher]`
  `version` key in `extensions-entry.toml` against `extension.toml` and
  `Cargo.toml`; all carry `0.9.43`. The grammar rev `be8433c...` in
  `extensions-entry.toml` agrees with `extension.toml`, and all referenced files
  (`LICENSE`, `languages/epher/{config.toml,highlights.scm,tasks.json,runnables.scm,semantic_token_rules.json}`,
  `src/lib.rs`, `README.md`) exist in the source tree and in the
  packaged zip.
- `clients/zed/Cargo.lock` was restored after the cargo runs; it remains
  stale at `epher-zed` 0.5.49 as noted in quirk 6.

### Live dev-extension smoke test: NOT RUN (pending)

No live Zed UI verification was run locally: this machine has no Zed
binary on PATH or in `/Applications`, no display rig, and no
Linux/Windows/macOS UI matrix. Do not record any of these as passing
until a real run at the exact submitted commit:

- [ ] Linux x86_64 and Linux ARM64
- [ ] macOS Apple silicon
- [ ] Windows x86_64

On each supported platform, install the extension as a dev extension at
the exact commit the registry submodule pins (dev installs resolve
wasi-sdk locally for the declared grammar), open a trusted worktree
with an `.epher` file and semantic tokens/inlay hints enabled, and
verify:

- [ ] language server starts (`Zed.log`; `epher-lsp` downloaded or
      cached under the work directory keyed by the newest server release
      version)
- [ ] diagnostics
- [ ] inlay hints
- [ ] hover
- [ ] completion
- [ ] semantic tokens (`unit` styling, `"semantic_tokens": "full"`)
- [ ] runnable indicator and `epher: run current file` runs
      `epher run <file>` with the `epher` CLI on PATH
- [ ] optional: `lsp.epher-lsp.binary.path` override starts a local
      binary with no download

The 2026-09-29 Linux rig procedure above (Xvnc :99, xdg-desktop-portal,
trusted worktree, settings) is the starting point for a Linux re-shoot.
