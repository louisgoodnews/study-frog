---
id: STORY-0230
type: story
title: "Graph, Assistant and Classroom in the redesign style"
status: done
resolution: completed
priority: medium
epic: EPIC-073
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [de589161, 01b9a1a3, b4cea775, b9c33d4b]
pull_requests: []
labels: [m14, ui]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0230: Graph, Assistant and Classroom in the redesign style

## User story

Apply the redesign components to the Graph, Assistant and Classroom screens. Presentation only; the graph drawing and chat streaming code are not changed.

## Acceptance criteria

- [x] Graph, Assistant and Classroom use the redesign cards, rail and gradient headline
- [x] Canvas drawing, chat, classroom sessions and their actions are unchanged
- [x] Tooltips on every text button

## Resolution

### Verification note

Verified 2026-11-29 (EPIC-073, batch A): visual check at 1280 by 800 in light and dark (`--screenshot`); all criteria hold. APCA suite `tests/appearance_apca.rs` passes 6 of 6; `tests/text_button_tooltips.rs` passes 2 of 2 (every text button has a hover explanation).

## Notes

### Context

EPIC-073 (whole-app redesign with a new theme, violet to pink as the identity, all six accents kept; decided 2026-11-25).

### Design Notes

Colours come from palette_of / style_of, never literals. Contrast targets are those of tests/appearance_apca.rs (APCA, EPIC-036).
