---
id: GAP-012
type: gap
title: "The workspace does not build on Windows, so the gate cannot run there"
status: resolved
resolution: delivered
priority: medium
area: build
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0319]
duplicate_of: null
references: [scripts/check.sh]
commits: []
pull_requests: []
labels: [tooling]
created: 2026-12-03
updated: 2026-12-07
---

# GAP-012: The workspace does not build on Windows, so the gate cannot run there

## Current state

`studyfrog-service` uses `std::os::unix` without a `cfg` guard (`src/backup.rs`), and `studyfrog-store` has a constant used only on Unix, which fails clippy. Clippy and the tests in `scripts/check.sh` therefore run only on Linux (CI).

## Desired state

Either the workspace builds and passes the gate on Windows, or the rules state that the gate needs Linux and the owner accepts this gap.

## Impact

On a Windows machine an agent cannot meet the rule that `scripts/check.sh` passes before a commit.

## Resolution

Resolved (2026-12-04). `cargo clippy --workspace --all-targets -- -D warnings` passes on Windows. Changes: `#[cfg(unix)]` on the unix-only constant, `set_private` and unix-only test files (the tests move below their crate docs), and a non-unix fallback for `set_private`. Unix-only tests (sockets, signals, shell scripts, permissions) are gated, so they run on Linux (CI) only. The Windows test run is not green: code that reads `/dev/urandom` (`create.rs`, `mcp_http.rs`), backslash paths written into TOML, and Unix process checks fail there. Those are separate gaps, to be filed (see BUG-0064 for the Windows stack overflow). The full Linux gate (`scripts/check.sh`) was not run here.

## Decision (2026-12-07)

Agents verify the Linux gate with a GitHub Actions `workflow_dispatch` run on the branch being checked, after `scripts/check.ps1` locally (DEC-0044).
