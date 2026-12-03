---
id: TASK-0121
type: task
title: "Add, link and organise PDFs"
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

# TASK-0121: Add, link and organise PDFs

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

PDFs live inside the vault folder (owner's decision, 2026-10-31), so the vault stays self-contained and backups complete. The scanner indexes every .pdf under the vault, so PDFs the user already keeps there are found without being moved; Add PDF copies a file into the chosen stack folder.

## Definition of done

- [x] "Add PDF…" in the Create menu and the Library copies a file into the chosen stack folder
- [x] The Library shows PDFs in their stack with a pdf label and the page count; they can be renamed and moved with the stack
- [x] A Markdown link or image-style reference to a PDF with `#page=N` opens the viewer at that page (an image-style reference is shown as a link)
- [x] The home page lists the PDFs that changed most recently; the board needs no change

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

No move or delete of PDFs outside the vault.

### Dependencies

TASK-0111, TASK-0112.
