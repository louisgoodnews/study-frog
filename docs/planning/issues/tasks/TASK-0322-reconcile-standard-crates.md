---
id: TASK-0322
type: task
title: "Adopt the template's standard crates"
status: done
resolution: completed
priority: high
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [b8d416aa]
pull_requests: []
labels: [tooling, docs]
created: 2026-12-03
updated: 2026-12-03
---

# TASK-0322: Adopt the template's standard crates

## Description

Bring the template's `cli`, `logging` and `debugging` crates into the workspace and reconcile them with `studyfrog-log` and `studyfrog-debug`.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated (100 tests in the three crates, including the ported helpers' tests)
- [ ] `scripts/check.sh` passes: clippy and tests of the three crates pass on Windows; service, UI and app were checked on Windows with the Unix-only code patched out locally; the full gate needs Linux (GAP-012)
- [x] Docs updated if behaviour changed

## Resolution

The template's `cli`, `logging` and `debugging` crates are in `crates/` as `studyfrog-cli`, `studyfrog-logging` and
`studyfrog-debugging` (owner's choice, DEC-0023). The three constructors that were inherent `impl` blocks in the cli
crate are free functions (`context_of`, `command_error`, `outcome`). `studyfrog-debug`'s timers, checks, dumps and
counters moved into `studyfrog-debugging`; the 100 call sites in `studyfrog-service` and `studyfrog-ui` were moved
over, and `studyfrog-log` and `studyfrog-debug` deleted. The app installs the logging subscriber at start-up. The
template's GAP-001 to GAP-008 were imported; GAP-008 records that the binary does not delegate to the cli yet.

## Notes

Build vs buy: this reverses EPIC-071's in-house logging. The owner chose the template's crates (tracing, clap) over
growing StudyFrog's own; the comparison is in DEC-0023.

