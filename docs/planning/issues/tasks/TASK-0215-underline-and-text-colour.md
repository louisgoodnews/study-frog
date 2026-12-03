---
id: TASK-0215
type: task
title: "Underline and text colour"
status: done
resolution: completed
priority: medium
story: STORY-0074
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [178e8158]
pull_requests: []
labels: [m11, ui, md]
estimate: 3
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0215: Underline and text colour

## Description

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports. The owner answered the open questions the same day (recorded below).

Two of the owner's formatting wishes that Markdown has no syntax for.

## Definition of done

- [x] Underline and a text colour (from a small palette that works in both themes) can be applied from the toolbar and with {color:NAME}
- [x] The preview draws them, and the file keeps them as the HTML of TASK-0197
- [x] Colours are never the only carrier of meaning in the app's own screens

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Done as `hue.rs` (the six names and values) and `theme_hue.rs` (a shade per theme, the text colour under high contrast), tested for contrast on every background. {color:NAME} comes with the macros (TASK-0198).

Palette as plain data with names (red, orange, green, blue, purple, grey) and a value per theme. The span's style is parsed with a whitelist; anything else is shown as typed.

### Dependencies

TASK-0197.
