---
id: TASK-0379
type: task
title: "Remove the remaining update::bridge::in_place calls so the dispatch groups stop carrying about 54 KB each"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0378, TASK-0345, EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, scripts/measure/frame_sizes.py]
commits: []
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

- [ ] `update::bridge::in_place` has no callers (or each remaining caller is recorded with the reason in the Notes)
- [ ] Each group function's frame, and the rehearsal chain, measured with `scripts/measure/frame_sizes.py`
      (Linux debug rlib, DEC-0060), before and after; the chain sums are recorded
- [ ] `cargo test -p studyfrog-ui` passes at least as many tests as before (1,257 passed)
- [ ] `scripts/check.sh` passes; CHANGELOG names TASK-0379

## Resolution

Split on 2026-12-10 into TASK-0380 (rehearsal, 5 sites), TASK-0381 (vault, 10 sites) and TASK-0382 (families, browse and import, 41 sites, then delete bridge.rs). This task closes when all three are done.

When closed: the bridge call count before and after, the chain sums and the test count. When dropped: why.

## Notes

- Follow-up to TASK-0378, which left 56 bridge call sites and kept the rehearsal group's bridges.
- Work one callee at a time; build and test after each.
- Baseline (2026-12-10): 1,257 passed, 0 failed. Call sites: browse 2, families_a 5, families_b 3, families_c 6, families_d 6, families_e 5, families_f 7, families_g 4, import 3, rehearsal 5, vault 10. Many callees are thin by-value wrappers; home_ui, nav, setup and speech_choice need struct-update rewrites and their by-value callers changed too.
- Attempt 1 (agent, 2026-12-10) converted nothing: the scope needs several build and test cycles. Split it by group (rehearsal first, then vault, then families_a to g) in separate runs.
