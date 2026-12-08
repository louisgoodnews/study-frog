---
id: TASK-0375
type: task
title: "Split the gate per OS: Windows pins Git Bash, Linux gate dispatched from a script"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-012]
duplicate_of: null
references: [scripts/check.ps1, scripts/gate-linux.ps1, docs/rules/testing.md, .github/workflows/ci.yml, docs/decisions/DEC-0044-agents-verify-the-linux-gate-with-ci-dispatch.md]
commits: [afea666c, 48e0a69a]
pull_requests: []
labels: [tooling]
created: 2026-12-08
updated: 2026-12-08
---

# TASK-0375: Split the gate per OS

## Description

The team has no Linux machine for now. The Windows gate (`scripts/check.ps1`) and the Linux gate (`ci.yml` on GitHub's Ubuntu runners, DEC-0044) must be separate, with each one's coverage stated.

Changes:

- `scripts/check.ps1` runs the two bash checks (`check-deps.sh`, `check-impls.sh`) through Git Bash at its standard path, and falls back to `bash` only when Git Bash is not installed. A bare `bash` on Windows can be the WSL launcher.
- `scripts/gate-linux.ps1` dispatches `ci.yml` for a pushed feature branch and prints the run to check. It refuses `main`, detached HEAD and a dirty working tree.
- `docs/rules/testing.md` states the split: Windows runs `check.ps1` (necessary, not sufficient), the Linux gate runs only in CI, and the `cfg(unix)` code and Unix-only tests are covered only by the Linux gate.

Measured on the Windows machine (2026-12-08):

- The Linux-target clippy (`cargo clippy --target x86_64-unknown-linux-gnu`) cannot run here: `libsqlite3-sys` needs a Linux C cross-compiler. So Windows cannot lint the 68 `cfg(unix)` references, and the Linux gate is the only check for them.

## Definition of done

- [x] `check.ps1` uses Git Bash; both bash checks pass through it
- [x] `gate-linux.ps1` added; refusal paths checked (dirty tree)
- [x] `docs/rules/testing.md` documents the split
- [x] `scripts/check.ps1` passes end to end on Windows (2026-12-08, all gates passed)
- [x] A `gate-linux.ps1` dispatch passes on `ci.yml` for a pushed branch (run ID and head commit recorded here)

## Resolution

- CI dispatch `ci.yml` run `48030751952` on `task-0375-linux-gate` at `48e0a69a`: success (17m4s). The branch was deleted after this record.
- Local Linux gate in WSL (Ubuntu, Rust 1.99.1), `scripts/check.sh` on the same commit `48e0a69a`: `check: all gates passed`.
- Windows gate `scripts/check.ps1` on `main` at `48e0a69a`: `check: all gates passed`.

## Notes

- `gate-linux.ps1` was checked for parse errors and its refusal of a dirty tree, then dispatched for real (see Resolution). The dispatch needs a pushed feature branch, not `main` (DEC-0044).
- Cross-target clippy (`--target x86_64-unknown-linux-gnu`) cannot run on Windows: `libsqlite3-sys` needs a Linux C cross-compiler.
