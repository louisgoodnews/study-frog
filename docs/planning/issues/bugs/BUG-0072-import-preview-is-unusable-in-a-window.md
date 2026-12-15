---
id: BUG-0072
type: bug
title: "The import preview overflows the window, so it cannot be used"
status: in-progress
resolution: null
priority: medium
severity: major
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [ee77430d, 0c178e13]
pull_requests: []
labels: [ui, import, preview]
created: 2026-12-15
updated: 2026-12-15
---

# BUG-0072: The import preview overflows the window, so it cannot be used

## Observed behaviour

When importing, the preview screen does not fit the window. The text is clipped at the left edge,
and the table cannot be scrolled, so most of the rows and columns cannot be reached.

## Expected behaviour

The preview is a smaller modal with a tabbed view and scrollable frames. Every part of the
preview can be reached by scrolling, and nothing is clipped at the window edge.

## Steps to reproduce

1. Open an import (for example a CSV or a vault) so that the preview opens.
2. Look at the preview: it is wider than the window, its left text is cut off, and the table has
   no scrollbar.

## Environment

- Commit or version: main at ca976582
- OS / toolchain: Linux, desktop

## Root cause

Not yet diagnosed. Candidate locations, to verify before changing them:

- `crates/studyfrog-ui/src/view/modal.rs`: the Import modal uses a fixed width of 720.
- `crates/studyfrog-ui/src/view/modal_transfer_import.rs`: the import preview.
- `crates/studyfrog-ui/src/view/modal_transfer_preview.rs`: its `ScrollArea`.
- `crates/studyfrog-ui/src/view/modal_import.rs` and `modal_csv.rs`: the import dialogs.

## Resolution

In progress. The dialog is narrower than the window and has Source and Preview tabs (`ee77430d`). With a path set, the Source pane is one card and fits a 1600x900 window (`0c178e13`, checked in a running window). Still open: the Preview pane's scrolling has not been checked in a running window.
