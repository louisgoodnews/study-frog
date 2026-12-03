---
id: TASK-0001
type: task
title: "Convert to Cargo workspace"
status: done
resolution: completed
priority: medium
story: STORY-0001
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m0, tooling]
estimate: 1
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0001: Convert to Cargo workspace

## Description

Part of STORY-0001.

Convert to Cargo workspace.

## Definition of done

- [x] Root manifest is a virtual workspace with shared deps, package metadata and lints
- [x] Hello-world package removed

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

resolver 3, edition 2024, `[workspace.dependencies]` lists internal crates; third-party versions pinned at first use.

### Dependencies

Parent story STORY-0001.
