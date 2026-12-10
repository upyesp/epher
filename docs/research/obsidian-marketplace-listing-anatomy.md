# What the most-installed Obsidian plugins actually put on their marketplace listings

Research of 2026-12-09, in preparation for writing the listing for the epher
Obsidian plugin (`upyesp/obsidian-epher`: renders and evaluates `epher` fenced
code blocks, wasm engine inlined in `main.js`, MIT, released 0.9.33). The
companion note `obsidian-plugin-feasibility.md` [1] already establishes how a
repository becomes a listing (submission form, automated review, scorecard),
what the listing page renders structurally, and the prior art for shipping a
wasm engine; this note does not repeat any of that. It measures the *content*
of the slots that note identifies: which plugins sit at the top of the
marketplace, what their READMEs contain and in what order, how they word their
manifest descriptions, and which official rules shape those choices. The
deliverable is observations and structure only; the epher listing itself is
drafted elsewhere, later.

## Goal

Establish, with per-plugin evidence, the anatomy of a top Obsidian community
listing: a defensible top-15 by downloads; the common README structure
(section order, media, funding, license, naming); the manifest description
style and its lengths; the official rules that bear on each of those choices;
and the outliers worth learning from, including the minimal listings, which
are as informative as the thorough ones.

## Method

Everything below was fetched directly with curl on 2026-12-09. Raw file
fetches go through `raw.githubusercontent.com` (not rate-limited); GitHub API
calls were budgeted to 20 unauthenticated requests. One browser-UA request was
made to a public listing page. No web search was used; every claim traces to a
response body read during this session.

- **Download counts.** The first-party marketplace stats file
  `community-plugin-stats.json` was fetched twice: from the official origin
  `https://community.obsidian.md/assets/community-plugin-stats.json` (HTTP
  200, 2,286,163 bytes) and from the mirror committed into
  `obsidianmd/obsidian-releases` (3,314,782 bytes, pretty-printed) [2][3].
  The mirror's own workflow file `plugin-stat.yml` was fetched and shows the
  mirror pulls the origin URL daily on a cron, validates it (every entry must
  be an object with numeric `downloads`/`updated`), and commits with a
  retention floor of 95% of entries [4]. Ranking was computed from the mirror
  file joined with the registry `community-plugins.json` (11,448 entries, 3.6
  MB, fields `id`/`name`/`author`/`description`/`repo` only; no download
  counts) [5]. The two stats copies agreed within hours of drift (one sampled
  plugin differed by 6 downloads).
- **The official stats page.** `https://obsidian.md/stats` returned HTTP 404
  on the day of research [6]. `https://community.obsidian.md/stats` returned
  200; it is a client-rendered Next.js app; the initial HTML carries no
  plugin data, and none of the eleven JS chunks it loads nor an `RSC: 1`
  flight request exposes a data endpoint (four guessed `/api/*` paths returned
  HTML shells, not JSON) [7]. The page's underlying data is therefore
  established via the stats file above, which is the same first-party asset.
- **Third-party cross-check.** `https://www.obsidianstats.com/most-downloaded`
  (Moritz Jung's collector) was fetched (HTTP 200, 761,445 bytes, 110,109 for
  the home page): its plugin order and its download numbers match the
  first-party file exactly (Excalidraw 9,308,390; Templater 6,365,735; Tasks
  4,751,286; Calendar 3,339,153; Kanban 2,882,955) [8]. It also exposes
  per-plugin age ("6 years ago" for the 2020-era plugins, "5 months ago" for
  Claudian and TaskNotes).
- **Per-plugin release contents.** For each of the top 15 repositories,
  `GET /repos/<owner>/<repo>/releases/latest` (15 unauthenticated calls) gave
  the latest release tag, its asset list, and per-asset download counts [9].
  Two repositories had been transferred (Style Settings, Kanban to the
  `obsidian-community` org) and needed redirect-following. For three plugins
  the full release history was fetched with `?per_page=100` to make a
  cumulative cross-check [10][11][12]. Caveat recorded below: `/releases/latest`
  covers only the newest release, and for Calendar that is a beta that has
  never been the marketplace version.
- **README and manifest contents.** For each of the 15 plugins,
  `manifest.json` and `README.md` were fetched from
  `raw.githubusercontent.com/<repo>/<default branch>/` (master or main; both
  tried per repo) [13]. Analysis was scripted (python3, saved locally): all
  headings in document order with fenced code blocks excluded (a naive scan
  misreads `#` shell comments in Tasks' and Claudian's code fences as
  headings); images counted from both Markdown `![]()` syntax and HTML
  `<img>` tags (QuickAdd's hero and Excalidraw's 49-image feature tables are
  invisible to a Markdown-only scan); badges separated from content images by
  URL shape (shields.io, CI badges, star-history); funding domains matched
  against buymeacoffee/ko-fi/patreon/paypal/opencollective/sponsors.
