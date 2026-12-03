# ADR-0095: a finished train deletes every completed Actions run

- **Status:** accepted
- **Deciders:** epher maintainers
- **Date:** 2026-11-24 (written down 2026-11-28)

## Context

By the end of the 0.9.24 train on 2026-11-24 the repository held
twenty finished workflow runs: seventeen green, two failed, and one
cancelled. They were the first runs the policy below deleted.

On 2026-11-24 the maintainer set the rule below as a standing policy.
No rationale was recorded beyond the instruction itself; the record
of it is the rule.

## Decision

When a release train completes successfully, whoever ran it deletes
every completed Actions run in the repository, whatever the workflow
and whatever its conclusion (success, failure, or cancelled). Runs
still in progress are left alone, the release, its tag, and its assets
are untouched, and a train that failed keeps its runs until it has
been re-driven to green.

## Consequences

- The Actions list holds only what is in flight.
- A deleted run's logs are gone for good. Anything worth keeping from
  a run (a job summary, a flake's error line) has to be written down
  during the train, in the commit, the release notes, or the
  operator's log, not fetched afterwards.
- The delete is the last step of running the train (GLOSSARY.md,
  Delivery), done before the train is reported done.

## Alternatives considered

Keeping the history was the practice until 2026-11-24; the rule above
replaced it. Automating the delete inside `release.yml` was raised as
a follow-up when the rule was set and is not decided here.
