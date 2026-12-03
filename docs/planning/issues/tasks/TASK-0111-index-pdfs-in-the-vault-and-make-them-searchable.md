---
id: TASK-0111
type: task
title: "Index PDFs in the vault and make them searchable"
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
commits: [77d4ba42]
pull_requests: []
labels: [m9, pdf]
estimate: 5
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0111: Index PDFs in the vault and make them searchable

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

Schema v11 with a document table and a page-text table (full text search if the index already supports it, else a LIKE search with a limit).

## Definition of done

- [x] The scanner records every .pdf file anywhere under the vault folder (path, size, hash, page count, title) next to the Markdown files
- [x] The text of each page is extracted once, stored in the index and refreshed only when the file's hash changes
- [x] Global search finds a PDF by title and by text and shows the page of the hit (the Library lists PDFs in TASK-0121)
- [x] Large vaults do not slow down: extraction runs off the UI thread and a progress note is shown for a first scan
- [x] A schema migration adds the tables, and the migration test list is updated

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The backup already carries every vault file; check that a large PDF does not break it and mention the size in the summary.

### Dependencies

TASK-0110.
