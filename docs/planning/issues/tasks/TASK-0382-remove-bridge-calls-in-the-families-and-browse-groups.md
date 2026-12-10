---
id: TASK-0382
type: task
title: "Remove the remaining bridge calls in the families, browse and import groups (41 sites) and delete bridge.rs"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: [TASK-0381]
blocks: []
relates_to: [TASK-0379, TASK-0378, EPIC-086]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, scripts/measure/frame_sizes.py]
commits: [611ed898]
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

- [x] All call sites removed (40 in the tree, not 41: browse 2, families_a 5, families_b 3, families_c 6, families_d 6, families_e 5, families_f 7, families_g 4, import 2); `update/bridge.rs` deleted with its docs page
- [x] Group frames and the planner and rehearsal chains measured before and after (`scripts/measure/frame_sizes.py`, DEC-0060)
- [x] `cargo test -p studyfrog-ui` passes at least 1,257 passed, 0 failed
- [x] `scripts/check.sh` passes; CHANGELOG names TASK-0382; DEC-0059 gets a dated note

## Resolution

Done in commit 611ed898 (refactor(ui): remove the remaining bridge calls and delete bridge.rs).

- Call sites: 40 removed (the tree had 40, not 41; TASK-0381 counted the same). Before 40, after 0. `update/bridge.rs` and `docs/src/studyfrog_ui/update/bridge/` are deleted. Two by-value helpers outside the groups were removed or made in place with their callers: `pdf_ui::open_in_place` (folded into `open`), `import_ui::add_from_type_in_place` (folded into `add_from_type`).
- Frames, Linux debug rlib (DEC-0060), base 8a44fef5, rustc 1.99.1, LLVM 23.1.5. Chain sum (group functions, bridge instances and closures, and the callees they reach, each counted once): 5,294,560 to 108,488 bytes, 218 to 137 functions. The 40 bridge instances 2,147,856 to 0; their closure bodies 540,992 to 0; the group functions themselves 11,624 to 11,976. `nav::navigate` (26,840) stays in the after sum: no caller is left, so it can be deleted in a follow-up; without it the sum is 81,648.
- Tests: `cargo test -p studyfrog-ui` 1,257 passed, 0 failed, 4 ignored, as before. Test files changed only for the new signatures; two by-value helpers for them live in `tests/common/` (`match_ui.rs`, `jobs.rs`). No test removed or weakened.
- Gate: `scripts/check.sh` ends with `check: all gates passed`.

## Notes

- Part of TASK-0379 (split by group, 2026-12-10).