- **Official rules.** The developer docs are a client-rendered Publish site;
  the raw Markdown was fetched from its publish cache for eight pages
  (submission requirements, developer policies, manifest reference, manage
  entry, submit your plugin, plugin guidelines, set up and claim, directory
  FAQ) [14]-[21], and the matching help page for the listing anatomy from the
  help site's own cache [22]. Canonical `docs.obsidian.md` URLs are cited for
  readers. The directory FAQ was checked for icon and category guidance and
  contains none (negative finding) [21].
- **One live listing.** `https://community.obsidian.md/plugins/dataview` was
  fetched with a browser UA (HTTP 200, 662,340 bytes; server-rendered) to
  confirm firsthand what a listing page shows and where each value comes from
  [23].

## 1. Popularity: the top 15 and where the numbers come from

The marketplace's own download counts are published as a first-party JSON
asset and mirrored daily into the official `obsidianmd/obsidian-releases`
repository [2][3][4]. The registry carries no counts; the stats file is the
only first-party per-plugin number, keyed by plugin id with a total and a
per-version breakdown (11,427 entries on the day of research) [2][5].

Top 15 by total downloads, fetched 2026-12-09 [2][5]:

| # | Plugin (manifest name) | id | Downloads | Repo | Age |
| --: | --- | --- | ---: | --- | --- |
| 1 | Excalidraw | `obsidian-excalidraw-plugin` | 9,308,390 | `zsviczian/obsidian-excalidraw-plugin` | 6 yrs |
| 2 | Templater | `templater-obsidian` | 6,365,735 | `silentvoid13/Templater` | 6 yrs |
| 3 | Dataview | `dataview` | 5,467,564 | `blacksmithgu/obsidian-dataview` | 6 yrs |
| 4 | Tasks | `obsidian-tasks-plugin` | 4,751,286 | `obsidian-tasks-group/obsidian-tasks` | 6 yrs |
| 5 | Copilot | `copilot` | 4,349,829 | `logancyang/obsidian-copilot` | 4 yrs |
| 6 | Git | `obsidian-git` | 3,588,184 | `vinzent03/obsidian-git` | 6 yrs |
| 7 | Advanced Tables | `table-editor-obsidian` | 3,440,227 | `tgrosinger/advanced-tables-obsidian` | 6 yrs |
| 8 | Calendar | `calendar` | 3,339,153 | `liamcain/obsidian-calendar-plugin` | 6 yrs |
| 9 | TaskNotes | `tasknotes` | 2,963,750 | `callumalpass/tasknotes` | 5 mo |
| 10 | Claudian | `realclaudian` | 2,941,748 | `yishentu/claudian` | 5 mo |
| 11 | Style Settings | `obsidian-style-settings` | 2,910,601 | `obsidian-community/obsidian-style-settings` | 6 yrs |
| 12 | Kanban | `obsidian-kanban` | 2,882,955 | `obsidian-community/obsidian-kanban` | 6 yrs |
| 13 | Remotely Save | `remotely-save` | 2,431,489 | `remotely-save/remotely-save` | 5 yrs |
| 14 | QuickAdd | `quickadd` | 2,420,537 | `chhoumann/quickadd` | 5 yrs |
| 15 | Iconize | `obsidian-icon-folder` | 2,337,167 | `florianwoelki/obsidian-iconize` | 5 yrs |

Ages are from obsidianstats.com [8]. Positions 16–17 (Editing Toolbar
2,289,384; Omnisearch 2,205,628) sit just below the cut [2].

Cross-checks, and what each establishes:

- **The third-party collector is faithful.** obsidianstats.com's
  `/most-downloaded` returns the identical top order and identical counts to
  the first-party file, so where it adds data the first-party file lacks (age
  categories), it can be cited as a faithful republisher, not a source of
  truth [8].
- **Marketplace downloads ≈ cumulative GitHub release-asset downloads.**
  Summing `main.js` download counts over each repository's release history
  gives Templater 5,600,545 vs 6,365,735 marketplace (88%), Advanced Tables
  3,306,346 vs 3,440,227 (96%), Dataview 5,372,782 vs 5,467,564 (98%) [9]-[12].
  The installer fetches assets from the GitHub release [1], so the two
  counters measure nearly the same events; the marketplace number is the
  larger and the authoritative one.
