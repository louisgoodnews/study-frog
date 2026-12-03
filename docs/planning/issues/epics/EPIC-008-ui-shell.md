---
id: EPIC-008
type: epic
title: "UI shell"
status: done
resolution: completed
priority: medium
milestone: MS-004
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m4, ui]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-008: UI shell

## Summary

First usable desktop app (ADR 0002: egui/eframe with our own pure update layer).

egui/eframe window, navigation, Elm-style `update(State, Msg) -> (State, Effects)`, stack browser, run setup and rehearsal screens.

## Acceptance criteria

- [x] App launches and opens a vault
- [x] User can create a stack, write a card, choose how to rehearse (any order, filters, schedule effect), rehearse with the keyboard and see it rescheduled
- [x] `update` layer is pure and unit-tested; the ui crate holds no business logic

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0016, STORY-0017.

### Dependencies

M3 exit; ADR 0002 accepted; studyfrog-service (ADR 0006).

### Open Questions

Accessibility and IME in egui: spike in TASK-0036; fallback is iced (ADR 0002).
