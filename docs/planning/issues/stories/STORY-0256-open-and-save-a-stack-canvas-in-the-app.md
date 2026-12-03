---
id: STORY-0256
type: story
title: "Open and save a stack's canvas in the app"
status: done
resolution: completed
priority: medium
epic: EPIC-050
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [803f66cd, 207f6845, 1db518fe, b8cfb2b2, aa21565d]
pull_requests: []
labels: [m14, ui, app]
estimate: 5
created: 2026-11-29
updated: 2026-11-30
---

# STORY-0256: Open and save a stack's canvas in the app

## User story

Wire the existing canvas data to the app: load on open, save on change, and report failures. The drawing model, the TOML
format and the UI's interactions do not change. Writes use the same atomic-write helper as the other vault files.

## Acceptance criteria

- [x] Opening the Canvas screen for a stack loads its `_canvas.toml`; a stack without one shows an empty canvas with a create action that writes nothing until the first edit
- [x] Moving, linking, adding and removing nodes is saved to `_canvas.toml` atomically and is shown again after a restart (each edit is saved once on completion and reads back from the file in `tests/canvas_edit.rs` and `tests/canvas_file.rs`; the restart is a fresh load of the file, not a full app restart)
- [x] An unparseable `_canvas.toml` shows a readable error on the screen and is never overwritten
- [x] A failed save is reported in the notification centre and the in-memory layout is kept
- [x] Canvas edits can be undone with the vault's existing undo entries (verified at the service level: the undo of a saved move restores the previous file)
- [x] A test round-trips a canvas through the app's load and save functions (`tests/canvas_file.rs`); the screenshot name `canvas:<stack>` shows a loaded canvas in both themes (checked by looking at the light and dark screenshots of a two-node canvas)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The canvas data model and its TOML format exist in `studyfrog-graph` (`canvas.rs`: `parse_canvas_toml`,
`serialize_canvas_toml`), and the interactive canvas UI exists in `studyfrog-ui` (`canvas_types.rs`, `canvas_ui.rs`).
But the application never loads a stack's `_canvas.toml` into the Canvas screen, and never saves edits back. The only
code that sets the canvas state is the screenshot loader in `app_shot/canvas.rs`. Users therefore see the "FrogCanvas
not initialized" empty state for every stack. Found while closing STORY-0240 (2026-11-29).

### Design Notes

- Keep `studyfrog-graph` free of UI code; the load and save functions belong in the service layer, called from the UI.
- Save on each completed edit, not on every drag frame, so the file is not rewritten 60 times a second.
- Undo: follow the existing undo entries for vault edits if they cover canvas changes; otherwise state the gap in the report.

### Dependencies

- EPIC-050 (reopened for this story); STORY-0153 and STORY-0154 (done); STORY-0240 (done).

### Open Questions

- Resolved 2026-11-29 by the owner: the Canvas screen opens the last used stack, falling back to the first stack with a canvas. Canvas edits are undoable in the first release, using the existing undo entries.
