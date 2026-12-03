---
id: TASK-0114
type: task
title: "Annotations as highlights and notes in a sidecar file"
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

# TASK-0114: Annotations as highlights and notes in a sidecar file

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

A small TOML sidecar `name.pdf.notes.toml` (ADR 0007 style) with page, rectangles, text and colour.

## Definition of done

- [x] The viewer can highlight a text selection and add a note to a point or a selection, in a few colours
- [x] Annotations are stored next to the PDF in a sidecar file in plain text, never inside the original, and survive a rename of the vault folder
- [x] An annotation remembers the page and the text it covers, so it can be found again if the PDF is replaced by a new revision of the same file
- [x] A list of the document's annotations lets the user jump to each, edit and delete it
- [x] Annotations are included in backups and in the search

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Writing the annotations into a copy of the PDF is TASK-0116.

### Dependencies

TASK-0112.
