# DEC-0002: Wall-clock budget tests run on an idle machine only

- **Status:** accepted
- **Date:** 2026-12-01
- **Decided by:** owner
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0203, BUG-0010
- **ADR:** none

## Context
Frame-time and budget tests assert milliseconds against the wall clock. Under agent load they failed the gate
(load 15 to 28 on an 8-CPU machine) while passing on an idle machine.

## Options
- Keep them in the gate and run the gate only when idle.
- Mark only the PDF frame-time tests idle-only.
- Mark every wall-clock budget test idle-only, and keep hang guards (timeouts that stop runaway work) in the gate (chosen).

## Decision
The seven wall-clock budget tests, and the two PDF frame-budget tests, are `#[ignore]` with the note
"run on an idle machine only". They run with `cargo test -- --ignored` when the load is under 2. Hang guards stay.

## Consequences
docs/guides/BENCHMARKING.md lists them. The gate no longer depends on machine load for these tests.
