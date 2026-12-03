---
id: STORY-0047
type: story
title: "Board for every item, drag and drop, export"
status: done
resolution: completed
priority: medium
epic: EPIC-021
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [2995baa3]
pull_requests: []
labels: [m8, ui]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0047: Board for every item, drag and drop, export

## User story

Board for every item, drag and drop, export.

## Acceptance criteria

- [x] Imports and the library card form add board cards
- [x] Cards can be dragged between columns

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner reviewed the app again and asked for a knowledge workspace: an item page, images, subjects, reports, an AI agent and more.

### Design Notes

The export moved into STORY-0050 (backups): the board and the calendar live only in the database, so a backup must carry them. Dragging already worked; cards are now draggable by their whole face. No export exists yet; this adds one.
