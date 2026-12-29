# Architecture Decision Records

epher's significant technical decisions, in the [Nygard ADR
style](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions):
Context, Decision, Consequences, Status. This directory is the record of
*why* the code is the way it is.

## Process

- **Numbers are immutable.** ADR-0007 is ADR-0007 forever; nothing is
  renumbered, deleted, or renamed (the file name of an ADR whose title
  later broadens keeps the original name: see ADR-0035).
- **Amendments stay in place.** A decision that evolves is amended in
  its own file (see ADR-0004, ADR-0015, ADR-0035) or superseded by a
  later ADR; earlier records are *never rewritten*, only annotated with
  a pointer.
- **Supersession is explicit.** When a later ADR reverses or absorbs an
  earlier decision, the earlier record says so ("Superseded by …").
- **One decision per ADR.** Each ADR records one decision (or one
  tightly coupled cluster) with its own context and consequences. The
  release-batch ADRs (0016–0034) predate this rule and remain as they
  were written, the rule governs new ADRs.

## Index

| # | Title | Date | Status |
| --- | --- | --- | --- |
| 0001 | Compile CLI and TUI natively; compile core, web, and desktop to WASM | 2026-08-13 | accepted |
| 0002 | Two physical Stores, one schema | 2026-08-13 | accepted |
| 0003 | Desktop PWA bridges to the Native Store via the File System Access API | 2026-08-13 | accepted |
| 0004 | Build a custom DSL instead of embedding a language engine (amended: `\n` ≡ `;`) | 2026-08-13 | accepted |
| 0005 | Float-by-default numerics behind one `Value` enum; GMP/rug excluded | 2026-08-13 | accepted |
| 0006 | Graphing splits into a core Sampler and per-frontend renderers (amended: parametric/polar shipped in 0014; 3D shipped in 0015) | 2026-08-13 | accepted |
| 0007 | Localize the UI; never localize the scripting language | 2026-08-13 | accepted |
| 0008 | UI localization: Fluent catalogs embedded at build time (amended: de/pt joined) | 2026-08-13 | accepted |
| 0009 | Accessibility: WCAG 2.2 AA for the web/PWA, keyboard-first terminals elsewhere (amended: automated axe scans in the `a11y` Playwright suite) | 2026-08-13 | accepted |
| 0010 | The Desktop App Owns the Native Store; the Webview Bridges to It (amended: shared session snapshot, variables and `ans`; publish/subscribe and live sync between open frontends; the Windows store path; the desktop's saves keep live constants; the REPL subscribes live, its saves never clobber, and the desktop refuses to save what it could not read; the REPL subscribes by content, its own writes are not foreign, Up recalls in one press, and `load` publishes at once; the display preferences subscribe like language and theme) | 2026-08-14 (amended 2026-08-27, 2026-08-28, 2026-11-27, 2026-11-28) | accepted |
| 0011 | One `epher` Binary Hosts Every Frontend | 2026-08-15 | accepted |
| 0012 | User-defined constants: `const name = value`, visible like `pi` | 2026-08-16 | accepted |
| 0013 | The command line follows clig.dev | 2026-08-17 | accepted |
| 0014 | Graphing expansion: multi-curve, trace, analysis, tables, sliders (3D deferral superseded by 0015) | 2026-08-17 | accepted |
| 0015 | Animation and 3D graphing (amended: near-plane clipping; playback rate, drag orbit, touch; the slider rows sit above the points-of-interest list; the pane shows one kind at a time; per-kind line-width sliders and legend visibility checkboxes; deadline-paced minimal tick; 3D space curves and positioned points per 0037; solar markers fixed on screen per 0105) | 2026-08-17 (amended 2026-08-27, 2026-08-29, 2026-12-29) | accepted |
| 0016 | Calculator-style fixed layout with keypad input (keypad banks amended by 0022/0024; mobile focus rule amended by 0035; TUI keypad amended by 0019/0024/0033) | 2026-08-21 | accepted |
| 0017 | Menu bar, themes, and file open/save (menubar → icon rail: 0032) | 2026-08-22 | accepted |
| 0018 | The user guide inside the app, and one button to clear the graph pane (amended 2026-08-27: in-app table of contents with click-to-jump) | 2026-08-22 | accepted |
| 0019 | Graph pane settings, a full-function keypad, and the hints row | 2026-08-22 | accepted |
| 0020 | SVG export from every frontend and the graph pane's options row (amended 2026-12-29: the TUI's `solar3d save` writes the planets the pane shows in the shared frame, per 0104) | 2026-08-23 (amended 2026-12-29) | accepted |
| 0021 | `ans`, the previous answer (amended: `ans` persists as part of the shared session snapshot, desktop only, and travels live between open frontends) | 2026-08-23 (amended 2026-08-27) | accepted |
| 0022 | Number bases, `0b`/`0o`/`0x` literals and `bin`/`oct`/`hex` | 2026-08-23 | accepted |
| 0023 | Native-feeling menus, pane toolbar, solid curves, and boot self-heal | 2026-08-23 | accepted |
| 0024 | Save dialogs, the 0x keypad bank, and TUI menu paint order | 2026-08-23 | accepted |
| 0025 | Apple Silicon only, dark launch, 3D pane controls, themed NSIS, uninstall cleanup, consistent TUI layout, split Open (NSIS theme superseded by 0026–0028) | 2026-08-24 | accepted |
| 0026 | Three v0.4.13 regressions, NSIS repaint removed, save-dialog arg casing, 3D orbit accumulation | 2026-08-24 | accepted |
| 0027 | Extensions, readable installer checkboxes, 60fps 3D, and clickable history (amended 2026-08-27: multi-line scripts are one history item, picked whole, with visible item boundaries) | 2026-08-24 | accepted |
| 0028 | Unfiltered open dialogs, 0.1 floor for line width, light installer theme with logo | 2026-08-24 | accepted |
| 0029 | Auto-slide to the graph pane after drawing on mobile | 2026-08-24 | superseded by 0035 (absorbed; the focus consequence was reversed by 0030) |
| 0030 | Five frontends everywhere, mobile blur after the auto-slide, scripts as one history entry, and a rotating 3D hero | 2026-08-24 | accepted (the blur decision is carried by 0035) |
| 0031 | Dark Windows launch, mobile width range, device file pickers, 3D fine controls, and expression-only history picks (Windows launch superseded by 0032; amended 2026-11-25: the fine-control rows read as sliders) | 2026-08-25 | accepted |
| 0032 | Dark Windows launch, slider ends, 3D spin controls, vertical icon rail, and the bare hero command | 2026-08-25 | accepted |
| 0033 | TUI layout fits 80×24, always-visible keypad, wrapped hints, and sectioned settings (amended 2026-11-25: the keypad shows where the focus is) | 2026-08-25 | accepted |
| 0034 | TUI mouse support, menus, history, keypad, and graph manipulation (amended 2026-11-25: the keyboard can pan and zoom a 2D plot) | 2026-08-25 | accepted |
| 0035 | Mobile PWA usability; the onscreen keypad is the primary input, and a drawn plot slides into view (file name keeps the original keypad-focus title) (amended 2026-08-26, 2026-08-27, 2026-08-28: touch no-arrow hints, per-kind sliders, examples tap-to-stage, visible-space fitting; amended 2026-12-29: the automatic slide takes a quarter of a second, the pane-switch buttons stay instant) | 2026-08-25 (amended 2026-08-26, 2026-08-27, 2026-12-29) | accepted |
| 0036 | The website Examples page, copyable code for every frontend (amended 2026-08-27: the app section leads, four CLI examples moved into it, touch taps stage examples in the app; amended 2026-08-28: base-conversion example in the app section, the REPL section last) | 2026-08-27 (amended 2026-08-27, 2026-08-28) | accepted |
| 0037 | Astronomy units, constants, time functions, and ephemeris: unit-suffix literals, the solar-ephemeris facade, accessor functions, and solar3d | 2026-08-29 | accepted |
| 0038 | Zoom on every tile, the solar legend, guide search, shareable history, and the keypad's dead keys (amended 2026-12-29: the frame presets set the solar legend's checkboxes, per 0107) | 2026-08-30 (amended 2026-12-29) | accepted |
| 0039 | A fixed-height keypad with scrolling, and a meaning for every key | 2026-08-30 | accepted |
| 0040 | PHP-style comments, a roomier graph, script files for the CLI and REPL, a fuller share, and a legend that never leaves | 2026-08-31 | accepted |
| 0041 | The history trash, tuning strips above the plot, and a frame that holds still | 2026-08-31 | accepted (the trash clear is guarded by 0094) |
| 0042 | Percent, the constants catalog, number theory, suggestions with F1, and PNG export | 2026-08-31 | accepted |
| 0043 | Complex numbers, equation solving, numeric calculus, exact fraction display, and result formats (amended 2026-11-18: ADR-0085 adds quaternions to the promotion tower; 2026-11-28: the display preferences restore from the store and sync live on the desktop and the TUI, per ADR-0010) | 2026-08-31 (amended 2026-11-18, 2026-11-28) | accepted |
| 0044 | Lists, statistics, linear regression, distributions, tests, data plots, and table upgrades | 2026-09-01 | accepted |
| 0045 | Seeded random numbers and the constants browser | 2026-09-02 | accepted |
| 0046 | Units with conversion: quantities, prefixes, and dimension checking | 2026-09-02 | accepted |
| 0047 | Bitwise operations | 2026-09-02 | accepted |
| 0048 | Implicit relations | 2026-09-02 | accepted |
| 0049 | Matrices | 2026-09-02 | accepted |
| 0050 | Finance: the TVM solver, NPV/IRR, and amortization | 2026-09-02 | accepted |
| 0051 | Display rounding: twelve significant digits, decimals stay decimal | 2026-09-02 | accepted |
| 0052 | Quantile tails, fraction honesty, and script transcripts | 2026-09-02 | accepted |
| 0053 | Crate-reuse ladder and the guide on demand | 2026-09-02 | accepted |
| 0054 | The stats class, table columns, space curves, and the language surface | 2026-09-02 | accepted |
| 0055 | Keypad banks for the new language, transparent exports, and the graph-controls review | 2026-09-02 | accepted |
| 0056 | The result pane: long answers render where graphs render | 2026-09-03 | accepted |
| 0057 | Answer copying, the PWA's recent activity, faithful exports, and the touch pinch | 2026-09-04 | accepted |
| 0058 | Installers carry the scripts, command strings name their OS | 2026-09-04 | accepted |
| 0059 | The TUI takes a paste as one paste, and Enter runs the whole entry | 2026-09-08 | accepted |
| 0060 | The keypad docks away on a grab bar, and returns to its place | 2026-09-08 | accepted |
| 0061 | Linux installs come from apt, dnf, Flathub, Snap, and AUR (amended 2026-09-06: the AUR channel is removed before its first publish; amended 2026-09-18: Flathub publication is dropped, the Flatpak bundle is the channel; amended 2026-10-08: the release train stops building the arm Flatpak bundle; amended 2026-11-22: the Flatpak bundle is x86_64 only, the arm64 manifest proof is withdrawn) | 2026-09-05 | accepted |
| 0062 | Staged delivery, a staging branch, a preview site, and draft installers | 2026-09-08 | accepted |
| 0063 | A for loop scopes its variable | 2026-09-09 | accepted |
| 0064 | Statement bodies, control flow, destructuring, and the string library | 2026-09-17 | accepted |
| 0065 | The imaginary unit is reserved | 2026-09-17 | accepted |
| 0066 | IDE extensions speak one LSP server (amended: ADR-0100 hosts the engine in-process for Obsidian; amended 2026-12-21: the Zed extension resolves the newest server release; amended 2026-12-28: the Zed extension is a train copy again, per ADR-0073) | 2026-09-17 (amended 2026-12-21, 2026-12-28) | accepted (amended 2026-12-21, 2026-12-28) |
| 0067 | Stage five brings the editors beyond VS Code | 2026-09-17 | accepted |
| 0068 | Every editor gets a download, and the last two families ship | 2026-09-18 | accepted |
| 0069 | The language server runs scripts, and every editor shows the results (amended 2026-09-21: every VS Code start is the same start; amended 2026-09-21: milestone two; JetBrains, Visual Studio, and Neovim run scripts, Zed documented to its limits; amended 2026-12-21: Zed's run task template, grammar pin, and independent server release; amended 2026-12-28: Zed's version is a train copy again, per ADR-0073) | 2026-09-19 (amended 2026-09-21, 2026-12-21, 2026-12-28) | accepted (amended 2026-12-21, 2026-12-28) |
| 0070 | Double-clicking a `.epher` file opens the desktop app and stages it (renumbered from 0069, which was double-allocated) | 2026-09-17 | accepted |
| 0071 | The store manifest ships two visible applications | 2026-10-04 | superseded (0089) |
| 0072 | macOS installs come from Homebrew | 2026-10-10 | accepted |
| 0073 | The release is cut by CI from a verified tree and the channels follow it (amended 2026-12-21: the Zed extension is not a train copy; amended 2026-12-28: every extension and plugin carries the train version, the Zed extension back on the train) | 2026-10-10 (amended 2026-12-21, 2026-12-28) | accepted (amended by 0082; amended 2026-12-21, 2026-12-28) |
| 0074 | The Windows CLI explains a bare run until the headless waiver | 2026-10-11 | superseded (0089) |
| 0075 | The Apple-silicon gate reports without running when a pull request cannot change what it tests | 2026-10-19 | superseded (0082) |
| 0076 | macOS offers three install paths, and none of them needs an approval | 2026-10-20 | accepted |
| 0077 | The apps open the bundled examples from a menu browser | 2026-10-26 | accepted |
| 0078 | The result pane re-renders what it receives | 2026-10-28 | accepted |
| 0079 | A failure is its own tier in the result pane (amended 2026-11-25: the tier covers the answer line, and action feedback gets a status tier) | 2026-10-28 | accepted |
| 0080 | A constant definition is silent | 2026-10-28 | accepted |
| 0081 | No em-dashes anywhere in the project (scope amended 2026-12-03: epher content only; the agent harness and skills follow upstream) | 2026-11-02 | accepted |
| 0082 | The macOS build runs when the Linux and Windows builds run | 2026-11-10 | accepted (supersedes 0075) |
| 0083 | The landing hero is a real capture of all five surfaces | 2026-11-10 | superseded (0101) |
| 0084 | The macOS GUI hands off to the wrapper-free build | 2026-11-11 | accepted (amends 0011) |
| 0085 | Quaternions are a first-class value with reserved `j` and `k` | 2026-11-18 | accepted (amends 0043, 0065) |
| 0086 | The REPL edits its line like a shell (amended 2026-11-27: foreign writes reload at the line boundary, and Up ends a stale read; 2026-11-28: the editor's list is the store's, and Up recalls in one press) | 2026-11-20 | accepted |
| 0087 | The desktop webview never keeps a stale shell | 2026-11-20 | accepted |
| 0088 | The language server reads epher code blocks inside markdown | 2026-11-21 | accepted |
| 0089 | The store manifest hides the console application under the approved headless waiver | 2026-11-21 | accepted |
| 0090 | The solar time knob spans a month and every play cycle lasts ~24 seconds (amended 2026-12-29: every solar pane has a time knob, its track anchored while scrubbed, per 0109) | 2026-11-22 (amended 2026-12-29) | accepted (the span rule superseded by 0091; the constant-only knob superseded by 0109) |
| 0091 | The solar knob spans the outermost displayed orbit, and a legend toggle re-spans it and refits the frame (amended 2026-12-29: the value-centred window superseded by 0109; the sweep bands sit beside the outermost-shown rule, per 0107) | 2026-11-22 (amended 2026-12-29) | accepted (supersedes the 0090 span; its window rule superseded by 0109) |
| 0092 | The repo keeps the latest release and the two before it | 2026-11-23 | accepted |
| 0093 | On an empty entry, the arrow keys walk the history in the TUI, desktop app, and PWA | 2026-11-24 | accepted |
| 0094 | Destructive keys are guarded | 2026-11-25 | accepted |
| 0095 | A finished train deletes every completed Actions run | 2026-11-24 | accepted |
| 0096 | History is capped, consecutive repeats collapse, and the REPL can clear it | 2026-11-26 | accepted (implemented the same day) |
| 0097 | A history entry records what was typed and what came back, not a display string | 2026-11-26 | accepted (implemented the same day) |
| 0098 | An error carries a stable message key and typed arguments beside its English Display (amended: the prose carriers hold keyed messages) | 2026-12-04 | accepted (implemented the same day) |
| 0099 | The SVG export wears core's palette, and a web test keeps the stylesheet honest | 2026-12-04 | accepted (implemented the same day) |
| 0100 | The Obsidian Extension hosts the engine in-process | 2026-12-08 | accepted |
| 0101 | The landing hero is an accessible inline SVG graph (supersedes 0083) | 2026-12-18 | accepted |
| 0102 | The run's graph documents paint their canvas | 2026-12-22 | accepted |
| 0103 | A plot whose expression never uses the plot variable is rejected at submit | 2026-12-23 | accepted |
| 0104 | The Sun is pinned, the Moon leaves the solar scene, and the planets toggle by their body numbers | 2026-12-29 | accepted |
| 0105 | Solar markers have a fixed on-screen size (planets 4 px, the Sun 6 px) at every zoom | 2026-12-29 | accepted (reverses the 0015 orthographic dot radius for solar markers) |
| 0106 | The solar pane names the epoch as a UTC calendar date with the Julian Date beside it | 2026-12-29 | accepted |
| 0107 | A sweep selector pins the play cycle to a band, and the frame presets share the band names | 2026-12-29 | accepted |
| 0108 | The trail behind each planet is a wider, fading line | 2026-12-29 | accepted |
| 0109 | Every solar pane has a time knob, and its track stays anchored while it is scrubbed | 2026-12-29 | accepted (supersedes the 0090/0091 constant-only, value-centred knob) |

