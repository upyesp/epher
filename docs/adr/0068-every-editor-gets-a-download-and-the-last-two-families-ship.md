# ADR-0068: Every editor gets a download, and the last two families ship

Date: 2026-09-17

Status: Accepted. Extends ADR-0066 and ADR-0067: per-editor download
links on the website, Cursor and VSCodium as first-class sections,
the Visual Studio extension as a shipped artifact, the tree-sitter
grammar as a standalone repository, and marketplace publication
explicitly parked.

## Context

After stage five, every editor family except Visual Studio had a
working path to the shared server, but the website page linked only
some artifacts, the Zed extension required cloning the repository,
Visual Studio was a paragraph of future tense, and the two VS Code
forks people actually use (Cursor, VSCodium) were not mentioned at
all. Separately, the Zed extension had no tree-sitter grammar, so
baseline highlighting and outline were absent until the user flipped
a semantic-tokens setting.

## Decision

1. **Every IDE section on the website carries a direct download
   link.** Stable names, one per client, resolved through the
   `releases/latest/download/<name>` pattern: `epher-vscode.vsix`,
   `epher-jetbrains.zip`, `epher-zed.zip`, `epher-nvim.zip`,
   `epher-vim.zip`, `epher-sublime.zip`, `epher-visualstudio.vsix`.
   CI builds and attaches them all; the config families ship as
   source zips because that is what their installation consumes.
2. **Cursor and VSCodium are first-class sections.** Both are VS
   Code forks with the same Install-from-VSIX flow, so they install
   the identical `epher-vscode.vsix` with identical behavior; the
   page says so in every language rather than leaving them to be
   inferred.
3. **The Visual Studio extension ships** (`clients/visualstudio`): a
   C# VSIX for Visual Studio 2022 on the platform's language-server
   client surface, the same first-run download of `epher-lsp` as
   every other client, built and smoke-checked by a windows CI leg,
   attached as `epher-visualstudio.vsix`. It is built on Windows in
   CI and cannot be exercised headlessly beyond packaging; first
   interaction testing happens in the IDE, on the same train.
4. **The tree-sitter-epher grammar is a standalone repository**
   (`upyesp/tree-sitter-epher`), because the Zed registry pins a
   grammar by repository plus revision. Its source lives in the epher
   repository under `grammars/tree-sitter-epher` and is pushed
   verbatim; the Zed extension pins the revision in its
   `extension.toml`. The grammar parses the entire shipped
   `epher scripts` corpus (433 scripts) without errors, and its unit
   suffix rule is adjacency-correct through a small external scanner.
   Baseline highlighting and outline in Zed now work out of the box;
   the semantic-tokens setting remains the path to the server's
   exact coloring.
5. **Marketplace publication is parked until the user explicitly
   asks.** No account setup, registry submissions, or publishing
   pipelines for any marketplace ride on general keep-going
   instructions; the releases page remains the distribution.

## Consequences

- The IDE Extensions page answers "how do I get epher into my
  editor" with a link and three steps for all nine editor families
  the page names; nothing requires cloning the repository.
- A release carries nine client artifacts alongside the installers
  and the server binaries, all under stable names; the version-lock
  discipline now spans vsix, plugin, dev extension, and grammar.
- The grammar's truth is split by design: tree-sitter answers
  structure (outline, baseline coloring), the language server
  answers meaning (semantic tokens), and the reference remains the
  normative text for both; the grammar documents its one deliberate
  looseness (chained comparisons parse, the language rejects them).
- Marketplace work has an explicit gate recorded in GLOSSARY.md, so
  it cannot begin by inference.

## Amendment (2026-09-12): Emacs joins as a config family

The page names ten editor families now. Emacs ships as
`epher-emacs.zip`, a ready-made `epher.el` (a derived major mode
with the conservative font-lock view of the grammar, filetype
detection, and the LSP wiring) speaking to the shared server through
eglot, which Emacs 29 ships built in, with an lsp-mode registration
beside it. Same rules as the other config families: source zip under
a stable name, download link on the page, no package.el publication.
The stable-name list above grows by one: `epher-emacs.zip`.

