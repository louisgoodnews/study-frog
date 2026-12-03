---
id: TASK-0116
type: task
title: "Export an annotated copy and edit document properties"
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
commits: [d4793aaf]
pull_requests: []
labels: [m9, pdf]
estimate: 3
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0116: Export an annotated copy and edit document properties

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

Uses the standard annotation types so other readers display them.

## Definition of done

- [x] "Save a copy with annotations" writes highlights and notes into a new PDF that other readers show
- [x] Title, author and subject can be edited and are written to the copy
- [x] The sidecar is unchanged and the original is untouched

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Checked by opening the copy with a second tool in the test, where one is available.

### Dependencies

TASK-0114, TASK-0115.
