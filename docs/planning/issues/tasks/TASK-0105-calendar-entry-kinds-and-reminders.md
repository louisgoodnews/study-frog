---
id: TASK-0105
type: task
title: "Calendar entry kinds and reminders"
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
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0105: Calendar entry kinds and reminders

## Description

The owner found the setup convoluted, the home page and calendar mostly empty, and asked for evidence-based UX, calendar entries with reminders, stack due dates and new items on the board.

Calendar entry kinds and reminders.

## Definition of done

- [x] An entry is a study session, task, appointment, exam or deadline with up to five reminders
- [x] Each reminder shows once as a toast and a notification while the app is open
- [x] The month grid fills the window with coloured chips and a coming-up list sits beside it

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Schema v8 (session.kind, session_reminder, reminder_fired); calendar::reminders is pure; the UI checks every 30 ticks.
