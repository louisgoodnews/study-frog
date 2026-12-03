---
id: TASK-0117
type: task
title: "Extract text into Markdown notes with a link back to the page"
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
estimate: 5
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0117: Extract text into Markdown notes with a link back to the page

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

Pure functions from page text blocks to Markdown, tested on generated PDFs.

## Definition of done

- [x] The text of a page, a page range or a selection becomes a Markdown note in a stack the user chooses
- [x] Headings are recovered from the outline or font sizes where possible, and paragraphs are rejoined across line breaks and hyphens
- [x] The note keeps a source link such as `source: documents/book.pdf#page=12`, and the item page shows it as a link that opens the viewer at that page
- [x] A PDF page shows which notes were made from it
- [x] Columns and non-Latin text are handled as far as the library allows, and the limits are listed in docs/specs/pdf.md

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Uses the existing create use case so the note lands on the board and in the index like any other.

### Dependencies

TASK-0110, TASK-0112.
