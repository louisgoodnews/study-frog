---
id: TASK-0382
type: task
title: "Remove the remaining bridge calls in the families, browse and import groups (41 sites) and delete bridge.rs"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0381]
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

# TASK-0382: Remove the remaining bridge calls in the families, browse and import groups (41 sites) and delete bridge.rs

## Description

Part of TASK-0379, last group: browse 2, families_a 5, families_b 3, families_c 6, families_d 6, families_e 5, families_f 7,
families_g 4, import 3 (41 sites). When the last call is gone, delete `update/bridge.rs` and its docs page, and add the
DEC-0059 dated note that the bridge no longer exists.

## Definition of done

- [ ] All 41 call sites removed; `update/bridge.rs` deleted with its docs page
- [ ] Group frames and the planner and rehearsal chains measured before and after (`scripts/measure/frame_sizes.py`, DEC-0060)
- [ ] `cargo test -p studyfrog-ui` passes at least 1,257 passed, 0 failed
- [ ] `scripts/check.sh` passes; CHANGELOG names TASK-0382; DEC-0059 gets a dated note

## Resolution

When closed: the call sites removed, the frames before and after, the test count. When dropped: why.

## Notes

- Part of TASK-0379 (split by group, 2026-12-10).