- **GitHub "latest release" is not the marketplace version.** Calendar's
  `/releases/latest` is `2.0.0-beta.2` while its marketplace `version` is
  1.5.10 [9][13]: authors run prereleases on GitHub ahead of the directory.
  This is why the stats file, not release tags, is the ranking source, and why
  per-plugin claims in §3 pin the default branch rather than a release.

Two observations about the top of the chart itself. First, it is old: twelve
of the fifteen are five or six years old, i.e. listings that accumulated
installs across the whole life of the directory [8]. Second, the AI-era
entrants (Copilot 4 years; TaskNotes and Claudian 5 months) reach millions of
downloads in months, so a new listing with a sharp pitch is not structurally
capped by the old guard [8]. The official `obsidian.md/stats` URL now 404s;
the stats page lives at `community.obsidian.md/stats` and renders client-side
with no discoverable data endpoint [6][7].

## 2. What the listing page shows (verified, briefly)

The feasibility note [1] already documents the listing layout from the help
docs; the live Dataview page confirms it firsthand and adds one fact that
matters for writing a listing [22][23]. The Overview tab begins not with the
README but with **two directory-side description fields**: a one-line short
description under the plugin name, then a long description paragraph, and only
then the README excerpt. On Dataview these diverge from the manifest: the
listing shows "Run advanced queries over your vault." while the manifest
`description` at HEAD reads "Complex data views for the data-obsessed."; the
"Edit listing" form (icon, short and long description, categories, payment
type, screenshots) maintains fields the manifest never touches [17][23].
The sidebar shows Created/Updated dates, release count (Dataview: 138),
Downloads, "Compatible with Obsidian 0.13.11+" (from `minAppVersion`),
Platforms "Desktop, Mobile" (from `isDesktopOnly: false`), License "MIT" (from
the repo's LICENSE), and a Payments section for non-Free entries [23]. The
help docs add that the health score's hygiene component checks whether a
README, license, **contributing guide**, and description are present [22].

So a listing is fed from three places: the repo root (`README.md` excerpt,
`LICENSE`, `manifest.json`), the release assets, and directory-side fields
edited in a web form [14][17][18][23].

## 3. README anatomy of the top 15

### Per-plugin evidence table

All values measured on 2026-12-09 from each repo's default branch [13];
downloads from [2]. "desc" = manifest description length in characters.

| Plugin | README bytes | README lines | desc | Images (content) | GIFs | Badges | Funding in manifest | Mobile mentioned | License heading |
| --- | ---: | ---: | ---: | --- | ---: | ---: | --- | --- | --- |
| Excalidraw | 38,488 | 387 | 86 | 49 (49) | 0 | 0 | ko-fi URL | Y | N |
| Templater | 3,642 | 60 | 64 | 5 (1) | 0 | 4 | object, 4 links | N | Y |
| Dataview | 7,828 | 217 | 41 | 6 (4) | 1¹ | 0 | none | N | N |
| Tasks | 5,166 | 122 | 122 | 4 (4) | 0 | 0 | sponsors URL | N | N |
| Copilot | 12,046 | 161 | 150 | 6 (3) | 0 | 2 | object, 2 links | Y | N |
| Git | 9,531 | 157 | 80 | 7 (6) | 0 | 0 | ko-fi URL | Y | N |
| Advanced Tables | 3,478 | 78 | 66 | 5 (2) | 2 | 2 | object, 3 links | Y | N |
| Calendar | 12,128 | 202 | 33 | 7 (5) | 0 | 1 | BMC URL | N | N |
| TaskNotes | 7,937 | 136 | 81 | 8 (8) | 0 | 0 | none | N | Y |
| Claudian | 11,478 | 177 | 230 | 9 (3) | 0 | 6 | none | N | Y |
| Style Settings | 14,360 | 602 | 71 | 1 (1) | 0 | 0 | none | N | N |
| Kanban | 888 | 18 | 49 | 2 (2) | 0 | 0 | none | N | N |
| Remotely Save | 15,882 | 221 | 109 | 6 (0) | 0 | 6 | own product URL | Y | N |
| QuickAdd | 5,330 | 61 | 47 | 2 (2) | 1 | 0 | BMC URL | Y | Y |
| Iconize | 2,388 | 52 | 81 | 1 (1) | 0 | 0 | none | N | N |

¹ Dataview's only GIF is a PayPal donate-button image, not a demo. The
"Images (content)" column excludes badges and funding buttons (Buy Me a
Coffee, PayPal, Ko-fi); it is screenshots, banners, logos and demo media only.

Where the images live: 9 of 15 keep at least one content image at a relative
repo path (Templater `./imgs/`, Dataview `docs/docs/assets/`, Copilot
`./images/`, Git `images/`, Calendar `./images/`, Claudian `assets/`, QuickAdd
`assets/`, Iconize `./docs/`, TaskNotes' inline logo) [13]. Tasks, TaskNotes
(for its hero screenshots), Advanced Tables, Style Settings and Kanban point
at absolute `raw.githubusercontent.com` or `github.com/blob` URLs instead;
Excalidraw mixes GitHub user-attachment uploads (3) with repo `images/` URLs
[13]. The README excerpt rewrites relative links and images to resolve against the
repository, which is why either style renders on the listing [14].

### The common structure

Ranking the 15 by their heading sequences [13], a typical listing README is:

1. **H1 with the plugin name**: 14 of 15 have exactly one H1 (QuickAdd opens
   with a centered banner image and has no H1 at all). Eight H1s add
   "Obsidian" or "for Obsidian" ("Templater Plugin for Obsidian", "Obsidian
   Dataview", "Obsidian Tasks", "Copilot for Obsidian", "Git Plugin for
   Obsidian", "Advanced Tables for Obsidian", "Obsidian Style Settings
   Plugin", "Obsidian Kanban Plugin") while zero manifest names do; the name
   policy bans "Obsidian" and "Plugin" in `name` only; the README is not
   checked [13][16][14].
2. **An opening paragraph of one to three sentences** stating what the plugin
   does, then a **media block**. QuickAdd and Copilot place a centered banner
   (`<p align="center">` with `<img width=…>`) above everything; Templater
   places its logo; TaskNotes inlines a 32px logo into the H1 itself; Tasks
   centers its H1 with HTML (`<h1 align="center">`) [13]. Two plugins wear a
   *live downloads badge* whose shield reads the first-party stats file
   itself (`img.shields.io/badge/dynamic/json?…url=…community-plugin-stats.json`):
   Copilot and Claudian [13][2].
3. **Features or screenshots early.** Git: Documentation → Key Features → UI
   Previews (one screenshot subsection per view) [13]. Tasks: Screenshots →
   Installation → Getting Started [13]. Advanced Tables: Demo (a GIF) → How
   to use [13]. Excalidraw: a Features section with eleven per-feature
   subsections (Settings, LaTeX, Script Engine, …), several with embedded
   media [13].
4. **Usage/how-to.** Dataview's Examples section is its second heading and
   consists entirely of fenced `dataview` blocks shown as *static code*;
   a README cannot execute fences, so even the category's dominant plugin
   demonstrates queries as unrendered code [13]. Calendar: Usage → Features →
   Settings → Customization [13]. Remotely Save: Features → per-service
   subsections under Usage [13].
5. **Optional trailing sections**, in rough order of frequency across the 15:
   funding/support (10 of 15 mention a funding service somewhere in the
   README; typical headings "Support", "Say Thanks", "Donations", "Pricing",
   "Sponsorship") [13]; contributing/development (6 of 15) [13]; a `## License`
   heading (4 of 15: Templater, TaskNotes, Claudian, QuickAdd) [13]; FAQ (2 of
   15: Calendar with 8 questions, Copilot) [13]; mobile/compatibility (6 of 15
   mention mobile at all; Git has a dedicated "Mobile Support (Experimental)"
   section with limitation subsections, Advanced Tables an "Obsidian Mobile"
   section) [13]; privacy/disclosure statements (4 of 15: Excalidraw
   "Disclaimer / Disclosure", Copilot "Paid Plan Disclosure", Claudian
   "Privacy & Data Use", Remotely Save "Disclaimer" + "!!!Caution!!!") [13];
   translations (3 of 15: Excalidraw, TaskNotes "Language support", Style
   Settings "Localization Support") [13].

Quantified across the set:

- **README length**: median 7,937 bytes / 157 lines; range 888 bytes (Kanban)
  to 38,488 bytes (Excalidraw) [13].
- **Explicit installation instructions are the exception**: 5 of 15 (Tasks,
  Advanced Tables, Calendar, Claudian, Remotely Save) have an installation
  heading; the rest omit it because the marketplace installs in-app [13][14].
  Advanced Tables' is the cautionary example: it still walks users through
  "Safe mode", UI that no longer exists; installation steps rot, and most
  top plugins avoid carrying them [13].
- **Demo GIFs are rare**: only Advanced Tables (2 GIFs: basic functionality,
  formulas) and QuickAdd (1 hero GIF) embed real animated demos; Dataview's
  lone GIF is a donate button [13]. Screenshots, not GIFs, are the norm.
- **Badges are a minority style**: 6 of 15 carry any badge row (Remotely Save
  6: stars, CI, a `downloads-pre` shield counting `main.js` downloads,
  star-history; Claudian 6; Templater 4 (all four are sponsor badges);
  Copilot 2; Advanced Tables 2; Calendar 1) [13].
- **Settings documentation inside the README is rare**: Calendar has a
  `## Settings`; Style Settings' entire README is reference documentation for
  its CSS-variable heading types; the other 13 leave settings to the plugin's
  settings tab [13].
- **Funding**: 9 of 15 set `fundingUrl` in the manifest (6 a plain URL string:
  Excalidraw ko-fi, Tasks GitHub Sponsors, Git ko-fi, Calendar Buy Me a
  Coffee, QuickAdd Buy Me a Coffee, Remotely Save its own product site
  remotelysave.com; 3 an object of labelled links: Templater 4 entries
  splitting creator and maintainer across Sponsors/Ko-fi/PayPal, Copilot 2,
  Advanced Tables 3) [13][16]. Remotely Save's fundingUrl pointing at its own
  paid-product site is the "Optional payment" pattern in the wild [13][22].
- **Repository naming**: 13 of 15 repo names contain "obsidian" as a prefix
  or suffix (exceptions: `tasknotes`, `claudian`, both 2026-era) [13]. Plugin
  `id`s are lowercase-hyphen but independent of the repo name, and survive
  renames (Iconize's id is still `obsidian-icon-folder` after its repo became
  `obsidian-iconize`; Style Settings and Kanban moved to the
  `obsidian-community` org without changing ids) [5][13].
- **`isDesktopOnly`**: only Claudian is `true` (it drives local coding agents
  and terminal processes); the other 14 are mobile-capable [13].
- **`minAppVersion`**: 0.9.11–1.13.1. The two newest entrants declare recent
  builds (TaskNotes 1.13.1, Claudian 1.13.0), as do Templater, Git, QuickAdd
  (1.13.0) and Tasks (1.13.1); the oldest still run 2020-era floors (Calendar
  0.9.11, Iconize 0.9.12), consistent with the submission requirements'
  advice to use the current stable build when unsure [13][14].

### Manifest descriptions

The submission requirements cap the description at 250 characters, require a
trailing period, and ask for an action-statement style [14]. The top 15 [13]:

- Lengths: 33 (Calendar) – 230 (Claudian); median 80. Only Claudian
  approaches the cap, spending it on a two-sentence AI pitch.
- 14 of 15 end with a period. Calendar's "Calendar view of your daily notes"
  does not, a 2020-era manifest predating the rule.
- 9 of 15 open with an imperative or action verb ("Track tasks…", "Run AI
  agents…", "Integrate Git…", "Embeds Claude Code…", "Offers controls…",
  "Create markdown-backed Kanban boards…", "Quickly add new pages…", "Add
  icons…", "Sketch Your Mind."); the rest open with a noun or adjective
  phrase ("Complex data views…", "Advanced templating…", "Improved table
  navigation…", "Note-based task management…", "Calendar view…", "Yet another
  unofficial plugin…"). None begins "This is a plugin".
- Several use the two-sentence pattern verb-then-elaboration (Tasks, Copilot,
  Claudian, Excalidraw).

### Release contents

For 12 of 15, the latest release ships exactly the three files the installer
downloads: `main.js`, `manifest.json`, `styles.css` [9][1]. Templater, Tasks
and obsidian-git additionally attach a `.zip` bundle of the same files; extra
assets are permitted and simply ignored by the installer [9][1]. Release asset
download counts on `/releases/latest` are small relative to lifetime
marketplace installs (e.g. Templater's current `main.js`: 196,841) because
they count only the newest release; the cumulative comparison in §1 is the
meaningful one [9].

## 4. The official rules that shape listing content

Quoted or paraphrased from the pages fetched for this note; canonical URLs
cited.

**Description** (Submission requirements for plugins [14]): 250 characters
maximum; must end with a period; no emoji or special characters; "Good
descriptions often start with an action statement such as: 'Translate
selected text into…', 'Generate notes automatically from…'"; avoid opening
with "This is a plugin"; follow the Obsidian style guide, including correct
capitalization of trademarks ("Obsidian", "Markdown", "PDF").

**Name** (Manifest reference [16]): short and descriptive; Basic Latin only,
no punctuation beyond hyphens, plus, parentheses; no emoji; must not be a core
feature name ("Live Preview", "Bases"); must not include "Obsidian" or
variations ("Obsi-", "-sidian"); must be unique; plugins may not contain the
word "Plugin". Plugin names can be changed by editing the manifest; an
invalid new name delists the plugin until fixed.

**`id`** (Manifest reference [16]): lowercase letters and hyphens only, cannot
end with `plugin`, cannot contain `obsidian`.

**`fundingUrl`** (Submission requirements [14] + Manifest reference [16]):
"Only use `fundingUrl` to link to services for financial support… If you
don't accept donations, remove `fundingUrl` from your manifest." Either a
single URL string or an object of labelled URLs.

**Repository root** (Submit your plugin [18]): a `README.md` that "describes
the purpose of the plugin, and how to use it. An excerpt is shown on your
entry's public listing page, with relative links and images … automatically
rewritten to resolve against your repository"; a `LICENSE`; a
`manifest.json`. The directory reads the manifest at the default branch HEAD.

**Licensing** (Developer policies [15]): include a LICENSE file and "clearly
indicate the license of your plugin"; comply with upstream licenses
"including attribution in the README if required"; respect the Obsidian
trademark policy: don't present the plugin as first-party.

**README disclosures** (Developer policies [15]): payment for full access,
account requirement, network use ("Clearly explain which remote services are
used and why they're needed"), access to files outside vaults, static ads in
the plugin's own interface, server-side telemetry (with privacy-policy link),
and closed source are each allowed only "if clearly indicated in your README".

**Screenshots** (Manage your plugin or theme [17]): "Edit listing" updates the
entry's icon, short and long description, categories, payment type, and
screenshots; screenshots may be up to 5 desktop images at 1200×800 and up to
5 mobile images at 900×1600, JPEG/PNG/WebP, 5 MB each.

**Payment labels** (help: Community directory [22]): Free (no payments);
Optional payment ("relies on a paid third-party service, or locks certain
features behind payment, while remaining usable for free"); Paid (only
accessible with payment).

**Health score inputs** (help: Community directory [22]): hygiene is scored on
the presence of a README, license, **contributing guide**, and description;
maintenance on commit and release activity; responsiveness on closed issues
and contributors; adoption on installs and stars.

**Submission form** (Set up and claim [20]): for plugins it asks only for the
GitHub repository URL and the owner; the icon, descriptions, categories,
payment type and screenshots are directory-side fields maintained afterwards
through "Edit listing" [17]. Funding links can also be added at the profile
level, where they "are shown on all of your plugin and theme pages" [20].

**Plugin guidelines** (docs [19]): mostly code-quality review comments, but
two items touch user-facing text (use sentence case in UI, and avoid the
word "settings" in settings headings), which is the house style a README's
usage section should echo [19].

The directory FAQ contains no guidance about the entry icon or categories;
their initial values' provenance is not documented anywhere fetched, only
that they are editable afterwards [17][21]; treat the initial icon/category
source as unverified.

## 5. Outliers and patterns

- **Kanban: the minimal listing.** 888 bytes, 18 lines, no install, no
  usage, no funding: one paragraph, a maintainers-wanted notice, two
  screenshots referenced via `github.com/blob` URLs from 2021, and a link to
  an external Publish documentation site [13]. It still holds 2.9M downloads
  [2][8]. Minimalism does not cap an established plugin; but Kanban is also
  the listing actively looking for maintainers, so its content is not a
  strategy to copy.
- **Templater: delegate everything.** 3.6KB README whose "Documentation"
  section is one link to an external docs site; the README carries a
  JavaScript-execution warning, community resources, alternatives (listing
  QuickAdd, a competitor, by name), and a four-way funding object crediting
  both creator and current maintainer [13]. The lesson: a docs site can
  replace the README body, but the warning, funding and community links stay.
- **Style Settings: README as reference manual.** 602 lines where every H2 is
  a CSS-variable heading type; zero marketing, one screenshot, no funding
  [13]. Works because the plugin's audience reads it as API documentation:
  the opposite extreme from Kanban.
- **Advanced Tables: demo-first, smallest complete listing.** Feature bullets
  → a GIF demo → how-to → mobile → pricing; 3.5KB total [13]. Its install
  section references long-gone UI ("Safe mode"), the cost of carrying
  installation steps at all [13].
- **Copilot: the paid-tier disclosure pattern.** FAQ section, "Plans",
  "Paid Plan Disclosure", "Support the project" with a sponsors roll-call;
  manifest fundingUrl object with two links; zero Markdown-syntax images (a
  banner and screenshots come in as HTML `<img>`) [13].
- **Remotely Save: badge-heavy, product-adjacent.** Six badges including a
  shield that counts `main.js` release downloads; a "PRO (paid) features"
  section; `fundingUrl` pointing at its own product site, the "Optional
  payment" listing shape backed by a real business [13][22].
- **Claudian: the 5-month rocket.** 2.9M downloads in five months with a
  230-character description (the longest in the top 15, and the only
  `isDesktopOnly: true`), corporate sponsor logos (Kimi/BEIKE), Star History
  chart, Architecture and Troubleshooting sections, and a Privacy & Data Use
  section: an AI-agent-era listing anatomy [13][8].
- **Excalidraw: the maximal listing.** 38.5KB, 49 images, a video-walkthrough
  section with a full catalog, per-feature subsections, "Say Thank You" and
  "Friends of Excalidraw" cross-promotion, and (new in 2026) a "Native CLI
  for coding agents" section [13].
- **Dataview and Tasks are the fence-renderer peers.** Both demonstrate
  fences as static code in the README (Dataview's Examples is its second
  heading) and put screenshots in the repo [13]. Neither executes anything on
  the listing page; rendered-output proof has to come from images, which is
  the constraint epher shares.
- **The two 2026 plugins drop the "obsidian" repo prefix** (`tasknotes`,
  `claudian`) while keeping policy-compliant ids and names [5][13]; the
  naming convention is customary, not enforced.

## 6. What this means for the epher listing

Implications only; no copy is drafted here.

1. **Three surfaces, three texts.** Plan a short description (manifest, ≤250
   chars, action-statement, period at the end), a directory-side short + long
   description pair (editable later, can be sharpened once real search traffic
   arrives, as Dataview's divergence shows), and the README [13][14][17][23].
2. **Description budget**: the top-15 median is 80 characters and 9 of 15
   open with an imperative or action verb naming what the plugin does; the
   second sentence is optional and should earn its characters the way Tasks'
   feature-list description does [13][14].
3. **Lead with rendered output.** The one thing a fence evaluator can show
   that a README cannot is the evaluated result; the listing cannot execute
   `epher` fences, so screenshots of Reading view / Live Preview with results
   inline are the entire demo, exactly as Dataview settles for static fence
   text [13]. A hero screenshot at the top (QuickAdd/Copilot pattern) beats a
   features-first wall; a GIF is optional polish (only 2 of 15 have one) [13].
4. **Skip the install tutorial.** One sentence at most; the marketplace does
   the installing, and step-by-step UI instructions rot (Advanced Tables'
   "Safe mode") [13].
5. **One section per feature, media next to the feature** is the Git/Excalidraw
   pattern; for epher the natural sections mirror its actual surface: fence
   syntax, evaluation results, error display, Live Preview behaviour, settings
   [13].
6. **State mobile support explicitly.** `isDesktopOnly: false` puts "Desktop,
   Mobile" in the sidebar automatically; 6 of 15 top plugins also say it in
   prose, and epher's wasm-in-`main.js` architecture is its differentiator
   there [13][22][1].
7. **Hygiene checklist for the repo**: README, LICENSE (MIT, already present),
   description, and a CONTRIBUTING guide; the last is scored by the health
   rating even though only 6 of 15 top plugins have one; adding it is cheap
   points [22][13].
8. **Funding is optional and flexible**: plain URL or labelled object; only
   9 of 15 set it at all. If epher carries no funding, omitting `fundingUrl`
   is the documented-correct choice [14][16][13].
9. **Name and id under the rules**: id lowercase-hyphen, no "obsidian"
   substring, cannot end in "plugin"; name without "Obsidian" or "Plugin";
   every one of the top 15 complies while freely using "Obsidian" in README
   headings, where it is allowed [16][13]. A repo named
   `obsidian-…`/`…-obsidian` is convention (13 of 15) and `upyesp/obsidian-epher`
   already follows it [5][13].
10. **Screenshots are a separate deliverable**: up to five 1200×800 desktop
    (and five 900×1600 mobile) JPEG/PNG/WebP images, uploaded through "Edit
    listing" (not README images) and worth capturing from the real plugin
    per the vscode-marketplace-page-anatomy authenticity practice [17].
11. **Release shape**: ship exactly `main.js`, `manifest.json`, `styles.css`
    with a bare `x.y.z` tag; a zip is optional and ignored [9][1][18].
12. **No network disclosure needed** if the plugin makes no network calls;
    epher's wasm is inlined, so the disclosure list in the developer policies
    should not trigger at all [15][1].

## Sources

All fetched 2026-12-09. Repo files were read at each repository's default
branch HEAD (`master` or `main` as noted); the release endpoints' latest tags
were 2.30.0 (Excalidraw), 2.27.0 (Templater), 0.5.70 (Dataview), 8.7.0
(Tasks), 4.1.2 (Copilot), 2.44.0 (Git), 0.23.2 (Advanced Tables),
2.0.0-beta.2 (Calendar, not its marketplace version), 5.2.0 (TaskNotes),
2.3.54 (Claudian), 1.0.9 (Style Settings), 2.0.51 (Kanban), 0.5.25 (Remotely
Save), 2.34.1 (QuickAdd), 2.14.7 (Iconize).

1. `docs/research/obsidian-plugin-feasibility.md`, companion note:
   publication path, review pipeline, listing layout, wasm prior art
   (fetched sources therein are not duplicated here).
2. First-party marketplace stats, mirror copy:
   https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json
   (11,427 entries; all download counts cited).
3. First-party marketplace stats, origin:
   https://community.obsidian.md/assets/community-plugin-stats.json (HTTP 200;
   agrees with the mirror within hours).
4. Mirror workflow (daily cron pulling the origin URL, validation, retention
   floor): https://github.com/obsidianmd/obsidian-releases/blob/master/.github/workflows/plugin-stat.yml
5. Plugin registry (11,448 entries; `id`, `name`, `author`, `description`,
   `repo`; no download counts):
   https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugins.json
6. `https://obsidian.md/stats`: HTTP 404 at fetch (negative finding).
7. `https://community.obsidian.md/stats`: HTTP 200; Next.js client-rendered;
   initial HTML, its eleven `/_next/static/chunks/*.js`, and an `RSC: 1`
   flight request expose no data endpoint; four `/api/*` guesses returned
   HTML shells.
8. obsidianstats.com most-downloaded page (third-party collector; identical
   order and counts to [2]; per-plugin age strings):
   https://www.obsidianstats.com/most-downloaded
9. GitHub API, `GET /repos/<owner>/<repo>/releases/latest` for the 15
   repositories of §1 (tags, asset lists, per-asset download counts), e.g.
   https://api.github.com/repos/blacksmithgu/obsidian-dataview/releases/latest
10. GitHub API, full release history (first 100 releases, cumulative asset
    sums), Templater: https://api.github.com/repos/silentvoid13/Templater/releases?per_page=100
11. GitHub API, full release history, Advanced Tables:
    https://api.github.com/repos/tgrosinger/advanced-tables-obsidian/releases?per_page=100
12. GitHub API, full release history, Dataview:
    https://api.github.com/repos/blacksmithgu/obsidian-dataview/releases?per_page=100
13. Per-plugin `README.md` and `manifest.json` at
    `https://raw.githubusercontent.com/<repo>/<master|main>/…` for the 15
    repositories of §1 (e.g.
    https://raw.githubusercontent.com/blacksmithgu/obsidian-dataview/master/README.md ,
    https://raw.githubusercontent.com/blacksmithgu/obsidian-dataview/master/manifest.json ).
    Default branches: master (Excalidraw, Templater, Dataview, Tasks,
    Copilot, Git, Calendar, Remotely Save), main (Advanced Tables, TaskNotes,
    Claudian, Style Settings, Kanban, QuickAdd, Iconize).
14. Developer docs, "Submission requirements for plugins":
    https://docs.obsidian.md/Community+directory/Submission+requirements+for+plugins
15. Developer docs, "Developer policies":
    https://docs.obsidian.md/Community+directory/Developer+policies
16. Developer docs, "Manifest":
    https://docs.obsidian.md/Reference/Manifest
17. Developer docs, "Manage your plugin or theme" (Edit listing fields;
    screenshot specs; Review branch; private source repos):
    https://docs.obsidian.md/Community+directory/Manage+your+plugin+or+theme
18. Developer docs, "Submit your plugin" (root files; README excerpt with
    link/image rewriting; three release assets; tag = version):
    https://docs.obsidian.md/Plugins/Releasing/Submit+your+plugin
19. Developer docs, "Plugin guidelines" (sentence case; settings headings):
    https://docs.obsidian.md/Plugins/Releasing/Plugin+guidelines
20. Developer docs, "Set up and claim" (submission form fields; profile-level
    funding links):
    https://docs.obsidian.md/Community+directory/Set+up+and+claim
21. Developer docs, "Frequently asked questions", checked for icon and
    category guidance; none present (negative finding):
    https://docs.obsidian.md/Community+directory/Frequently+asked+questions
22. Obsidian help, "Community directory" (Overview/Scorecard/Updates tabs;
    sidebar fields; hygiene = README + license + contributing guide +
    description; Free/Optional payment/Paid definitions), raw Markdown from
    the help site's publish cache:
    https://help.obsidian.md/community-directory
23. Live listing page, Dataview (server-rendered; directory-side short and
    long descriptions diverging from the manifest; sidebar values; README
    images rendered via rewritten URLs):
    https://community.obsidian.md/plugins/dataview
