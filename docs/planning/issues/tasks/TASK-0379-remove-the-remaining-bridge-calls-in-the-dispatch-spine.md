---
id: TASK-0379
type: task
title: "Remove the remaining update::bridge::in_place calls so the dispatch groups stop carrying about 54 KB each"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0378, TASK-0345, EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, scripts/measure/frame_sizes.py]
commits: [4d49cecd, 81115062, 611ed898]
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-10
updated: 2026-12-10
---

# TASK-0379: Remove the remaining update::bridge::in_place calls so the dispatch groups stop carrying about 54 KB each

## Description

`update::bridge::in_place` (DEC-0059) still has 56 call sites in `studyfrog_ui` (plus 11 `use super::bridge::in_place;` imports; the earlier figure of 67 counted both). Before TASK-0378 there were 75 uses counted the same way. Each bridged
group arm adds one `in_place` instance of about 54 KB to the chain, and the rehearsal group keeps all of its
bridges. Remove each call by converting its callee to `&mut State` (in place), the same way TASK-0378 did for the
seven functions, and delete `bridge.rs` when nothing calls it.

## Definition of done

- [x] `update::bridge::in_place` has no callers: `update/bridge.rs` and its docs page are deleted (TASK-0382)
- [x] Each group function's frame, and the rehearsal chain, measured with `scripts/measure/frame_sizes.py`
      (Linux debug rlib, DEC-0060), before and after; the chain sums are recorded (TASK-0380, TASK-0381, TASK-0382)
- [x] `cargo test -p studyfrog-ui` passes at least as many tests as before (1,257 passed)
- [x] `scripts/check.sh` passes; CHANGELOG names TASK-0379 (its line for TASK-0382 names this task too)

## Resolution

Done. The three children are done: TASK-0380 (rehearsal, commit 4d49cecd), TASK-0381 (vault, commit 81115062) and TASK-0382 (families, browse and import, commit 611ed898, which also deletes `update/bridge.rs`).

- Call sites: 56 removed in total, as the planning count said: 6 by TASK-0380 (5 in rehearsal, 1 in vault), 10 by TASK-0381 (9 in vault, 1 in import) and 40 by TASK-0382. After 611ed898 none remain and `update/bridge.rs` is gone.
- Chain sums, Linux debug rlib (DEC-0060): rehearsal 506,816 to 5,136 bytes (TASK-0380); vault 713,552 to 14,272 bytes (TASK-0381); families, browse and import 5,294,560 to 108,488 bytes (TASK-0382; 81,648 without the uncalled `nav::navigate`).
- Tests: `cargo test -p studyfrog-ui` 1,257 passed, 0 failed, at every step.

## Notes

- Follow-up to TASK-0378, which left 56 bridge call sites and kept the rehearsal group's bridges.
- Work one callee at a time; build and test after each.
- Baseline (2026-12-10): 1,257 passed, 0 failed. Call sites: browse 2, families_a 5, families_b 3, families_c 6, families_d 6, families_e 5, families_f 7, families_g 4, import 3, rehearsal 5, vault 10. Many callees are thin by-value wrappers; home_ui, nav, setup and speech_choice need struct-update rewrites and their by-value callers changed too.
- Attempt 1 (agent, 2026-12-10) converted nothing: the scope needs several build and test cycles. Split it by group (rehearsal first, then vault, then families_a to g) in separate runs.
