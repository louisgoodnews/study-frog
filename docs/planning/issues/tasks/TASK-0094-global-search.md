---
id: TASK-0094
type: task
title: "Global search"
status: done
resolution: completed
priority: medium
story: STORY-0036
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [dbbf685e]
pull_requests: []
labels: [m8, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0094: Global search

## Description

Global search.

## Definition of done

- [x] Typing in the bar searches item titles across the vault (case-insensitive, prefix matches first, wildcards literal, at most 10)
- [x] Choosing a result, or pressing Enter for the first, opens it; Escape clears; stale answers are dropped

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`store::search_items`, `Effect::SearchItems`, `ChromeMsg::SearchResults`. Titles only: no body text or tags yet.

### Dependencies

TASK-0093.
