# Submitting epher to the Zed extension registry

The official channel is the Zed Extension Registry, browsed at
`https://zed.dev/extensions/epher` and in the editor's Extension
Gallery. There is no developer portal, no Zed account, and no
publishing token: publication is a pull request to
`zed-industries/extensions`, every later version is another PR, and
Zed's own CI does all packaging and publishing after merge
(`docs/research/zed-publishing.md` is the 2026-09-29 historical
research; this directory carries the current state).

Artifacts in this directory:

- `extensions-entry.toml`: the PR payload. It carries the submodule
  setup, the `extensions.toml` fragment, and the `[grammars.epher]`
  pin, which is already declared in `clients/zed/extension.toml`.
- `../LICENSE`: added for this channel. Zed's license rules require an
  accepted license file **inside the extension's path**, not merely at
  the repository root, and as of 2025-10-01 CI fails without it.
- `NOTES.md`: the 2026-09-29 capture record and the current
  verification checklist and results.

## Current extension state (2026-12-21; version rule 2026-12-28)

- **Version**: `0.9.50`, the epher release train's version, in
  `clients/zed/extension.toml`, `clients/zed/Cargo.toml`, the crate's
  `Cargo.lock` and this directory's `extensions-entry.toml`. Every
  extension and plugin carries the train version (ADR-0073 as amended
  2026-12-28): `scripts/train` rewrites all four on each train and
  `scripts/check-version-lock` requires the train version in each. The
  registry requires the version to never decrease, which trains satisfy
  by moving forward. The open pull request below still pins `0.9.43`.
- **Server release policy**: at runtime the extension resolves the
  newest non-prerelease `upyesp/epher` release with assets
  (`latest_github_release`, independent of its own version), downloads
  the platform asset into a cache directory keyed by the server release
  version, prunes older server version directories, and reuses a valid
  installed binary across restarts, including offline. A 24-hour
  freshness marker controls when it rechecks GitHub: a newer release is
  downloaded and pruned, the same version is reused without a download,
  and a lookup failure or missing platform asset falls back to the
  cached binary. A server release changes none of this; every train
  still moves the extension version and the registry entry (ADR-0073
  as amended 2026-12-28).
- **Explicit local server**: `lsp.epher-lsp.binary.path` takes
  precedence over download, skips release lookup, network, and status
  calls, and errors when the path is missing or not executable (tilde
  forms `~`, `~/...`, `~\...` expand from the worktree home directory;
  an unresolvable home also errors); only the path is read from the
  binary table, and no automatic PATH search is added. Documented in
  `clients/zed/README.md`.
- **Grammar pin**: `clients/zed/extension.toml` declares
  `[grammars.epher]` with repository
  `https://github.com/upyesp/tree-sitter-epher` and rev
  `be8433c35d7eab04b99fa55f997f5c1dab1c9adc` (the repository's `main`
  HEAD when checked 2026-12-21). The repository exists, and Zed's
  registry packaging passed with this same pin on the old submission.
  A dev-extension install resolves wasi-sdk locally to compile the
  grammar (the 0.5.47 field-report cost); registry installs download a
  finished package.
- **Semantic token rules**:
  `clients/zed/languages/epher/semantic_token_rules.json` exists and
  styles the server's custom `unit` token type. Semantic tokens refine
  the grammar coloring and are enabled in Zed settings
  (`"languages": { "epher": { "semantic_tokens": "full" } }`); inlay
  hints likewise.
- **Run surface**: `clients/zed/languages/epher/tasks.json` and
  `runnables.scm` ship an `.epher` runnable and the task
  `epher: run current file`, which runs `epher $ZED_FILE` in Zed's
  integrated terminal. It needs the `epher` CLI on PATH; the inline
  answers come from `epher-lsp` and need no CLI. Zed has no
  extension-API commands, panels, or webviews; this task template is
  its language-extension run surface.

## Registry PR #7812 (updated to 0.9.43)

`zed-industries/extensions#7812` ("Add epher", from `upyesp/extensions`
branch `add-epher`) is the open first-publication PR. It was updated
from the old 0.5.57 submission to the amended extension commit: the
`extensions/epher` submodule points at the exact public commit of this
version (`0.9.43`), `extensions.toml` has `version = "0.9.43"`, and
that commit carries the grammar pin, semantic token rules, run
task/runnable, independent newest-release downloader, and explicit
binary override described above. The PR's CLA check is signed, and its
packaging and danger checks pass at the updated head. Its old head was
an unreachable commit, which the update removes.

The extension version is a train copy since 2026-12-28 (ADR-0073), so
each epher release moves it. At this writing the tree carries `0.9.50`
and the pull request still pins `0.9.43`.

Every train moves the extension version, so the update below is a
per-train step, and while #7812 is open each train's update is pushed
to it:

1. Point the fork's `extensions/epher` submodule at the exact public
   commit (a commit reachable from a branch, not a detached commit).
2. Bump `[epher] version` in `extensions.toml` to the version in
   `clients/zed/extension.toml` at that commit (`extensions-entry.toml`
   in this directory carries the same line).
3. Run `pnpm sort-extensions`; commit and push to `add-epher`.
4. Verify the registry's package and danger checks pass.
5. If `add-epher` can no longer be updated, open a fresh PR from the
   fork with the same content.

## Secrets

- Registry submission and update PRs need no Zed account, publishing
  token, or developer portal; they are GitHub pull requests by a human
  account.
- First publication needs none beyond the GitHub account. The review
  conversation is human and the 3-week responsiveness rule is real.