## Decision chains

Some topics evolved across several ADRs; the current state of each lives
at the end of the chain.

- **Graph-pane options and line width**: 0019 (Settings menu) → 0020
  (pane row, slider 0.5–4) → 0023 (top toolbar) → 0025 (3D toolbar) →
  0027 (0–4 step 0.1) → 0028 (0.1–4 floor) → 0031 (mobile range) →
  0032 (slider ends) → **0035 (per-kind widths on mobile; desktop
  shared width 0.1–4)** → **0055 (3D: 0–0.4 step 0.05, default 0.2,
  screen-px widths; 2D unchanged)**.
- **Installer theme**: 0025 (dark via `SetCtlColors` walk) → 0026
  (walk deleted; official MUI2 mechanism only) → 0027 (`SetSysColors`
  finish checkboxes) → **0028 (light, uniform, logo-bearing wizard)**.
- **Windows first frame**: 0025 (overlays; Windows excluded) → 0031
  (`--default-background-color=141416`, ineffective) → **0032
  (hidden-until-loaded + valid AARRGGBB `FF141416`)**.
- **Mobile graph-pane behavior**: 0029 (auto-slide) → 0030 (blur after
  the slide) → 0031 (mobile width range) → **0035 (the mobile PWA
  usability contract: keypad focus discipline, slide-in and slide-back,
  3D swipe rotation, per-kind widths; the 2026-12-29 amendment makes the
  automatic slide a 250 ms ease while the pane-switch buttons stay
  instant)**.
