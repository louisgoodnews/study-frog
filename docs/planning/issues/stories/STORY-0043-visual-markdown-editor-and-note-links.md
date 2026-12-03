---
id: STORY-0043
type: story
title: "Visual Markdown editor and note links"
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
commits: [df1d8be3]
pull_requests: []
labels: [m8, ui]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0043: Visual Markdown editor and note links

## User story

Visual Markdown editor and note links.

## Acceptance criteria

- [x] New notes open a full visual Markdown editor
- [x] Cards and questions can link to notes and the reverse, with backlinks

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner reviewed the app again and asked for a knowledge workspace: an item page, images, subjects, reports, an AI agent and more.

### Design Notes

view/md_editor.rs (toolbar, Write/Split/Preview) and md_edit.rs (pure commands); the Create dialog uses it for every text area and widens for notes; backlinks via store::linking_to. Depends on STORY-0042.
