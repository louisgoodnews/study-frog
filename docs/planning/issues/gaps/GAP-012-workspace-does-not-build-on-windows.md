---
id: GAP-012
type: gap
title: "The workspace does not build on Windows, so the gate cannot run there"
status: open
resolution: null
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
updated: 2026-12-03
---

# GAP-012: The workspace does not build on Windows, so the gate cannot run there

## Current state

`studyfrog-service` uses `std::os::unix` without a `cfg` guard (`src/backup.rs`), and `studyfrog-store` has a constant used only on Unix, which fails clippy. Clippy and the tests in `scripts/check.sh` therefore run only on Linux (CI).

## Desired state

Either the workspace builds and passes the gate on Windows, or the rules state that the gate needs Linux and the owner accepts this gap.

## Impact

On a Windows machine an agent cannot meet the rule that `scripts/check.sh` passes before a commit.

## Resolution

Open.
