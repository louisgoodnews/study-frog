---
id: TASK-0099
type: task
title: "Stack tree in the library and in run setup"
status: done
resolution: completed
priority: medium
story: STORY-0037
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [015d4bcb]
pull_requests: []
labels: [m8, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0099: Stack tree in the library and in run setup

## Description

Stack tree in the library and in run setup.

## Definition of done

- [x] The stack list is indented by nesting and an open stack lists the stacks inside it
- [x] Ticking a stack in the run setup includes the stacks inside it

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`SetupEdit::Stacks`. Items of a parent stack are only listed under the stack that owns them, not under its parent.

### Dependencies

TASK-0096.
