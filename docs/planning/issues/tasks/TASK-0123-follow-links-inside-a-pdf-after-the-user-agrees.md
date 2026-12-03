---
id: TASK-0123
type: task
title: "Follow links inside a PDF after the user agrees"
status: done
resolution: completed
priority: medium
story: STORY-0054
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [865c9b37]
pull_requests: []
labels: [m9, pdf]
estimate: 3
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0123: Follow links inside a PDF after the user agrees

## Description

The owner asked on 2026-10-31 for links inside a PDF to be followed with the user's approval, and for the PDF feature to be released as version 0.2.0.

Reads the link annotations of the shown page together with its words and handles the click in the viewer.

## Definition of done

- [x] Links on a page that lead to another page of the file are followed with one click
- [x] A link to a web or mail address is offered with the address shown and is opened only after the user presses Open
- [x] Other kinds of link action (launch, JavaScript, files, other schemes) are never run and the user is told
- [x] Link areas are outlined on the page and tested with named destinations as well as direct ones

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Only http, https and mailto are ever offered; nothing is opened without the click on Open.

### Dependencies

TASK-0112.
