# epher

epher is a programmable, scriptable calculator: users evaluate Expressions,
define reusable Functions, and write multi-line Scripts. It can graph
Expressions and accept LaTeX as an input form. (Some terms below are still
being sharpened during design.)

## Language

### Core domain

**Expression**:
A piece of mathematics that evaluates to a Value.
_Avoid_: formula, equation, calculation, term

**Value**:
The result of evaluating an Expression.
_Avoid_: result, answer, output, number

**Constant**:
A named, immutable Value defined by the user with `const`; like the built-in
pi, it is visible inside Functions (ADR-0012).
_Avoid_: literal, fixed number, named number

**Function**:
A named, parameterized, reusable computation that returns a Value.
_Avoid_: macro, routine, procedure

**Script**:
A sequence of statements (assignments, Function definitions, control flow)
executed in order. Statements are separated by `;` or newlines, the same
separator everywhere (ADR-0001).
_Avoid_: program, macro, routine

**Graph**:
A visual representation of one or more Expressions (for example, the curve
y = f(x)); the plot overlays curves, regions, and points of interest
(ADR-0014).
_Avoid_: plot, chart, figure

**Plot variable**:
The variable a Graph kind binds and samples: x for a cartesian curve, t
for a parametric curve, theta for a polar curve, and x and y for 3D and
implicit graphs (ADR-0103). An Expression naming none of its kind's plot
variables cannot draw, so the plot is rejected naming them.
_Avoid_: bound variable, free variable

**Trace**:
Reading coordinates off a plotted curve by moving a cursor along it (pointer
or arrow keys).
_Avoid_: hover, cursor readout, inspect

