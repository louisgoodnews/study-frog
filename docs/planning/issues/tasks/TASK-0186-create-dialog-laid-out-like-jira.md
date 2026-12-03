---
id: TASK-0186
type: task
title: "Create dialog laid out like Jira's"
status: done
resolution: completed
priority: medium
story: STORY-0071
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [9b47a6bb]
pull_requests: []
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0186: Create dialog laid out like Jira's

## Description

The owner asked on 2026-11-02 (during the 0.3.0 work) to make the Create dialog easier to use, closer to Jira's Create dialog, and to give new items defaults.

Redesign the Create dialog after the owner's Jira screenshots: stack picker and type drop-down in the header, title as a large field, fields below.

## Definition of done

- [x] The top left of the dialog holds the parent stack (when one is available) and next to it the type to create as a drop-down
- [x] Title, description, priority, difficulty, tags and due date follow in Jira's order, and the dialog can be enlarged by dragging its edge
- [x] Create another and the Create button stay in the footer; the accessibility audit passes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.
