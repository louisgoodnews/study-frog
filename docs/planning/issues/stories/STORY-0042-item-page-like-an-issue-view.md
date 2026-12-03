---
id: STORY-0042
type: story
title: "Item page like an issue view"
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

# STORY-0042: Item page like an issue view

## User story

Item page like an issue view.

## Acceptance criteria

- [x] One page shows and edits a stack, card, note or question with its answers, tags, links, description and fields in a side panel

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner reviewed the app again and asked for a knowledge workspace: an item page, images, subjects, reports, an AI agent and more.

### Design Notes

The item page is view/editor.rs with view/item_details.rs; stacks edit their description and body on the same page. Replaces the editor screen; Markdown everywhere.
