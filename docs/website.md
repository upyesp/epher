# Website and GitHub Pages

The project is published at **https://epher.org/** (custom domain on
GitHub Pages), built and deployed by the `pages` workflow
(`.github/workflows/pages.yml`). Delivery is staged (ADR-0062): work
lands on the `staging` branch, a preview of every push appears at
**https://upyesp.github.io/epher-preview/**, test installers build on
demand into a hidden draft release, and only a promotion (a `staging →
main` pull request + version tag) moves anything live.

## Site layout

| Path | Content | Source |
|---|---|---|
| `/` | Landing page, hero, features, downloads | `site/index.html` (static HTML/CSS/JS, committed) |
| `/privacy.html` | Privacy (what stays on your device) | `site/privacy.html` |
| `/guide/<lang>/` | User guide, eight languages | `site/guide/<lang>.md` → built |
| `/examples.html` | Copyable examples (CLI, REPL, app) | `scripts/build-examples.mjs` → built |
| `/scripts.html` | The scripts browser (the `epher scripts` repository) | `scripts/build-scripts.mjs` → built |
| `/reference/` | The language reference, the formal, normative definition of epher (English only; the guide teaches, the reference specifies) | `site/reference.md` → `scripts/build-reference.mjs` → built |
| `/ide.html` | IDE Extensions: the editor story (ADR-0066), the shared language server, the VS Code pilot, and the release assets | `site/ide.html` (static HTML/CSS/JS, committed) |
| `/apt/`, `/rpm/` | The deb and dnf repositories (ADR-0061) | `gh-pages` branch (archived in), `packaging/repo-pages/` (index pages) |
| `/eclipse/`, `/eclipse/updates/` | The Eclipse p2 update site (ADR-0068) | `gh-pages` branch (archived in), `packaging/repo-pages/` (index pages) |
| `/pwa/` | The web app (PWA, offline-first) | `crates/web/dist` (built by trunk in CI) |
| GitHub Releases | unified platform installers (ADR-0011) | built by `.github/workflows/release.yml` |

The deb, dnf and p2 repositories live on the `gh-pages` branch (the
release workflow commits the first two, the eclipse-publish workflow
the third) and the site build archives them into the deployed tree.
GitHub Pages serves no directory listing and the repositories ship no
index file of their own, so the build also copies a browser-facing
`index.html` from `packaging/repo-pages/` into `/apt/`, `/rpm/`,
`/eclipse/` and `/eclipse/updates/`. No client reads those (apt fetches
`dists/`, dnf `repodata/`, p2 the jars), but every listing and document
points at the bare URL, which used to 404 while the files next to it
resolved fine.

The PWA dist is laid out by `crates/web/index.html`: `copy-file` puts the
manifest/sw/icon at the dist root (a `copy-dir` would bury them in
`dist/public/` and break installability), and `public_url = "./"` in
`Trunk.toml` keeps every asset reference relative so the app works from any
mount point. `public/sw.js` is network-first for navigations (so redeploys
reach users) and runtime-caches assets for offline use; bump its `CACHE`
constant when the strategy changes.

The PWA is dark-only and shares the marketing site's design tokens
(2026 redesign: `--bg #141416`, `--panel #1d1f22`, `--accent #2dd4bf`,
`--muted #9a9ba2`, the same border-strong, focus, and curve palette
contrast numbers): see `docs/research/modern-ui-accessibility.md` and the
contrast comments in `crates/web/index.html`.

The user guide (ADR-0018) has one source: `site/guide/<lang>.md`. The
website pages, the web/desktop overlay, and the TUI pager all render
those files; nothing compiles them in, the apps fetch or read the
markdown when the user opens the guide (ADR-0053), so a guide edit
reaches the website on the next pages build and the apps on the next
one too, without a code change.

The app layout is ADR-0016: a fixed-viewport scientific calculator,
input, answer panel, scrollable history, and a five-tab keypad covering
every function the language supports, with the graph in a fixed pane
beside the calculator on desktop (≥880px) and one horizontal swipe away
on mobile (scroll-snap panes plus pane-switch buttons). ADR-0017 adds a
menu bar (File/Edit/Settings) above the panes, three themes (light,
dark, night, token sets selected by a `data-theme` attribute, with the
same recorded-contrast discipline as the base palette), and file
open/save; the TUI mirrors all of it (F9 menu bar, side-by-side graph
from 72 columns, OSC 52 clipboard). ADR-0033 fits the whole TUI to a
standard 80×24 terminal: the keypad is always on screen (Tab focuses
it), the bottom hint strip wraps to two rows so the full key guide is
visible, and the Settings menu marks its Theme, Language, and 3D View
sections with labeled rules. ADR-0034 adds the pointer: menus, history
picks, keypad clicks, and graph drags (2D pan / 3D orbit), wheel zoom,
and double-click reset.

