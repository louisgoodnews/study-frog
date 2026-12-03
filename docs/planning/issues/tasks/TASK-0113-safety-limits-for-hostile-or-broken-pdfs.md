---
id: TASK-0113
type: task
title: "Safety limits for hostile or broken PDFs"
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
commits: [119c15c3, 77d4ba42]
pull_requests: []
labels: [m9, pdf]
estimate: 3
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0113: Safety limits for hostile or broken PDFs

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

Limits in the crate, isolation in the executor.

## Definition of done

- [x] Size, page count, object count and render time have limits, and a PDF over a limit is refused with a sentence that names the limit
- [x] A panic or a hang in the PDF library cannot take the window down: the work runs on the worker thread under a timeout
- [x] PDF JavaScript and launch actions never run, and links inside a PDF are not followed in this release
- [x] A small corpus of malformed files (truncated, looping page tree, huge image, bad xref) is tested

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Never write the original file; opening is read-only.

### Dependencies

TASK-0110.
