---
id: STORY-0161
type: story
title: "Markdown Inline Card Syntax Scanner"
status: done
resolution: completed
priority: medium
epic: EPIC-054
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, md]
estimate: 5
created: 2026-11-13
updated: 2026-11-16
---

# STORY-0161: Markdown Inline Card Syntax Scanner

## User story

Parse inline Term :: Definition cards from markdown notes, indexing them into SQLite review queues while preserving clean note readability.

## Acceptance criteria

- [x] Scanner identifies Term :: Definition delimiter syntax within standard markdown notes
- [x] Virtual cards are generated and indexed into SQLite with source line number coordinates
- [x] Editing the source markdown note automatically updates or deletes the virtual cards

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Frictionless card capture directly while authoring notes without modal dialogs.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-054