## Amendment (2026-09-13): Eclipse joins as a dropins family

Eleven families now. Eclipse ships as `epher-eclipse.jar`, a
dropins bundle, the classic analog of VS Code's "Install from
VSIX": the user copies the jar into `<eclipse>/dropins/` and
restarts. Inside is the smallest thing LSP4E accepts: one Java
connection-provider class that launches `epher-lsp` from PATH (the
emacs/vim/neovim bring-your-own-binary contract; the plugin never
downloads), and everything else declared in plugin.xml: the `.epher`
content type, the LSP4E server definition and contentTypeMapping,
and the shared TextMate grammar registered with TM4E with a
scopeNameContentTypeBinding for baseline highlighting. CI compiles
the class against the LSP4E bundle from the project's own p2
release repo (it is not on Maven Central), packages the jar, and
smoke-checks it; no p2 update site, no marketplace (the ADR-0068
gate stands). The stable-name list above grows by one:
`epher-eclipse.jar`.

## Amendment (2026-09-18): the VS Code Marketplace ships, publication unparked for that store

The user explicitly asked (2026-09-18), exercising the item 5 gate
for the VS Code family. `upyesp.epher` v0.5.42 is published on the
Visual Studio Marketplace; the release-train `epher-vscode.vsix`
stays attached to releases as the sideload route (forks, offline,
reproducibility), unchanged.

- **Publisher**: `upyesp`, created once in the publisher management
  portal. Publisher creation is the one step no API accepts (the
  gallery rejects programmatic creation with a reCAPTCHA check and
  vsce has removed `create-publisher`); everything after it is
  automatable.
- **Identity**: the Entra ID secure automated publishing route, not
  a personal access token. Publishing runs
  `vsce publish --azure-credential` (vsce 3.9.2), whose credential
  chain takes an Entra token for the Azure DevOps resource from the
  Azure CLI's device-code login on the provisioning machine. The
  publisher's owner is the publishing identity; no secret is stored
  anywhere.
- **Listing**: the extension's own README, icon (`images/icon.png`,
  256 px), `galleryBanner` dark theme, version and CI badges, and
  the real captures under `clients/vscode/images/` (editor,
  hover, completion, and the `demo.gif` animation). Nothing was
  mocked: the captures come from a real VS Code session driving the
  packaged extension.
- **CI publishes the same way**: `vscode-publish.yml` (reusable, and
  dispatchable on its own for tests) checks out, builds the same
  wasm + vsix recipe, logs Azure in with the repository's GitHub OIDC
  token (`az login --service-principal --federated-token`), and runs
  the same `--azure-credential` flag; the release train calls it at
  the tagged version. The trust is a workload identity federation
  credential on the app whose subject names the repo's `stores`
  environment in the immutable ID-bearing form
  (`repo:upyesp@25488264/epher@1332818283:environment:stores`; the
  repo postdates the July 2026 subject-format cutover). CI holds two
  identifiers (`AZURE_TENANT_ID`, `AZURE_CLIENT_ID`) and no secret
  material; until they exist the job skips with a notice, the repo's
  standard pattern.
