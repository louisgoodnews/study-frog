---
id: EPIC-089
type: epic
title: "Cross-platform build gate and CI: the same checks pass on Windows, macOS and Linux"
status: backlog
resolution: null
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [platform, windows, m15]
created: 2026-12-03
updated: 2026-12-06
---

## Acceptance criteria

- [ ] scripts/check.sh passes unchanged on Windows (Git Bash), macOS and Linux, with the same gates on each
- [ ] No Unix-only code compiles on other platforms without a cfg gate, and each gated test file has a crate-level doc comment that survives the gate
- [ ] Line endings are fixed by .gitattributes, so a Windows checkout produces the same bytes and the same rustfmt result as Linux
- [ ] CI runs the gate on all three platforms on every change to main

## Context
The gate was written on Linux. On Windows it fails before any product check runs: rustfmt reports CRLF line endings on
every file, `cargo fmt --all` overflows the command-line limit (os error 206), and clippy with `-D warnings` stops on
Unix-only imports, tests and helpers, and on a few `cfg`-dependent dead-code warnings. The first gate run on Windows
(2026-12-03) hit each of these in turn, so the gate could not be trusted there at all.

## Description
- Line endings: a `.gitattributes` with `* text=auto eol=lf`, so the working tree is LF on every platform.
- Format: rustfmt runs over the tracked and new Rust files in batches, so no single command line grows past the Windows
  limit. The fmt step covers the workspace crates and skips `tools/` (its own step covers it).
- Unix-only code: every `std::os::unix` use, Unix socket path and Unix test is behind `#[cfg(unix)]`, with a
  `cfg(not(unix))` counterpart where the behaviour is needed (for example a no-op permission step). Crate-level doc
  comments come before `#![cfg(unix)]`, so the missing-docs lint still sees them.
- CI: a matrix job runs `scripts/check.sh` on Windows, macOS and Linux.

## Acceptance Criteria
- [ ] `scripts/check.sh` passes on Windows (Git Bash), macOS and Linux on the same commit
- [ ] Every `std::os::unix` and `cfg(unix)`-only item compiles on the other platforms, checked by clippy with `-D warnings`
- [ ] `.gitattributes` keeps text files LF in every checkout; `git status` is clean after a fresh Windows clone
- [ ] CI matrix job on the three platforms is green on `main`

## Design Notes
- Gating by `cfg` is preferred to `#[allow(dead_code)]` for code that really is platform-only; allows are used only where a
  test file's helpers exist for one platform-only test.
- The gate stays one command (`scripts/check.sh`). Platform differences go into the script only where the tool needs them
  (the rustfmt batching), never into a second gate.
- Work done so far on Windows (2026-12-03): the working-tree line-ending conversion, the batched rustfmt step, and the
  first Unix gating in `studyfrog-store`, `studyfrog-service` and `studyfrog-ui`. These are recorded in the CHANGELOG under
  `EPIC-089` once the gate passes.

## Dependencies
- EPIC-067 (benchmark rules) is unaffected; the benchmarks stay on the reference machine.
- EPIC-090 and EPIC-091 change the Unix-only runtime code this epic gates; the cfg gates here are the first step.

## Open Questions
- Whether the macOS CI job runs the full gate or only the build and tests (macOS runners are slower and billed).
- Whether `tools/speech-spike` joins the workspace fmt step or stays an out-of-workspace experiment.