- A future automated update workflow would use one secret:
  `ZED_EXTENSIONS_TOKEN`, a GitHub personal access token with `repo`
  and `workflow` scopes that can push to the `upyesp` fork of
  `zed-industries/extensions` and open the PR upstream, stored in the
  `stores` environment. No registry update workflow is implemented in
  this repository yet; `docs/research/zed-publishing.md` sketches one,
  and that historical sketch still carries the old lockstep
  assumptions. Nothing waits on it; updates can be done by hand.
- Zed's CI uses its own credentials after merge; no contributor
  credential is involved at any publishing step.

## Before the PR (repo work)

1. **License**: done. `clients/zed/LICENSE` is a copy of the root MIT
   LICENSE, which is one of the accepted licenses. The rule is about
   the file living in the extension directory, and a copied file
   satisfies it the same way a symlink does.

2. **Grammar pin**: done. `clients/zed/extension.toml` declares
   `[grammars.epher]` against `https://github.com/upyesp/tree-sitter-epher`
   at rev `be8433c35d7eab04b99fa55f997f5c1dab1c9adc`. Zed's packaging
   pipeline clones the declared grammar repository and compiles it with
   wasi-sdk on Zed's CI, so the registry package ships with the grammar
   built. The dev-extension wasi-sdk cost is documented in the README
   and `extension.toml`; it does not apply to registry installs. The
   exact block and status are recorded in `extensions-entry.toml`,
   Part 3.

3. **Extension version**: done, and kept by the train.
   `clients/zed/extension.toml`, `clients/zed/Cargo.toml`, the crate's
   `Cargo.lock` and `extensions-entry.toml` all carry the epher release
   train's version (`0.9.50`); `scripts/train` rewrites them and
   `scripts/check-version-lock` fails without it (ADR-0073 as amended
   2026-12-28). The registry version must never decrease. At runtime
   the extension resolves the newest released `epher-lsp` for the
   platform from `upyesp/epher`, whatever its own version.

4. **Test at the exact commit you submit**: install the extension as a
   dev extension at the pinned submodule commit and verify language
   start, diagnostics, inlay hints, hover, completion, semantic tokens,
   and the `epher: run current file` task on the supported platforms. Compile the wasm
   once (`wasm32-wasip2`) as a smoke test; `zed-extension` from Zed's
   `crates/extension_cli` is the packaging CLI Zed's CI pins. The
   macOS Apple silicon live smoke test passed on 2026-12-21; the local
   checks and the Linux/Windows pending matrix are recorded in
   `NOTES.md`.

5. **README split**: the registry listing renders no README, so the
   README's job is the repository audience. Keep install-by-search
   first, keep the two settings to flip (semantic tokens, inlay hints)
   prominent, and keep social media links out. The listing text itself
   is the `description` string in `extension.toml`; no screenshots,
   icons, or categories exist to prepare.

6. **Prerequisites self-check**: id `epher` is unique, kebab-cased, and
   contains none of the reserved words; the description is English and
   names what it does; the extension does not duplicate an existing
   registry entry.

## The first-publication PR

A fresh submission (PR #7812 already exists; update it instead unless
its branch cannot be updated):

1. Fork `zed-industries/extensions`, to a personal account if
   possible: Zed staff sometimes push fixes to a contributor's PR.
2. Add the submodule at exactly `extensions/epher`:

   ```sh
   git submodule add https://github.com/upyesp/epher.git extensions/epher
   ```

3. Add the `[epher]` table from `extensions-entry.toml` to
   `extensions.toml`, then run `pnpm sort-extensions` (CI enforces the
   sort of `extensions.toml` and `.gitmodules`).
4. Commit and open the PR. The PR template is a single checklist line:
   read the contribution guidelines. Rules: exactly one extension per
   PR, at most three open PRs, and a response to maintainer feedback
   within 3 weeks or the PR is closed (a fresh PR may be opened any
   time).
5. A human maintainer reviews; first feedback usually takes a few
   weeks, occasionally one to two months. Updates are held to the same
   standards as new submissions.

## After the merge (Zed's CI, not ours)

- On every push to main, Zed's `package-extensions` job compiles each
  extension whose version is not yet in its blob store with the pinned
  `zed-extension` CLI and uploads it. No contributor credential is
  involved.
- A version publishes exactly once. A same-version re-merge is a no-op,
  and there is no replace or delete mechanism for authors; a broken
  package is fixed with a new version and a new PR.
- The extension id is immutable, and the version must never decrease.

## Every later release train

A new epher release train does not require a Zed extension version
bump or registry update: the installed extension resolves the newest
released `epher-lsp` for the platform at runtime. When the extension
itself changes, publish its independent strict-semver version with a
registry update:

- The documented community automation is
  `huacnlee/zed-extension-action@v1` with `push-to: upyesp/extensions`
  and `COMMITTER_TOKEN` set to `ZED_EXTENSIONS_TOKEN`. On a tag push it
  updates the fork's submodule pointer and `extensions.toml` and opens
  the PR upstream. No such workflow exists in this repository yet.
- The official `zed-industries/zed-extension-action` no longer exists
  (its URL 404s); any guide naming it is stale.
- Manual fallback, per the upstream updating doc:

  ```sh
  git submodule update --remote extensions/epher
  # bump `version` in extensions.toml to match
  # clients/zed/extension.toml at the pinned commit
  pnpm sort-extensions
  ```

- The update workflow sketched in `docs/research/zed-publishing.md` is
  historical and not implemented in this repository. If implemented,
  it must verify that `clients/zed/extension.toml` and
  `clients/zed/Cargo.toml` agree on strict semver and that the newest
  `epher-lsp` release carries the platform assets the extension
  downloads at runtime, not that the extension version equals the
  release tag. The sketch gates on `ZED_EXTENSIONS_TOKEN` and skips
  with a notice until the secret exists.