The landing page links to release assets via
`https://github.com/upyesp/epher/releases/latest/download/<asset>` so download
links never need a version number.

## Landing page design

- **i18n**: eight locales (`en`, `zh-CN`, `hi`, `es`, `fr`, `ar`, `de`, `pt`). Detection,
  stored preference, and English fallback mirror the `Localizer` in
  `crates/i18n`; the static page reimplements the ~15-line negotiation in
  `site/app.js` (there is no wasm on the landing page). `lang`/`dir` (RTL for
  Arabic) follow the active locale (WCAG 3.1.1).
- **Themes**: light/dark via `[data-theme]`; defaults to
  `prefers-color-scheme`, toggle persists to `localStorage` (`epher-theme`).
  An inline script in `<head>` applies both theme and stored language before
  first paint, no flash.
- **Catalogs**: the per-language string catalogs live in
  `site/i18n/<lang>.js` (plain scripts defining `window.EPHER_I18N`),
  loaded before `app.js` on the landing, examples, and Privacy pages.
  `app.js` holds no strings of its own; English is the fallback for any
  key a catalog has not translated yet, so a language file may lag behind
  `en.js` harmlessly.
- **Design (2026 redesign)**: teal accent (the amber read like every other
  developer site), fluid type via `clamp()`, sticky translucent header,
  feature grid, and a disclosure (hamburger) nav below 880px, WAI-ARIA
  APG pattern: `aria-expanded` on the button, `hidden` on the nav while
  collapsed (out of the tab order), Escape closes and restores focus, a
  click outside closes, and a `<noscript>` style shows the links stacked
  when JavaScript is off. The research behind the design decisions is in
  `docs/research/modern-ui-accessibility.md`.
- **Navigation**: the header row is `App`, a **Docs** disclosure button
  (User guide, Examples, Scripts), Privacy, Source code; the footer Site
  column lists the same pages flat. The Docs disclosure follows the same
  APG pattern as the hamburger nav: `aria-expanded`, `hidden` panel,
  Escape and outside clicks close it, and the `<noscript>` style shows
  its links stacked.
- **Pages**: `/` (landing: hero, features, downloads), `/privacy.html`,
  `/examples.html`, `/scripts.html`, `/ide.html`, the same
  header/footer chrome, content strings under `privacy-*` / `ex-*` /
  `scripts-*` / `ide-*` keys. The
  guide pages share the header chrome via `scripts/build-guide.mjs`
  (labels in its `CHROME` map) with the same disclosure-nav script
  inlined.
- **Examples page** (ADR-0036): one static page, generated by
  `scripts/build-examples.mjs` from the index.html chrome. The epher code
  blocks are never localized (ADR-0007) and ship identical in every
  language; the captions and section prose are `ex-*` catalog keys. The
  copy buttons reuse the guide's `.example`/`.copy-btn` pattern from
  `guide.css`, with the copy script inlined and its labels read from the
  active catalog. Run `npm run build:examples` to regenerate.
- **Scripts page**: the repository of example scripts (`epher scripts/`,
  its README is the format standard) becomes a browsable page.
  `scripts/build-scripts.mjs` walks the folder tree (field -> area ->
  script), writes `site/scripts-data.json` (gitignored; generated in CI
  from the committed scripts) and regenerates `site/scripts.html` from
  the index.html chrome. `site/scripts.js` (committed) fetches the JSON
  and renders the folder browser: breadcrumb drill-down, a search box
  over names, titles and content, and a view for every script. Every
  script row carries a copy button with the ubiquitous copy icon (two
  overlapping sheets, sized to the surrounding font); on the view page
  the copy button sits left of the file name. Run `npm run
  build:scripts` to regenerate.
