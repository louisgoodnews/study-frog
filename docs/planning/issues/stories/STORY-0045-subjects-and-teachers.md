---
id: STORY-0045
type: story
title: "Subjects and teachers"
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
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0045: Subjects and teachers

## User story

Subjects and teachers.

## Acceptance criteria

- [x] A teacher has subjects; a stack has subjects and its items inherit them

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner reviewed the app again and asked for a knowledge workspace: an item page, images, subjects, reports, an AI agent and more.

### Design Notes

Teachers and subjects live in subjects.toml; a stack names its subjects in its front matter; items inherit. Stored in _stack.toml and the index.
