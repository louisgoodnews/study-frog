---
id: GAP-002
type: gap
title: "Log levels cannot be changed in a running process"
status: open
resolution: null
priority: medium
area: logging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-001]
duplicate_of: null
references: [docs/decisions/DEC-0023-adopt-the-template-standard-crates.md]
commits: []
pull_requests: []
labels: [crate-logging, crate-cli]
created: 2026-12-03
updated: 2026-12-03
---

# GAP-002: Log levels cannot be changed in a running process

## Current state

`cli log parse` shows what a directive would do, but the level set at start-up is fixed for the
life of the process.

## Desired state

A developer can raise the level of one file in a running process through the cli crate, without a
restart.

## Impact

Diagnosing an intermittent fault means a restart with new settings, which can hide the fault.

## Resolution

Open. It needs a reload handle around the filter layer, and a control channel the cli can reach.
