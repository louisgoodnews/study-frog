---
id: TASK-0119
type: task
title: "Extract pictures and page snapshots into the vault"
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
estimate: 3
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0119: Extract pictures and page snapshots into the vault

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

Reuses service::images and the Markdown image support.

## Definition of done

- [x] The pictures on a page can be saved into the vault's assets folder and inserted as Markdown images into a note
- [x] A rectangle of a page can be saved as a picture (for figures and formulas)
- [x] Names and de-duplication follow the existing picture rules and the 20 MB limit

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

A page snapshot is a render at a chosen scale cropped to the rectangle.

### Dependencies

TASK-0110, TASK-0112.
