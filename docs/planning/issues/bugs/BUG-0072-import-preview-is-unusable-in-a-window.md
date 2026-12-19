---
id: BUG-0072
type: bug
title: "The import preview overflows the window, so it cannot be used"
status: fixed
resolution: fixed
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
commits: [ee77430d, 0c178e13, 3f09cf18, ec05ec94, f5174bb9, 58db7b3f]
pull_requests: []
labels: [ui, import, preview]
created: 2026-12-15
updated: 2026-12-19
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

Fixed. The dialog is narrower than the window and has Source and Preview tabs (`ee77430d`). With a path set, the Source pane is one card and fits a 1600x900 window (`0c178e13`, checked in a running window). The Preview tab has its own accessible name (`3f09cf18`, DEC-0072), merged to `main` in `58db7b3f` on 2026-12-17. Still open: the Preview pane's scrolling has not been checked in a running window, because `ctl` cannot send the pointer input it needs.

Checked on 2026-12-15 in a running window (1600x900, scratch vault and scratch home, `studyfrog ctl`):
the Source pane fits the window with its text whole, and the dialog's Import and Cancel buttons are inside it.
The Preview pane could not be opened through ctl: the tab and the button are both labelled "Preview", and
`ctl ui click` refuses an ambiguous label. Scrolling needs pointer input, which the CLI cannot send, and no
pointer tool is installed on this Wayland session. Both remain open. Opening the preview from ctl needs the
tab or the button to get a label that is not the other's.

Fixed on `fix/bug-0072-ctl-preview-label`: the Preview tab keeps its visible text but gets the accessible
name `Preview pane` (`widget_info`, the same mechanism the codebase uses for other widgets), so the Preview
button is the only widget labelled `Preview` and `ctl ui click Preview` opens the preview. The visible text
and the tests' labels are unchanged. The new test `transfer_preview_label_ui.rs` checks the single label and
that the click asks for the preview; it fails on the code before this change. Checked on 2026-12-16 in a running window (1600x900, scratch vault and scratch home): `ctl ui find Preview`
lists one button, `ctl ui click Preview` opens the preview, and `ui tree` shows the Preview pane with its duplicate
choices. Still open: the Preview pane's scrolling, which needs pointer input the CLI cannot send, so the item stays
`in-progress`.

Closed on 2026-12-19 in a running window (1600x900, scratch vault, `studyfrog ctl`): the open check is done. A 200-row CSV import opens the Preview pane inside the window with nothing clipped at the left edge. `ui scroll "How the file is read (CSV)" down 600` scrolls the pane as one: the row list, column mapping, sample rows and the Import button come into view, with a scrollbar on the right. The Preview tab is labelled `Preview pane` (`3f09cf18`), so `ui click Preview` opens it. Scrolling the row list on its own is not reachable by label, because its rows have no accessible names; the whole pane scrolls, which is the behaviour the bug asks for.
