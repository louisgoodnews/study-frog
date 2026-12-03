---
id: TASK-0115
type: task
title: "Page operations to rotate, delete, reorder, merge and split into a new PDF"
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
estimate: 5
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0115: Page operations to rotate, delete, reorder, merge and split into a new PDF

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

This task is the whole of the owner's "edit" apart from annotations (TASK-0114): rotate, delete, reorder, merge, split. An editing library (lopdf or what the ADR chooses) behind the studyfrog-pdf crate.

## Definition of done

- [x] Pages can be rotated, deleted and reordered in a thumbnail view, with undo until the result is saved
- [x] Several PDFs can be merged, and a PDF can be split by page ranges
- [x] The result is always written as a new file the user names; the original is never changed
- [x] Highlights and notes follow the pages that move; the outline is not carried into the new file, and the limits are written in the docs (TASK-0122)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Keep the operations as pure functions from a document and a plan to bytes, so they can be tested with generated PDFs.

### Dependencies

TASK-0109, TASK-0110, TASK-0112.
