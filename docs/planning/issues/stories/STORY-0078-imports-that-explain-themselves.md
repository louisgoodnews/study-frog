---
id: STORY-0078
type: story
title: "Imports that explain themselves"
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
commits: [e12662fb]
pull_requests: []
labels: [m11, ui, store, docs]
estimate: 5
created: 2026-11-03
updated: 2026-11-13
---

# STORY-0078: Imports that explain themselves

## User story

Make importing less of a guess: tell the user what is expected and cope with the files people really have.

## Acceptance criteria

- [x] CSV files with other column layouts can be imported by mapping their columns
- [x] The import dialog says which layout and format each importer reads, with an example

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports.

### Design Notes

Tasks TASK-0208 and TASK-0209.
