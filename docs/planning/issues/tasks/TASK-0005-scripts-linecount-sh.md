---
id: TASK-0005
type: task
title: "scripts/linecount.sh"
status: done
resolution: completed
priority: medium
story: STORY-0002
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

# TASK-0005: scripts/linecount.sh

## Description

Part of STORY-0002.

scripts/linecount.sh.

## Definition of done

- [x] Lists `.rs` files over the limit (default 250), exit 1 if any
- [x] Locale-independent

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Counts per file rather than parsing `wc` totals (found a locale bug during demo).

### Dependencies

Parent story STORY-0002.
