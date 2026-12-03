---
id: TASK-0106
type: task
title: "Stack due date and new items on the board"
status: done
resolution: completed
priority: medium
story: STORY-0039
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [9479ad8e]
pull_requests: []
labels: [m8, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0106: Stack due date and new items on the board

## Description

The owner found the setup convoluted, the home page and calendar mostly empty, and asked for evidence-based UX, calendar entries with reminders, stack due dates and new items on the board.

Stack due date and new items on the board.

## Definition of done

- [x] The create dialog takes an optional due date and reminders for a stack and puts a deadline on the calendar
- [x] Every item made in the dialog gets a card in the first board column, linked to its stack
- [x] A failed follow-up is reported without undoing the item

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

service::track::create_tracked.
