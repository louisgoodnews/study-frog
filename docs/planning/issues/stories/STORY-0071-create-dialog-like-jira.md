---
id: STORY-0071
type: story
title: "Create dialog like Jira"
status: done
resolution: completed
priority: medium
epic: EPIC-023
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [637b4e1e, 9b47a6bb]
pull_requests: []
labels: [m10, ui]
estimate: 8
created: 2026-11-02
updated: 2026-11-13
---

# STORY-0071: Create dialog like Jira

## User story

The Create dialog is hard to use. Redesign it after the owner's Jira screenshots and give new items sensible defaults.

## Acceptance criteria

- [x] A new item without a priority or difficulty gets medium and difficult
- [x] The Create dialog is laid out like Jira's: parent stack and type drop-down at the top left, then the fields
- [x] Multi-line fields are Markdown editors that can be enlarged by dragging

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner asked on 2026-11-02 (during the 0.3.0 work) to make the Create dialog easier to use, closer to Jira's Create dialog, and to give new items defaults.

### Design Notes

Header: the stack the item goes into (a drop-down listing the stacks, when there is one) and, next to it, the type (Card, Note, Question, Stack) as a drop-down, with minimise-free window buttons: enlarge and close. Below: the title as a large borderless field, then the description editor, then the rest as labelled fields. The dialog and the editors grow when dragged by their lower right corner. Footer: Create another and the primary Create button.

Tasks: TASK-0185, TASK-0186, TASK-0187.
