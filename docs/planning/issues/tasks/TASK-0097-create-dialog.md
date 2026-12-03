---
id: TASK-0097
type: task
title: "Create dialog"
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

# TASK-0097: Create dialog

## Description

Create dialog.

## Definition of done

- [x] The top bar Create button opens a modal with kind tabs (Stack, Card, Note, Question), title, text fields per kind, parent stack picker, tags, Create another and Create
- [x] Missing input is explained in the dialog; a refusal from the vault keeps what was typed; Escape, the cross, Cancel and a click outside close it
- [x] A new stack is opened after it is made; Create another keeps kind, stack and tags

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`ui::modal` (update), `modal_types`, `view::modal` (egui Modal). The old Create dropdown and the inline new-stack form are gone; study sessions and board cards are made on their own screens.

### Dependencies

TASK-0096.
