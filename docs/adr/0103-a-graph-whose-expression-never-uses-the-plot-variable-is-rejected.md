# ADR-0103: a plot whose expression never uses the plot variable is rejected at submit

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-12-23

## Context

Every graph sampler binds a fixed plot variable per curve kind: x for
cartesian, t for parametric, theta for polar, and x and y for 3D
surfaces, implicit relations, and space curves. A sample whose
evaluation fails is skipped, so `graph sin(s) from -6 to 6` - an
expression whose free variable is not the plot variable - samples to
zero points and the plot succeeds everywhere while drawing nothing.
The failure never named the cause: the CLI and REPL only failed later
at `graph save` with the generic "Nothing is plotted", the TUI and the
web panes went quietly empty, the language server answered `epher/run`
with empty svgs and success, and the hosted facade returned a fence
with no graphs and no diagnostics. Nothing in the docs, hover text, or
completions names the plot variable either, so the empty pane gave the
user nothing to correct.

## Decision

A plot whose expressions do not reference the kind's plot variables is
an error at submit time, raised once in core where the samplers run
(`sample_spec`, `sample_surface`, `sample_space_curve`). The error
carries a stable message key with typed arguments - the plot
variable(s) and the free names the expressions actually use - so every
frontend renders it through the existing catalogue mechanism (ADR-0098)
instead of growing its own wording.

The rejection fires only when the samples came back empty and the plot
variables are absent from the expressions' free names. A constant
expression (`graph 5`) and a name the session binds (`amp = 2`,
`graph amp`) both sample to points and stay legal; a plot variable that
is present but evaluates nowhere (`sqrt(x - 100)` over 0..1) keeps the
empty-`Ok` contract and the save-time graph-empty message. Auto-binding
the expression's own variable, and any other change to graph sampling
semantics, stays out of scope: that is ADR-0014 (sliders) territory,
and the slider machinery keeps treating free names as knobs.

## Consequences

- Every surface inherits the fix from one core change: the CLI and REPL
  error when the plot statement runs (not only at `graph save`), the
  TUI result line, the web result area, the language server's
  statement diagnostics, and the hosted facade's per-fence diagnostics
  all name the plot variable.
- Space curves keep their needs-two-defined-points error for domains
  that fail everywhere; the named-variable message replaces it only
  when t is absent.
- The free-variable machinery is shared with solve, calculus, and the
  ADR-0014 sliders; the check adds no new name-resolution rules, so a
  name the env binds keeps plotting exactly as before.
