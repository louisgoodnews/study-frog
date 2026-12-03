---
id: GAP-009
type: gap
title: "718 source files are over the 150-line limit"
status: open
resolution: null
priority: medium
area: code
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0321]
duplicate_of: null
references: [docs/rules/principles.md, DEC-0022]
commits: []
pull_requests: []
labels: [tooling]
created: 2026-12-03
updated: 2026-12-03
---

# GAP-009: 718 source files are over the 150-line limit

## Current state

718 `.rs` files are longer than 150 lines (the largest about 250). They are listed as `lines` entries in `scripts/source/baseline.txt`, which lets none of them grow.

## Desired state

Every `.rs` file has at most 150 lines (principle 9) and the `lines` entries are gone. Split a file into a module directory when it has more than one purpose.

## Impact

Long files are harder to review and to keep single-purpose. Until each is split, any change to it must not add lines.

## Resolution

Open.