- **Hero figure**: the landing hero is an accessible inline SVG graph
  of y = x² − 5x − 6 (ADR-0101, ticket #377) — the same quadratic the
  terminal card's second command solves. The figure styles itself from
  the theme's CSS custom properties, so it recolors per theme (light
  and dark) with no bitmap; it carries `role="img"` with a localized
  `<title>` (the accessible name) and `<desc>`, and a localized visible
  caption (`hero-figure-title`, `hero-figure-desc`, `hero-figure-caption`
  in the site i18n catalogs), with the static English markup as the
  no-JS fallback. The real composite capture (`site/img/hero.png`,
  ADR-0083) remains the `og:image`/`twitter:image` for link previews.
  The terminal card stages copy-pasteable example commands
  (ADR-0032); the header nav (landing, privacy, guide pages) carries an
  App link to `/pwa/` in all eight locales.
- **Icon**: the epher mark is the monogram "e" (from the epher.svg artwork)
  on a rounded tile. Three variants live in `site/` and `crates/web/public/`:
  `icon.svg` (dark tile, white glyph, the default, the favicon, and the
  desktop/app-icon source), `icon-light.svg` (light tile, dark glyph, used
  in the dark theme), and `icon-plain.svg` (transparent, white glyph). The
  header brand icon swaps per theme (CSS `content:url` in `styles.css` plus
  a JS `src` sync for engines without img-content support); the favicon is
  always `icon.svg`. Desktop icons (`crates/tauri-app/src-tauri/icons/`) are
  regenerated with `cargo tauri icon site/icon.svg`.
- **Accessibility**: WCAG 2.2 AA: see `docs/accessibility.md`. Contrast
  values for both themes are recorded in `site/styles.css`; keep them in
  spec when editing colors.
- The English text in `index.html`, and `privacy.html` is the
  noscript fallback; `app.js` swaps in the other locales.

### Adding a string

1. Add the English text in the page with `data-i18n="key"` (or
   `data-i18n-aria` for aria-labels).
2. Add the key to `site/i18n/en.js` and to the seven other catalogs in
   `site/i18n/` (English fallback covers the gap until they land).
3. Keep the `docs/accessibility.md` checklist in mind (labels, language).

## Language reference

`site/reference.md` is the formal definition of the epher language:
lexical rules, grammar, types, every operator and statement, all
built-in constants and functions with their signatures, the unit
table, display rules, error classes, and limits. It is English-only by
design; it is the specification, while the localized user guide
teaches; the site's Docs menus list it last on every page. The build
(`npm run build:reference`, run by `site-build.yml` alongside the
other site builders) renders it through the same pipeline as the
guide (shared highlighting, table wrapping, TOC, themes).

Two rules keep it honest:

- **Generated tables, hand-written prose.** The constant values and
  the function/constant name lists were extracted from `epher-core`'s
  dispatch and catalog; the surrounding prose explains them. When you
  add or change a builtin, update `site/reference.md` in the same
  commit.
- **A drift-guard test.** `crates/core/tests/reference.rs` fails the
  build if any callable or constant name is missing from the page, so
  the reference cannot silently fall behind the engine.

## User guide

`site/guide/<lang>.md` holds the user guide in each of the eight languages
(the master is `en.md`; translate it and keep the examples identical). The
`pages` workflow converts them to HTML with
`scripts/build-guide.mjs` (marked + a small template; heading ids, table of
contents, RTL, themes, and the WCAG patterns come from the shared
`styles.css`/`guide.css`). Output goes to `site/guide/<lang>/index.html`,
which is gitignored and generated in CI: run `npm run build:guide`
locally to preview. The landing page links to `guide/<lang>/` and the link
follows the visitor's active language. The in-app guide (web overlay and
TUI pager, ADR-0018) opens with a table of contents of the top-level
chapters: the web overlay's ToC buttons scroll the dialog body, the TUI
pins the chapter list above the content and jumps on click or number key.

The chapters: 1 the language; 2 the web app; 3 the desktop app; 4 the
command line; 5 the terminal UI; 6 the editor and notes, where the language
runs in an editor Extension or an Obsidian note (ADR-0066 to 0069, 0088,
0100); 7 data and privacy. The guide teaches the concepts and the common
path through chapter 6 and keeps one home per fact: the per-editor install
steps and the `epher-lsp` commands live on `ide.html` alone, in all eight
languages, and the guide points there.

Every `epher` block followed by a `text` block is a transcript that
`scripts/check-guide.mjs --strict` runs through the CLI; write a new example
by running the engine and pasting what it answers, never by hand.

