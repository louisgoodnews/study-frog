---
id: TASK-0118
type: task
title: "Detect scanned pages and say so"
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
commits: [24df92f9]
pull_requests: []
labels: [m9, pdf]
estimate: 2
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0118: Detect scanned pages and say so

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

A cheap check on the extracted text and the page's pictures.

## Definition of done

- [x] A page with no extractable text is marked as an image-only page in the viewer and the index
- [x] Extraction and search say that such pages have no text instead of silently finding nothing
- [x] The docs state that OCR is deferred and not part of this story

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

OCR is deferred by the owner (see EPIC-022); a later story can feed the same pages to an OCR engine.

### Dependencies

TASK-0110.
