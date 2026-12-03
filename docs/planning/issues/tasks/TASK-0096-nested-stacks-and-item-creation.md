---
id: TASK-0096
type: task
title: "Nested stacks and one creation use case"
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
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0096: Nested stacks and one creation use case

## Description

Nested stacks and one creation use case.

## Definition of done

- [x] `service::create_more::create_item` creates a stack (top level or inside a stack), note, card or question, with tags; items without a stack are refused
- [x] The overview reports each stack parent and lists stacks in tree order
- [x] Counts and listings use the nearest stack, so inner items belong to the inner stack

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

A stack nests by living in a folder inside another stack folder (the existing ownership rule: nearest ancestor `_stack.md`); no format change. Existing orphan files still go to the Inbox.