- **How the identity became a publisher-authorized one**: not through
  the publisher Members picker, which could not resolve the service
  principal in any form (the publisher predates the tenant; its
  member search realm has no directory identities, and the principal
  has no email address to resolve). What worked: connecting the Azure
  DevOps organization to the tenant (Organization settings →
  Microsoft Entra) and adding the service principal as an
  organization user (Stakeholder). With that, the gallery accepts the
  principal's Entra token as far as reading the publisher's version
  state; an attempt on an already-published version returns a
  version conflict. **Corrrection, 2026-09-19:** that conflict is
  not proof of publish rights. The first real publish attempt by the
  train (v0.5.43) was denied: the principal lacks the publisher
  permission ("Make changes to, share, or view certificate of an
  existing extension"), and the manage portal's member picker offers
  no way to grant it to a principal with no email address. Until
  that grant exists, marketplace publishing rides on the owner's own
  Entra identity from the build machine (`vsce publish
  --azure-credential` as upyesp@gmail.com), which works; CI holds
  the wiring and needs only the membership grant to go live.
- **The website's IDE page links the marketplace**: the VS Code
  section leads with the marketplace install, the
  `epher-vscode.vsix` download stays beside it as the sideload
  route, and all eight locale catalogs carry the change.
- **Open VSX is untouched**: a separate registry with its own
  account, still parked.

## Amendment (2026-09-29): the Eclipse Marketplace ships via a p2 update site

The user asked for the Eclipse channel to complete (2026-09-29),
exercising the item 5 gate for that family. The dropins jar stays as
the manual route; beside it the repository now carries a real p2 update
site, which is the only install path the Eclipse Marketplace Client
accepts.

- **Tycho layout**: `clients/eclipse/pom.xml` aggregates the existing
  LSP4E bundle with a new feature
  (`io.github.upyesp.epher.eclipse.feature`) and a
  `eclipse-repository` module whose `category.xml` registers the
  feature under the category `epher`. `mvn clean verify` writes the
  publishable tree to the updatesite module's `target/repository/`:
  `content.jar`, `artifacts.jar`, `p2.index`, `features/`, `plugins/`.
- **Versions are stamped, not committed**: every version surface stays
  a `0.0.0` placeholder in the repository, and the build runs
  `tycho-versions:set-version` with the train version first, so the
  site metadata carries the same `0.5.x` as every other client. One
  command covers all of them; a set of seds misses `category.xml`.
- **Dependencies resolve by themselves**: the bundle's MANIFEST now
  names the bundles whose extension points `plugin.xml` uses
  (`org.eclipse.core.contenttype`, `org.eclipse.core.runtime`,
  `org.eclipse.lsp4e`, `org.eclipse.tm4e.languageconfiguration`,
  `org.eclipse.tm4e.registry`). Verified with the p2 director against a
  fresh destination: installing the feature pulls LSP4E and TM4E from
  the standard Eclipse release repository without the user installing
  anything first.
- **Hosting**: `eclipse-publish.yml` publishes the repository to
  gh-pages under `eclipse/updates/`, and the site build archives it
  beside `apt/` and `rpm/`, so the stable URL is
  `https://epher.org/eclipse/updates/`. It rides the release train
  (called from `release.yml`), is dispatchable by hand for the first
  publication, and needs no secret: the Marketplace is a browser-only
  web form with a read-only public API.
- **The listing remains human work**: a Foundation account, the
  Solutions Listing form (Update Site URL plus the Feature ID), and
  moderation. The field values, the logo, and the gallery live in
  `clients/eclipse/listing/`.

## Amendment (2026-12-19): Emacs gains a package.el tarball

Every release now attaches `epher-<version>.tar` beside the
`epher-emacs.zip` source zip: a package.el multi-file tarball whose
top directory is `epher-<version>/`, containing `epher.el`, a generated
`epher-pkg.el` (its version and `Package-Requires` read from the
`epher.el` headers, so they cannot drift), `README.md`, and `images/`.
Users install it with `M-x package-install-file`, no git clone and no
package archive required.

The tarball's name is versioned, like the Eclipse update-site zip, so
it does not join the stable-name list above; `scripts/verify-release`
requires `epher-<version>.tar` alongside the stable assets, and the
release notes name it. `epher-emacs.zip` stays unchanged as the source
zip: MELPA continues to build from `clients/emacs/epher.el`. No
package archive publication is added: the tarball is a release
download, and MELPA remains the archive route.
