---
id: TASK-0380
type: task
title: "Remove the bridge calls in the rehearsal group (5 sites) and their callees"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0379, TASK-0378, EPIC-086]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, crates/studyfrog-ui/src/update/rehearsal.rs, scripts/measure/frame_sizes.py]
commits: []
pull_requests: []
labels: [ui, perf]
created: 2026-12-10
updated: 2026-12-10
---

# TASK-0380: Remove the bridge calls in the rehearsal group (5 sites) and their callees

## Description

Part of TASK-0379, first group. `update/rehearsal.rs` has 5 `update::bridge::in_place` call sites. Their callees still
take `State` by value: `setup::update`, `run_update::update`, `run_update::choice::update`,
`speech_choice::ptt::update`, `speech_choice::read_aloud::update`, `speech_choice::set`, and `home_ui` callers. Convert
each callee to `&mut State` in place (the pattern of TASK-0345 and TASK-0378), then remove the bridge call.

## Definition of done

- [ ] The 5 rehearsal-group bridge calls are removed; their callees take `&mut State`
- [ ] Frames of the rehearsal group and the rehearsal chain measured before and after (`scripts/measure/frame_sizes.py`, DEC-0060)
- [ ] `cargo test -p studyfrog-ui` passes at least 1,257 passed, 0 failed
- [ ] `scripts/check.sh` passes; CHANGELOG names TASK-0380

## Resolution

When closed: the call sites removed, the frames before and after, the test count. When dropped: why.

## Notes

- Part of TASK-0379 (split by group, 2026-12-10).
