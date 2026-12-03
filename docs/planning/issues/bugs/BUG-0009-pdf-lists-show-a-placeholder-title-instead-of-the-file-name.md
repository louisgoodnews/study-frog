---
id: BUG-0009
type: bug
title: "PDF lists show a placeholder title instead of the file name"
status: fixed
resolution: fixed
severity: major
priority: medium
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [08c01e11]
pull_requests: []
labels: [m11, ui, pdf]
estimate: 2
created: 2026-11-03
updated: 2026-11-13
---

# BUG-0009: PDF lists show a placeholder title instead of the file name

## Observed behaviour

The owner sent a screenshot of the Home page's PDF card on 2026-11-03: two different PDFs are both listed as 'PowerPoint-Präsentation' with 48 and 63 pages, which says too little.

The PDF index stores the document title, else the file name. Presentation and word processors write a placeholder as the title, so different files look alike.

## Expected behaviour

- [x] Every list that shows a PDF names it by its file name (the Home card, the stack page, the search results and the viewer's header)
- [x] The title stored inside the file is added only when it says something: placeholders such as 'PowerPoint-Präsentation', 'Untitled' or the file's own name are left out
- [x] Two files with the same placeholder title can be told apart

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`pdf_names.rs` (pure): `file_name`, `is_placeholder` and `label`. The file name comes from the path the index already holds, so no analysis of the file is needed; the owner offered either the file name or analysing the PDF for its name. A first-page heading could be a later addition. Tests in `tests/pdf_names.rs`.
