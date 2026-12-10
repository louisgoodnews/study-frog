---
id: TASK-0381
type: task
title: "Remove the bridge calls in the vault group (10 sites) and their callees"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0380]
blocks: []
relates_to: [TASK-0379, TASK-0378, EPIC-086]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, scripts/measure/frame_sizes.py]
commits: []
pull_requests: []
labels: [ui, perf]
created: 2026-12-10
updated: 2026-12-10
---

# TASK-0381: Remove the bridge calls in the vault group (10 sites) and their callees

## Description

Part of TASK-0379, second group. `update/vault.rs` has 10 `update::bridge::in_place` call sites (the vault and settings
groups). Convert each by-value callee to `&mut State` in place, then remove its bridge call.

## Definition of done

- [ ] The 10 vault-group bridge calls are removed; their callees take `&mut State`
- [ ] Frames of the vault group and its chain measured before and after (`scripts/measure/frame_sizes.py`, DEC-0060)
- [ ] `cargo test -p studyfrog-ui` passes at least 1,257 passed, 0 failed
- [ ] `scripts/check.sh` passes; CHANGELOG names TASK-0381

## Resolution

When closed: the call sites removed, the frames before and after, the test count. When dropped: why.

## Notes

- Part of TASK-0379 (split by group, 2026-12-10).
