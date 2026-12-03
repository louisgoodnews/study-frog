---
id: BUG-0007
type: bug
title: "Enter in a list does not continue the list"
status: fixed
resolution: fixed
severity: major
priority: medium
story: STORY-0074
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e2d9d562]
pull_requests: []
labels: [m11, ui, md]
estimate: 3
created: 2026-11-03
updated: 2026-11-13
---

# BUG-0007: Enter in a list does not continue the list

## Observed behaviour

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports.

The Numbered button puts `1. ` at the start of the selected lines, and pressing Enter at the end of that line gives a plain new line: no `2.` follows, and the same for bullets.

## Expected behaviour

- [x] Enter at the end of a numbered item starts the next number (1., 2., 3.), of a bullet item the next bullet, of a task item the next unchecked box, keeping the indent
- [x] Enter on an empty item ends the list
- [x] Backspace at the start of an empty item removes the marker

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

The text edits are pure functions in `md_edit.rs` (`apply_cmd`); add an `on_enter` function that reads the current line and returns the new text and cursor, called from the editor's key handling before egui inserts the line break. Tests per list kind, nesting, the empty item and a selection.

Built on 2026-11-03: `md_lists.rs` (pure `on_enter` and `on_backspace`) is called from the editor's key handling (`view/md_editor/keys.rs`) before egui inserts the line break, and only when the edit is a list edit, so other lines keep the editor's own Enter and Backspace. Enter in the middle of an item splits it. Backspace at the end of an item with no text removes the marker. Tests in `tests/md_lists.rs` cover the pure edits and the real editor. Quotes are not continued (not asked for).
