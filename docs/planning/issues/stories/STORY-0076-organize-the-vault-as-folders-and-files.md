---
id: STORY-0076
type: story
title: "Organize the vault as folders and files"
status: done
resolution: completed
priority: medium
epic: EPIC-026
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e12662fb, d8b33b40, c3a1b818]
pull_requests: []
labels: [m11, ui, store]
estimate: 8
created: 2026-11-03
updated: 2026-11-13
---

# STORY-0076: Organize the vault as folders and files

## User story

Offer two views of the same vault: the folders and files as they are on disk, and the items as StudyFrog understands them.

## Acceptance criteria

- [x] A Folders view shows the vault's folders and files and lets the user create, rename, move and delete them
- [x] An Items view shows the items as they are, as now, and the two views are told apart in the navigation

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports.

### Design Notes

Tasks TASK-0202 to TASK-0204. Depends on STORY-0079: the owner decided on 2026-11-03 that folders are only folders unless marked as stack folders, and that items can be referenced by several stacks.
