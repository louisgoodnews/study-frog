---
id: TASK-0027
type: task
title: "Vault scanner"
status: done
resolution: completed
priority: medium
story: STORY-0012
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d6047d2c]
pull_requests: []
labels: [m2, store, md]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0027: Vault scanner

## Description

Single crate doing file I/O.

Vault scanner.

## Definition of done

- [x] Walks the vault, parses every `.md`, returns items plus per-file errors
- [x] Corrupt files reported, not fatal
- [x] Duplicate ids reported on both files

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Sequential: 10k notes parse in ~280 ms, so no parallelism. Stack ownership by nearest `_stack.md` folder; inbox stack (uid 0) for orphans; spec: docs/specs/storage-schema.md.

### Dependencies

TASK-0020, TASK-0021, TASK-0025.
