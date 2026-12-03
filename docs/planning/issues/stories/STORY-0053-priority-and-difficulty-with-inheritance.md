---
id: STORY-0053
type: story
title: "Priority and difficulty with inheritance"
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
created: 2026-10-31
updated: 2026-11-13
---

# STORY-0053: Priority and difficulty with inheritance

## User story

Priority and difficulty with inheritance.

## Acceptance criteria

- [x] Stacks, notes, cards and questions have a priority from lowest to highest
- [x] Stacks have a difficulty; items inherit the priority and difficulty of the parent stack unless they set their own
- [x] Priority affects the order and the suggestion rate in rehearsal runs

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner asked for this after reviewing the app on 2026-10-30.

### Design Notes

Front-matter keys priority and difficulty (schema v9); inheritance in store::traits; ordering in the rehearsal queue. Stored in the front matter and the stack settings; used by the queue builder.