- **TUI keypad**: 0016 (4×5, Tab-gated) → 0019 (four banks) → 0024
  (0x bank) → **0033 (always visible; banks and geometry sized to the
  real panes)**.
- **Keypad hints and height**: 0016 (the five-row digits tab) →
  **0039 (every tab is the digits tab's height and longer banks scroll;
  every key speaks a localized hint through aria-labels, the docked
  hint bar, the touch captions toggle, and the TUI's `?` key-help
  overlay)**. → **0042 (the hints suggest and answer F1)** →
  **0055 (the data, dist, and $ banks cover matrices, lists, strings,
  statistics, and finance)**
- **History**: 0021 (`ans`) → 0025 (open-history replaces) → 0027
  (clickable history) → 0030 (`;` scripts as one entry) → **0027
  amendment (multi-line scripts as one item, picked whole, visible
  boundaries)**. → **0041 (the trash beside the
  heading, clickable in the terminal too)** → **0055 (trash left of
  the heading)**.
- **Website guide and examples**: 0018 (one guide, three renderers) →
  **0018 amendment (in-app table of contents)**; → **0036 (Examples
  page with the guide's copy buttons)**.
- **Astronomy**: **0037 (unit-suffix literals as SI sugar, astro constants
  and time functions, solar-ephemeris behind a core facade, accessor
  functions, solar3d)** → **0015 amendment (3D space curves and positioned
  points render the solar system)** → **0105 (the orthographic
  amendment's dot radius is reversed for the solar markers)**. The
  pane's own chain is **Solar system** below.
- **Graph interaction** - 0015 (orbit) → 0031 (fine controls, ±2× zoom)
  → 0034 (TUI wheel/drag) → **0038 (wheel + pinch on every tile, the
  slider spans two decades each way, zoomable windows re-sample the
  plot; the amendment: stable solar frames, the spin-loop cell fix,
  Help above Settings, TUI guide search and POI copy)**. → **0041 (listeners follow the replaced
  SVG node; the 3D and solar frames fit the bounding sphere and never
  resize while moving)** → **0055 (wheel zoom moves the zoom slider on
  every kind; data plots zoom; 3D zoom lives in the slider)** →
  **0034 amendment (2026-11-25: Shift+arrows pan 2D, `+`/`-` zooms,
  and the orbit keys act only while 3D content is displayed)**.
- **Solar system** - **0037** → **0038 (per-body legend checkboxes on
  the solar pane)**. → **0040 (hiding every body leaves an
  empty framed plot with the legend intact)** → **0090 (the
  time knob spans a month, every play cycle ~24 s)** → **0091 (the
  knob spans the outermost DISPLAYED orbit; one cycle completes that
  orbit; a legend toggle re-spans the sweep and refits the frame to
  what is shown)** → **0104 (the Sun is pinned - no checkbox, no key,
  always drawn; the Moon leaves the scene; the TUI digits are the
  planets' body numbers)** → **0105 (solar markers have a fixed
  on-screen size: planets 4 px, the Sun 6 px, at every zoom)** →
  **0106 (the epoch line names the drawn instant as a UTC calendar
  date with the Julian Date beside it, one JD spelling shared with the
  knob)** → **0107 (a sweep selector Inner / Giants / All pins the
  play cycle to Mars's, Jupiter's, or the outermost shown orbit; the
  frame presets of the same names move the legend's checkboxes)** →
  **0108 (the trail behind each planet is a wider, fading line)** →
  **0109 (every solar pane has a time knob, a synthetic `t` on a
  literal pane; the track stays anchored while scrubbed and
  re-centres only on a structural change)**. The TUI's `solar3d save`
  writes what the pane shows (the **0020** amendment, per 0104).
- **Graph commands** - 0014 (cartesian/parametric/polar grammar) → 0019
  (hints) → 0020 (SVG export) → 0038 (per-curve legend) → **0044 (data
  plots: `graph scatter`, `graph histogram`, `graph boxplot`)** →
  **0054 (space curves: `graph3d param`)** → **0055 (surfaces and space
  curves wear per-element legends and colors; transparent exports)**.
- **History** - 0021 (`ans`) → 0025 → 0027 → 0030 → **0038 (share icon
  on every item, `?expr=` links stage the entry; `clear`/`history`
  keypad keys finally run)**. → **0042 (auto-ans on an empty entry)**
  → **0093 (on an empty entry, ↑ ↓ walk the history in the TUI, desktop,
  and PWA, the list highlighting the recalled row; the REPL's spelling
  is 0086)** → **0096 (the list is capped at 1,000, consecutive repeats
  collapse, and `clear history` works on every surface)** → **0097
  (an entry is a record of `expr` and `out`; the display string is
  derived, and legacy strings parse once at load)**.
- **Calculations** - 0005 (float default) → 0022 (number bases) → 0042 (percent,
  primes) → **0043 (complex values, numeric solve, calculus, exact fractions,
  engineering/scientific/grouped formats)** → **0044 (lists, elementwise
  arithmetic, statistics, distributions, tests, regression)**
  → **0045 (seeded random, the constants browser)** → **0055 (answers
  flow on one line, separated by semicolons, in the apps)**
  → **0085 (quaternions: `Value::Quaternion`, reserved `j`/`k`, the
  rotation family, `qeq2hor`)** → **0086 (the REPL reads its lines
  through rustyline on a terminal: arrow keys, history, Ctrl-C)**
- **In-app guide** - 0018 → 0018 amendment (ToC) → **0038 (search box
  with chapter + snippet hits)** → **0053 (the guide loads on demand:
  fetched from static files or read from the installed files, never
  compiled in)** → **0055 (the menu entry reads "In-app user guide";
  the mobile menu carries Constants and the Results settings)**.
- **Script language** - 0001 (one grammar) → 0037 (unit suffixes) →
  **0040 (PHP-style comments: `//`, `#`, and `/* ... */`)** → **0042 (percent, physics constants, number theory)**
  → **0043 (`solve` statement, `4i` literals, lazy `derivative`/`integral` arguments)**
  → **0044 (`{1, 2, 3}` list literals, `list[i]` indexing, the `graph scatter/histogram/boxplot` family, `table … derivative …`)**
  → **0045 (seeded random, the constants browser)**
  → **0046 (quantities, unit prefixes, the `in` conversion operator)**
  → **0047 (bitwise operators, the `bits(n)` word size)**
  → **0048 (implicit relations: `graph x^2 + y^2 == 1`)**
  → **0049 (matrices: literals, arithmetic, det/inv/transpose/trace/dim/ref/rref)**
  → **0050 (finance: the TVM solver, npv/irr, amortization)**
  → **0051 (display rounding: twelve significant digits, decimals stay decimal)**
  → **0052 (quantile tails, fraction honesty, script transcripts)**
  → **0054 (strings, `for` loops, `print`, and `str`)**
- **Statistics** - **0044 (lists, elementwise arithmetic, statistics, distributions, tests, regression)**
  → **0054 (ANOVA, the paired t, `randn`, and the quad/exp/power/log regression family with scatter overlays)**
- **Language surface** - 0054 (strings, `for`, `print`) → **0064
  (statement bodies with `do … end`, `return`/`break`/`continue`, the
  statement `if`, `{a, b} =` destructuring, string escapes and the
  string library; script input and file I/O out of scope)** →
  **0065 (`i` is the one reserved name; stored `i` bindings drop at
  load)**.
- **IDE extensions** - **0066 (one `epher-lsp` binary per platform
  with epher compiled in, downloaded on first run by thin universal
  extensions; the core gains source spans, the per-statement
  evaluation trace, and catalog descriptions)** → **0067 (stage five:
  the JetBrains plugin ships from disk, the Zed dev extension rides
  the server's semantic tokens, Neovim/Vim/Sublime stay configs, and
  Visual Studio is named future work)** → **0068 (per-editor download
  links on the page, Cursor and VSCodium as first-class sections, the
  Visual Studio extension and the standalone tree-sitter grammar
  ship, marketplaces parked until explicitly asked; the VS Code
  Marketplace shipped 2026-09-18 per the 0068 amendment, the rest
  stay parked)** → **0069 (the language server runs scripts via a
  custom request, VS Code gets the results pane with inline SVG
  graphs, the text-first editors follow, DAP debugging named as its
  own later release)** → **0069 amendment, milestone two (JetBrains
  gains a Run Epher Script action with a results tool window, Visual
  Studio a Tools-menu command whose results open beside the script,
  Neovim `:EpherRun` with a results window and system-viewer graphs;
  Zed's API has no pane to fill, documented in its README; Vim,
  Emacs, Sublime, and Eclipse follow)** → **0100 (Obsidian joins as a
  hosted Extension: the engine compiles to wasm inside `main.js`,
  `crates/projection` is shared with the server, and ADR-0088's
  one-script rule still governs a note; sideloaded until a directory
  submission is asked for)**.
- **Script files** - 0013 (`epher -` pipes) → **0040 (`epher file.es`
  runs a script file; the REPL's `load` runs a file or a saved script;
  `save script name` still stores one)**.
- **Share** - **0038 (share icon, `?expr=` links)** → **0040 (the share
  reads as message, expression, link)**.
- **Graph pane layout** - 0016 (fixed-size plot) → 0031 (fine controls)
  → **0040 (a 38vh plot floor, a wrapping legend, icon toolbar commands,
  sliders below the plot, no "3D" heading, an unboxed Clear history,
  and 34px keypad tabs)**. → **0041 (tuning strips above
  the plot, the captioned keypad's own exact window)** → **0055 (strip
  icons reset their sliders)**.
- **Unified binary and the platform split** - 0011 (one `epher` binary
  hosts every frontend; the Windows GUI-subsystem sibling `epher-gui`
  takes desktop launches) → 0074 (the Windows console build explains a
  bare run until the headless waiver; repealed when the waiver landed,
  0089) → **0084 (the macOS GUI hands off
  to the wrapper-free build; Linux keeps the in-process window)** →
  **0087 (the desktop webview never keeps a stale shell: no service
  worker under Tauri, one browsing-data clear per version change)** →
  **0089 (the store manifest hides the console application under the
  approved headless waiver)**.
