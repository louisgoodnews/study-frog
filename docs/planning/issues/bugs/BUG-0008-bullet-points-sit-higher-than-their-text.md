---
id: BUG-0008
type: bug
title: "Bullet points sit higher than their text"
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
labels: [m11, ui]
estimate: 2
created: 2026-11-03
updated: 2026-11-13
---

# BUG-0008: Bullet points sit higher than their text

## Observed behaviour

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports.

In the preview and the rendered notes the list marker is higher than the text next to it (screenshot of the owner).

## Expected behaviour

- [x] In the preview the bullet, the number or the check box is level with the first line of its item, at every font size and for wrapped lines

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

`view/preview.rs` `list_item` draws the marker as a separate label in `horizontal_top` next to a vertical block with its own spacing and a different glyph size, so the two baselines differ. Draw the marker in the first line's row or give it the same font size and the item's top spacing. Check with a screenshot (`--screenshot`) and a layout test on the marker and the first line.

Built on 2026-11-03: the marker is now drawn in a row as tall as a paragraph's first line, with the same vertical centring (`view/preview.rs`). The cause was exactly that: paragraphs sit in rows at least as tall as a button with their text centred, the marker sat at the top. A layout test compares the marker's centre with its text's for bullets and numbers; it fails by 2.5 points on the old code.