**Point of interest**:
A notable point computed from the plotted curves (a root, a turning point
(maximum/minimum), or an intersection (ADR-0014).
_Avoid_: special point, annotation, marker

**Table of values**:
The x/y rows of an Expression over a range, blank where the expression has
no value (`table` command).
_Avoid_: value list, spreadsheet

**3D surface**:
A `z = f(x, y)` mesh sampled over a square domain (`graph3d` command),
projected to 2D lines in core and drawn by the same renderers as curves
(ADR-0015).
_Avoid_: plot3d, height field, mesh (as the product term)

**Animation (parameter playback)**:
Stepping a user-defined Constant through a bounded range while everything
referencing it re-samples, the play button on a slider (web/desktop) or
the space bar (TUI). Always user-started, one control to pause; reduced
motion degrades it to stepping (ADR-0015).
_Avoid_: movie, animated plot, time series

**Percent**:
The postfix `%` operator: a transparent "divided by 100", baked into the
grammar and blind to surrounding operators - `200 + 10%` is 200.1
(ADR-0042).
_Avoid_: add-on percent, percentage-of

**Suggestion**:
A prefix match offered while typing a name in the web/desktop entry: the
session's own functions, Constants, and variables first, then the builtin
catalog, each carrying its key hint (ADR-0042).
_Avoid_: autocomplete item, prediction, snippet

**Complex value**:
A Value with a real and an imaginary part, spelled `a + bi`; `i` is the
imaginary unit constant, `4i` is a literal, and the real transcendental
family extends to the complex plane (ADR-0043). The principal complex
result replaces the old domain error: `sqrt(-1)` is `i`.
_Avoid_: imaginary number only, complex mode

**Quaternion**:
A Value with four parts, spelled `quaternion(w, x, y, z)` or the literal
`1 + 2i + 3j + 4k`; `j` and `k` join `i` as reserved names, floats and
complex values promote into quaternion arithmetic, and a unit quaternion
carries a rotation, composed by multiplication and applied with `qrot`
(ADR-0085).
_Avoid_: versor, Euler symmetric parameters, attitude quaternion

**Solving**:
The `solve lhs == rhs` statement: every root of a polynomial equation
(Durand-Kerner plus deflation), or numeric sign-change bracketing over
-100..100 for anything else (ADR-0043). The result is a display string
of roots.
_Avoid_: CAS, symbolic manipulation, root finding alone

**Calculus**:
The `derivative(expr, p)` and `integral(expr, a, b)` special forms,
whose first argument stays an unevaluated expression bound to its free
variable (numeric 5-point stencil, adaptive Simpson; ADR-0043).
_Avoid_: symbolic differentiation, antiderivative

**Exact display**:
The rendering of a result as a fraction when a small-denominator
continued-fraction convergent matches it: `1/3` for a third, plain
decimal for `pi` (ADR-0043). A display choice; the value stays float.
_Avoid_: rational arithmetic by default, "show as fraction" conversion

**List**:
A column of floats spelled `{1, 2, 3}` (ADR-0044): arithmetic is
elementwise with scalar broadcast, `list[i]` is the 1-based element,
and the statistics take a list as their one argument. A value, not a
container with methods.
_Avoid_: array, vector, collection

**Data plot**:
A graph-family command that plots lists instead of expressions:
`graph scatter(xs, ys)` (with the least-squares fit line),
`graph histogram(data[, bins])`, `graph boxplot(data)` (ADR-0044).
The core computes the primitives; frontends render, like curves.
_Avoid_: chart, plot type, data visualization

**Statistics**:
The list-taking functions `mean median mode stdev variance range
quartile` plus `linreg(xs, ys)`, whose display string reports the
least-squares line and r (ADR-0044).
_Avoid_: stats module, analysis tools

**Test**:
A hypothesis test or confidence interval as a function over a data
list (`ztest ttest chisq_gof zinterval tinterval`), reporting a
display string (`z = …, p = …`, `(lo, hi)`; ADR-0044).
_Avoid_: wizard, test editor

**Seeded random**:
The generator state in the environment (ADR-0045): `randseed(n)` pins
it, `random()`/`random(a, b)` draw uniform reals, `randint(a, b)` an
inclusive whole number. Same seed, same draws, in every frontend;
interactive sessions seed from the clock.
_Avoid_: PRNG, entropy source

**Constants browser**:
The Help → Constants surface (web dialog, TUI pager; ADR-0045) listing
every builtin constant in the four guide groups (Math, Astronomy,
Physics, Chemistry) with value and hint, inserting the chosen name into
the entry.
_Avoid_: constants dialog, lookup table UI

### Astronomy

**Unit literal**:
A number followed by a unit suffix (`3.2 AU`, `30 deg`, `5 hr`, `60
mile/hr`) becomes a Quantity (ADR-0046): the SI value, the seven
base dimensions, and the typed spelling as display unit. Functions
return counts in natural units; suffixes convert counts to SI
quantities.
_Avoid_: unit type, quantity

**Quantity**:
The value-plus-dimensions result of a unit literal or arithmetic on
one (ADR-0046): `Value::Quantity { value, dims, unit }` with the SI
value stored and the optional display unit only rescaling the
display. `+`/`-`/comparisons require matching dims; `*`/`/`/`^`
compose them; dimensionless quantities (angles) behave like plain
numbers.
_Avoid_: unit value, dimensioned number

**Conversion**:
The `expr in unit` / `expr -> unit` operator (ADR-0046): rescales a
quantity to the named unit (dims must match) and remembers it as the
display unit. Binds loosest of the arithmetic operators.
_Avoid_: unit switch, converter

**Ephemeris**:
A computed position of a Solar System body (Sun, Moon, planet) at a given
time, in a stated coordinate frame.
_Avoid_: almanac, star chart, planetarium

**Time knob**:
The solar pane's control of the instant it draws: a slider with a play
button, present on every solar pane whether or not its expression names
a **Constant**, whose value reads as a calendar date (ADR-0090, ADR-0109).
_Avoid_: time slider, scrubber, timeline, animation slider

**Epoch line**:
The line under a solar pane's title naming the instant it draws, as a
UTC calendar date and time with the Julian Date beside it (ADR-0106).
_Avoid_: date label, timestamp, caption

**Sweep band**:
The stretch of time one play cycle of a solar pane's **Time knob** covers,
named for the planets it is sized to: Inner is one orbit of Mars,
Giants one orbit of Jupiter, All the outermost orbit shown (ADR-0091,
ADR-0107).
_Avoid_: sweep range, time window, playback speed, period

**Frame preset**:
A named choice (Inner, Giants, All) beside the solar pane's legend that
ticks the legend's checkboxes to show exactly that group of planets, so
the frame fits them (ADR-0107).
_Avoid_: view preset, filter, zoom level, quick view

**Trail**:
The arc of a planet's own orbit behind its marker, drawn as a wider
line that fades toward its tail, showing where the planet just was and
which way it moves (ADR-0015, ADR-0108).
_Avoid_: path, history, orbit segment, comet tail

**Implicit relation**:
A graph-family command whose source is an equation in two unknowns
(`graph x^2 + y^2 == 1`; ADR-0048): the core samples the difference
lhs - rhs with marching squares over the square domain and returns
the zero contour as ordinary samples separated by pen-up markers.
_Avoid_: implicit function, relation plot

**Matrix**:
A rows x cols grid of floats from the `[[1, 2], [3, 4]]` literal
(ADR-0049): `+`/`-` elementwise with matching shapes, `*` the matrix
product, `^` the whole-number power, rows indexed as lists
(`M[2][1]`), and the function floor det/inv/transpose/trace/dim/
ref/rref. Linear systems solve through rref on the augmented matrix.
_Avoid_: array, grid, 2D list

**TVM solver**:
The time-value-of-money functions (ADR-0050): `tvm_n/i/pv/pmt/fv`
solve one field of the equation given the other four, with the TI
sign convention (money out negative) and an optional annuity-due
timing argument. Linear fields have closed forms; n and i bisect the
factorized balance.
_Avoid_: financial calculator, loan app

### Persistence

**Store**:
The persisted collection of a user's data (Functions, Constants, Scripts,
history, and settings.
_Avoid_: database, save file, cache

**Native Store**:
The Store instance reachable by frontends that have host filesystem access
(the desktop app, CLI, and TUI, three modes of the single `epher` binary,
ADR-0011). Shared across those frontends on a single device.
_Avoid_: local store, disk store

**Bridge**:
The web frontend's storage seam: `Tauri` (the Native Store over IPC inside
the desktop shell) or `None` (the session-only PWA until the Web Store
lands).
_Avoid_: sync, backend, connector

