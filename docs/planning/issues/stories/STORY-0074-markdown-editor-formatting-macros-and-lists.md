---
id: STORY-0074
type: story
title: "Markdown editor, formatting, macros and lists"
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
commits: [e12662fb, d8b33b40, e2d9d562]
pull_requests: []
labels: [m11, ui, md]
estimate: 8
created: 2026-11-03
updated: 2026-11-13
---

# STORY-0074: Markdown editor, formatting, macros and lists

## User story

Make the Markdown editor and its preview complete enough that the user does not leave the app to format a note.

## Acceptance criteria

- [x] Tables can be written, previewed and inserted from the toolbar
- [x] Typing a macro such as {table} or {table:2x2} inserts its Markdown
- [x] Code blocks are highlighted by language, text can be underlined and coloured, and a note can show an automatic table of contents
- [x] Enter continues a list and the markers sit level with their text

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports.

### Design Notes

Tasks TASK-0197, TASK-0198, TASK-0214, TASK-0215 and TASK-0216, bugs BUG-0007 and BUG-0008.
