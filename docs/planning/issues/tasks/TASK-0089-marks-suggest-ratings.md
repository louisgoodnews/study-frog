---
id: TASK-0089
type: task
title: "The user marks suggest ratings"
status: done
resolution: completed
priority: medium
story: STORY-0035
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [502e0b13]
pull_requests: []
labels: [m6, followup]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0089: The user marks suggest ratings

## Description

An open flag from STATUS.md.

The user marks suggest ratings.

## Definition of done

- [x] Marked difficult and rated Good or Easy suggests Hard; marked easy and rated Good suggests Easy
- [x] The mark wins over reading speed; low ratings are never softened

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`rehearsal::reading::suggest_from_mark`. Marks still do not change the schedule by themselves: applying a suggestion is the user click (TASK-0083).
