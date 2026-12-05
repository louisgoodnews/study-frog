---
id: GAP-010
type: gap
title: "2,534 top-level items have no doc comment or source page"
status: open
resolution: null
priority: medium
area: docs
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0321]
duplicate_of: null
references: [docs/rules/documentation.md, DEC-0022]
commits: []
pull_requests: []
labels: [tooling]
created: 2026-12-03
updated: 2026-12-03
---

# GAP-010: 2,534 top-level items have no doc comment or source page

## Current state

2,534 top-level items, mostly private helpers, have no `///` comment and therefore no page under `docs/src/`. They are listed as `doc` and `page` entries in `scripts/source/baseline.txt`.

## Desired state

Every top-level item has a `///` comment and a page (docs/rules/documentation.md). Write the comment, run `python3 scripts/source/pages.py`, and delete both baseline entries.

## Impact

Agents and readers cannot find what a private helper is for without reading its body.

## Resolution

Open.

## Progress (2026-12-05)

The missing doc comments and docs/src pages that the source check reported are added (37 comments,
162 pages). The items still exempt in the baseline stay open until their entries are removed (DEC-0028).