Fenced code blocks have three kinds (keep the examples identical across
translations, and add new ones in the same order so the kinds stay aligned):

- ` ```epher ` / ` ```sh `, what the reader types: rendered as a code block
  with lightweight epher syntax highlighting and a copy-to-clipboard button
  (labels localized in `CHROME` in `build-guide.mjs`)
- ` ```text `, what epher answers, REPL/TUI transcripts, URLs, paths: the
  plain box
- ` ````markdown ` (four backticks), a markdown note that contains an epher
  code block: the plain box again, with the inner three-backtick fence shown
  verbatim. Three parsers read the guide and all follow the same rule, a
  fence closes only on a run of backticks at least as long as the one that
  opened it: `marked` on the website, `crates/guide` in the apps, and
  `scripts/check-guide.mjs`, which therefore reads such a block as one unit
  and never checks its inner fence as a transcript. The note examples in
  guide section 6.5 are the users of this kind.

The web app's graphing (ADR-0014/0015) is documented in guide section 2.4:
curves, points of interest, sliders with play/pause animation, 3D surfaces
(`graph3d`), and export.

Adding a guide language: add `<lang>.md`, add chrome strings in
`build-guide.mjs`, add the landing page strings in `site/app.js`, and add
the option to the `lang-select` in `site/index.html`.

## Releases

Public releases are the last act of a promotion (ADR-0062); nothing
publishes from a bare tag push anymore:

1. Work accumulates on `staging`; every push rebuilds the preview site
   (`preview.yml`).
2. When a batch is ready to test, run the **staging build** workflow
   (Actions → staging build → Run workflow): ~45 minutes later a hidden
   draft release holds the installers for every platform. Test them.
3. The go-ahead: merge the `staging → main` pull request, then run the
   **release** workflow (Actions → release → Run workflow, version
   `0.3.1`). It verifies the train, builds every installer, and cuts
   the version tag itself (ADR-0073); a hand-pushed tag publishes
   nothing.

The macOS Apple-silicon floor runs beside the Linux and Windows legs
in both the staging build and the release (ADR-0082): every platform
ships from one trigger, and the release tag waits for arm64 to pass.

The draft is replaced by the real release; the apt/dnf repositories and
the store bumps follow as before.

One download per platform (ADR-0011): every installer carries the unified
`epher` executable, one-shot CLI, REPL (`epher repl`), piped
scripts (`epher -`), TUI (`epher tui`), and the desktop GUI (bare `epher` /
`epher gui`). The command surface follows [clig.dev](https://clig.dev/)
(ADR-0013): examples-first `-h`, full `--help`, `epher help` pages the
manual (`man epher` where installed), errors on stderr, exit codes 0/1/2.
Graphing (ADR-0014) is the shared engine's other half: the TUI and the
GUI/PWA plot multiple curves (Cartesian, parametric, polar, and shaded
regions) with trace, points-of-interest analysis, sliders for constants,
SVG export, and `table` commands; the one-shot CLI stays a pure
expression evaluator.
Windows installs two subsystem builds of the same program
(console `epher.exe` on PATH; GUI-subsystem `epher-gui.exe` as the
double-click target, no console flash); macOS and Linux install the one
binary, with the `.app` bundle and the `Terminal=false` desktop entry
deciding GUI vs terminal. The old per-frontend archives (v0.1.x–v0.2.x)
are gone.

Stable asset names (the landing page depends on them):

```
epher-windows-x86_64.exe
epher-macos-aarch64.dmg
epher-linux-x86_64.{deb,rpm,AppImage,flatpak}
```

macOS is Apple Silicon only (ADR-0025); the Intel build and its
download link were removed in v0.4.13. The release workflow smoke-tests
the unified CLI on the macOS and Linux jobs before packaging.

- Windows: NSIS installer; `installerHooks` (`nsis-hooks.nsh`) adds the
  install dir to the user PATH so `epher` works from any terminal. The
  installer template is vendored and themed (`nsis/installer.nsi`,
  light MUI2 color defines + epher header/sidebar bitmaps, ADR-0028;
  earlier releases tried a dark theme (ADR-0025) but MUI2 cannot darken
  custom pages or classic controls, so the wizard mixed dark and light
  pages, the whole theme now uses the official MUI2 mechanism in
  classic light colors; the header bitmap puts the epher logo in the
  top-left corner of every page, MUI2's default header layout, and
  the welcome/finish sidebar carries a larger mark; the uninstaller
  shares the header bitmap; the per-control repaint that locked the
  destination page was removed in ADR-0026, and ADR-0027/0028 pin the
  finish-page checkbox labels via `SetSysColors(COLOR_BTNTEXT)`, a
  single system call with no window procs touched), and the
  uninstaller's "delete app data" checkbox starts checked and removes
  `%USERPROFILE%\.epher`. `makensis nsis-check.nsi` and `makensis
  nsis-theme-check.nsi` compile-verify the hook and theme additions
  (locally and as a dedicated job in the release workflow); the full
  rendered template compiles in the Windows bundling job.
- macOS: unsigned dmg; the app's "Install the epher command" button
  symlinks `/usr/local/bin/epher` (osascript fallback for admin rights).
- Linux: deb/rpm install `epher` into `/usr/bin` and the man page into
  `/usr/share/man/man1/epher.1` (generated by
  `cargo run -p epher-cli --example gen-man`, from packaging/man/epher.1);
  their postrm removes every user's `~/.epher` on uninstall (ADR-0025,
  upgrades untouched); the AppImage covers Arch
  and every other distro. The Linux leg builds on ubuntu-22.04 (glibc
  2.35) so the binary runs on Debian 12 and Ubuntu 22.04 or newer.
  `tauri.linux.conf.json` (and its macOS twin) set the window
  `backgroundColor` so launches never flash white, kept out of the
  base config because it broke WebView2 painting on Windows.

File → Save script pre-fills `epher-script.epher` in every frontend
(TUI prompt, desktop dialog, PWA download), the one extension an epher
script carries (ADR-0027 amendment); the name is an editable
suggestion, no extension filter is applied (ADR-0027), and the desktop
dialog runs off the main thread so the window stays live while it is
open. History has no file items anywhere: the share icon moves entries
between devices (ADR-0027 amendment).

macOS and Windows builds are unsigned. If the landing page's download
links need to change (e.g. a new platform), change the names here and in
`site/index.html` together.

## First-time setup (already done for this repo)

1. Enable Pages with the workflow source:
   `gh api repos/upyesp/epher/pages -f build_type=workflow`
2. Set the custom domain (DNS: apex A records to GitHub's Pages IPs,
   `www` CNAME to `upyesp.github.io`):
   `gh api repos/upyesp/epher/pages -X PUT -f cname=epher.org`
3. Re-enable "Enforce HTTPS" once the certificate state is `approved`
   (the setting resets when a domain is added).
4. Push `main`; the `pages` workflow builds and deploys. (Under the
staged model, main moves only by promoting a staging→main pull request:
see "Releases" above and ADR-0062.)
If the repository ever gets recreated, redo steps 1–3; the custom domain
is repo Pages settings, not stored in the repo (no `CNAME` file is needed
with the workflow deploy).

### Preview Pages repo (upyesp/epher-preview)

The preview site (ADR-0062) is a second Pages repo the `preview`
workflow force-pushes to (`gh-pages` branch). Deployment is
Actions-based: the pushed tree carries `.github/workflows/deploy.yml`,
written by the preview workflow itself, and that workflow serves the
tree with `actions/deploy-pages` (the legacy "deploy from a branch"
builder errored on every push from 2026-11-07 and is being retired by
GitHub; the preview workflow's wait step polls the deploy run and fails
loudly, where the old builder poll fell through and reported green).
To recreate the preview repo:

1. Create the repo, then set Pages to build with Actions:
   `gh api repos/upyesp/epher-preview/pages -X PUT -f build_type=workflow`
2. Generate a deploy key and add the public half with write access:
   `gh api repos/upyesp/epher-preview/keys -f title=preview-push -f read_only=false -f key="$(cat key.pub)"`
3. Store the private half as the `EPHER_PREVIEW_KEY` secret on the main
   repo (Actions → secrets):
   `gh secret set EPHER_PREVIEW_KEY --repo upyesp/epher < key`
4. Push the `staging` branch; the preview workflow builds, force-pushes
   the tree, and the repo's own `deploy preview site` workflow deploys
   it. If that deploy fails, the preview workflow fails with it.
If the preview repo is deleted, the `preview` workflow fails loudly at
the push step (missing secret or unknown repo), never silently.
