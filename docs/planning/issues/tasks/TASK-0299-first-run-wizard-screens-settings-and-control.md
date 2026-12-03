---
id: TASK-0299
type: task
title: "Wizard screens after the vault, reopen from Settings, and wizard commands in the control protocol"
status: done
resolution: completed
priority: medium
story: STORY-0212
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [16f047d6, 918d27b7, 01b9a1a3, 5d5d85b5, 62f8e5e9]
pull_requests: []
labels: [m14, ui, tooling]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# TASK-0299: Wizard screens after the vault, reopen from Settings, and wizard commands in the control protocol

## Description

TASK-0297 and TASK-0298 provide the step model and the downloads; this task puts them on screen.

Screens for each step, the reopen path in Settings, and the two control commands for agents.

## Definition of done

- [x] Wizard screens after the vault, reusing the STORY-0206 panel
- [x] Remote-provider step is opt-in with a data-leaves-the-machine notice
- [x] Settings button reruns the wizard
- [x] `wizard status` and `wizard step` in the control protocol

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Follow the calm UI rules (`docs/specs/ui-calm.md`) and the theme tokens.

### Dependencies

- TASK-0297, TASK-0298.
