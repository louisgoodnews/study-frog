---
id: STORY-0082
type: story
title: "Export notes to PDF"
status: done
resolution: completed
priority: medium
epic: EPIC-026
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [66e87bb7]
pull_requests: []
labels: [m11, pdf, md, ui]
estimate: 8
created: 2026-11-04
updated: 2026-11-13
---

# STORY-0082: Export notes to PDF

## User story

Let the user hand a note, a selection or a stack to someone else, or print it, as a PDF made by StudyFrog itself.

## Acceptance criteria

- [x] A note, card or question, several chosen items, or a whole stack can be exported to one PDF file from the application, with the Markdown rendered as it is in the preview (headings, lists, tables, code, pictures, links, colour and underline)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner asked on 2026-11-04 for a new feature: notes can be exported to PDF, which needs a converter from Markdown to PDF.

### Design Notes

Tasks TASK-0228 to TASK-0232. StudyFrog can read, draw and edit PDFs (ADR 0010) but cannot yet write a new document from text; that writer and the Markdown layout are the new part.
