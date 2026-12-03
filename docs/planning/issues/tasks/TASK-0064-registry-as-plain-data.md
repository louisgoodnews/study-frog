---
id: TASK-0064
type: task
title: "Registry as plain data"
status: done
resolution: completed
priority: medium
story: STORY-0030
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [97fb109b]
pull_requests: []
labels: [m8, ext]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0064: Registry as plain data

## Description

Registry as plain data.

## Definition of done

- [x] `Registry` is two Vecs; registration refuses malformed or repeated ids and importers without extensions
- [x] Importers are found by file extension, first registered wins

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-ext::registry`, property-tested.

### Dependencies

TASK-0063.