**Web Store**:
The Store instance inside the browser/PWA sandbox, physically separate from
the Native Store but sharing the same logical schema.
_Avoid_: browser storage, cache, local storage

### Editors

**Language server**:
The standalone `epher-lsp` binary that speaks the Language Server
Protocol for editors. epher is compiled in; the core builds one binary
per platform and every extension shares it.
_Avoid_: LSP plugin, linter, bundled REPL

**Extension**:
An editor package (VS Code, JetBrains, Zed, and the rest): manifest,
shared grammar, snippets, and the glue that delivers the Language
server. A spawned Extension runs the server as a separate process; a
hosted Extension runs the same engine in-process, for hosts where no
process can start (an editor's web target, Obsidian on mobile). What an
Extension carries is a build of the engine, never a second copy of the
language. (JetBrains calls its packages plugins; the glossary term for
the shared idea is Extension.)
_Avoid_: add-on, integration

**Fence**:
An `epher` fenced code block inside a markdown document: the info
string's first word names epher, and the content runs to a closing run of
the same character at least as long (ADR-0088). The Projection lists the
fences it projected, in document order, each with its verbatim content
and the markdown lines it occupies; a fence with no content contributes
nothing to the script, so it is not listed (ADR-0100).
In the user guide and on the website the same thing is called an *epher
code block*, the reader's word (user decision, 2026-12-27).
_Avoid_: snippet, example block

**Projection**:
The script a markdown document's epher code blocks concatenate into, in
document order, with every span mapped back to the markdown the reader
wrote; one **Evaluation trace** covers it (ADR-0088).
_Avoid_: virtual script, synthetic document, extraction

**Inline result**:
The value of a statement, shown in the editor beside the statement as it
is written; the Extension face of the Evaluation trace.
_Avoid_: tooltip output, console echo

**Evaluation trace**:
The per-statement list of source spans and the values they produced,
returned by the core for a script; what Inline results and hover ranges
are built from. Distinct from Trace (reading coordinates off a plotted
curve).
_Avoid_: trace (ambiguous with the plotting sense), execution log

**Message key**:
The stable catalogue key an evaluation error carries beside its English
Display, with the typed arguments the catalogue message fills (ADR-0098).
Spelled `err-` plus the variant in kebab case; a variant with several
messages appends a message slug, as in `err-type-cannot-promote-decimal`.
The payload is a `KeyedMessage`: the key, the English template with
`{name}` slots, and the arguments. Every variant is keyed since ticket
#334 retired the prose constructors; a renderer falls back to English
Display only on the `None` seam, which no constructed error reaches.
_Avoid_: translating Display text at render, matching on the English prose


## Style

- No em-dashes (U+2014) anywhere, in any language, in any project content
  or asset: the website and its translations, the user guide (sources and
  rendered pages), the in-app guide, docs and ADRs, client pages (VS
  Code/JetBrains/etc. READMEs and descriptions), code comments, scripts,
  commit messages going forward. Use colons, commas, parentheses, or
  separate sentences instead (user rule, 2026-08-27; extended to all
  content and assets 2026-09-17). Existing git history is left as it is;
  every new edit obeys the rule.

## Delivery

- Releases are dispatched, never tagged by hand (ADR-0073,
  2026-10-10): the release is `gh workflow run release.yml -f version=X`
  on main, and CI verifies the tree, builds from the pinned sha, and
  cuts the tag itself at the end. A local `git tag` + push publishes
  nothing and is how v0.5.78 got burned. Failed releases re-drive by
  re-running the run or dispatching the same version again.
- Release retention is three (ADR-0092, 2026-11-23): when the release
  job publishes a train's release it prunes the repo to the latest
  and the two before it, deleting older releases together with their
  tags. Nothing documented pins an old release, so pruning breaks
  nothing users touch.
- A finished train deletes its Actions runs (ADR-0095, 2026-11-24):
  once a release train completes successfully, delete every completed
  workflow run in the repo (`gh run list --status completed`, then
  `gh run delete` each) before reporting the train done; the list is
  empty when the step is finished. Runs still in progress stay, the
  release and its assets stay, and a failed train keeps its runs until
  it is re-driven to green.
- Every extension and plugin carries the train version (ADR-0073,
  amended 2026-12-28): whatever the store or channel, the number a
  user sees names the train. Version bumps are one command:
  `scripts/train <version>` rewrites VERSION and every copy in the
  tree, the Zed extension's manifests and the build-time fallbacks
  included; `scripts/check-version-lock` is also a required-shaped CI
  check on PRs, so a missed file fails the PR, not the train. The
  hand-built bump sweep (the grep list that missed the jetbrains
  fallback and burned v0.5.73 to v0.5.75) is retired. Two allowances
  stand: the Obsidian plugin lands on the train with every release and
  may run up to two patch numbers ahead between trains (ADR-0100),
  and the Zed registry entry is a manual pull request per train
  (`clients/zed/listing/SUBMISSION.md`).
- Promotions merge with a merge commit (`gh pr merge --merge`), never
  squash: squashed promotions put the same version-line edits on main
  under a different ancestry and forced a merge conflict every train
  (#121, #129, #131). Feature PRs keep squashing (ADR-0073).
- Promotion (staging to live) happens only on a go-ahead the user has
  explicitly confirmed. When a user message reads as a promotion
  instruction, stop and ask for confirmation first: post the exact
  promotion steps and wait for a yes. Never promote on inference, and
  never treat a bare "go ahead" or "do it" as naming promotion, even
  when promotion looks like the obvious referent (user rule,
  2026-09-17, after the v0.5.41 promotion was made on an ambiguous
  reply and had to be reversed in full).
- Marketplace publication (VS Code Marketplace, Open VSX, JetBrains
  Marketplace, the Zed extension registry, and any other editor
  store) was parked until the user explicitly asked for it. That
  happened for the VS Code Marketplace on 2026-09-18: the extension
  is published (`upyesp.epher`, publisher `upyesp`, via the Entra ID
  secure automated publishing route, ADR-0068 amendment). Every
  other marketplace remains parked: do not start account setup,
  registry submissions, or publishing pipelines for any other store
  on general "keep going" instructions (user rule, 2026-09-17).
