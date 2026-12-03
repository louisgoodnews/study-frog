---
id: TASK-0127
type: task
title: "Notification center panel"
status: done
resolution: completed
priority: medium
story: STORY-0055
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [ed0ac209]
pull_requests: []
labels: [m10, ui]
estimate: 5
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0127: Notification center panel

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Build the panel on top of the records: actions per row, bulk actions in the header, filters and the unread badge.

## Definition of done

- [x] Mark read and unread for one and for all, delete one, clear all
- [x] Filter by unread and by errors; group by day
- [x] A notification with a target opens it when clicked
- [x] The bell badge shows the unread count and the panel passes the accessibility audit

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`view/notifications.rs`: filter chips (All, Unread, Errors), 'Mark all read' and 'Clear all', the list grouped under Today, Yesterday and the date, each row with its time, 'Mark read' or 'Mark unread' and 'Delete' (named with the message for screen readers); a notification with a target is a link that opens it, marks it read and closes the panel. Reminders carry the calendar as their target. Not seen in a real window; tested headless with the accessibility audit.

### Dependencies

The records task of this story.
