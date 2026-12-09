---
id: TASK-0378
type: task
title: "Convert the remaining by-value functions over 90 KB and the bridge callees to in-place updates"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-086, BUG-0064, TASK-0346, TASK-0345]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, docs/decisions/DEC-0060-start-task-0346-on-the-linux-frame-sizes.md, scripts/measure/frame_sizes.py]
commits: [8b68cffd]
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-09
updated: 2026-12-09
---

# TASK-0378: Convert the remaining by-value functions over 90 KB and the bridge callees to in-place updates

## Description

After TASK-0346 the largest by-value frames in `studyfrog_ui` are still about 80 to 96 KB each, and each call
through `update::bridge::in_place` (DEC-0059) still costs about 54 KB. Remaining, measured on the Linux debug rlib
at 2026-12-09 (DEC-0060):

- `vault_ui::started` 96,456
- `agent_types::progress::built` 95,208
- `agent_ui::update` 94,680
- `agent_run::prepared` 94,328 (grew from 80,920 because it calls `send_wiki` by value via an adapter)
- `agent_ui::calls::exam_group` 94,312
- `setup::case::update` 93,912
- `planner::update_one` 81,080 (on the planner chain)

## Definition of done

- [ ] Each function above has an in-place path (`&mut State`, returning effects) with a frame of 10,000 bytes or less
      (`scripts/measure/frame_sizes.py`, Linux debug rlib, DEC-0060); the by-value wrapper goes once its last
      by-value caller is gone
- [ ] The bridge instances (`update::bridge::in_place`) on the planner and rehearsal chains are replaced by direct
      in-place calls where the callee is converted; DEC-0059 gets a dated note
- [ ] No new function is over 100,000 bytes; no touched file is over 150 lines (scripts/source/baseline.txt may only go down)
- [ ] `cargo test -p studyfrog-ui` passes at least as many tests as before (1,257 passed at TASK-0346)
- [ ] `scripts/check.sh` passes; CHANGELOG names TASK-0378

## Resolution

Completed in 8b68cffd. The seven functions take `&mut State` and return only effects; each is 1,432 bytes
or less (was 81,080 to 96,456) on the Linux debug rlib (DEC-0060). Planner chain 212,056 -> 51,200 bytes; rehearsal
chain unchanged (its callees are not in scope). Eight bridge instances removed (DEC-0059 dated note). `cargo test -p
studyfrog-ui`: 1,257 passed, 0 failed. Full gate passed. Still large and out of scope: `folders_ui::open`, `canvas::ui::update`,
`library_ui::update`, `reading_test::update`, `stack_view_ui::update`, `setup::update`.

## Notes

### Measurements (TASK-0378)

Base commit 80746d26. rustc 1.99.1, LLVM 23.1.5 (`llvm-objdump`). Linux debug rlib, DEC-0060, `scripts/measure/frame_sizes.py`.
Frames in bytes, before -> after:

| Function | Before | After |
|---|---:|---:|
| `vault_ui::started` | 96,456 | 1,224 |
| `agent_types::progress::built` | 95,208 | 1,432 |
| `agent_ui::update` | 94,680 | 952 |
| `agent_run::prepared` | 94,328 | 584 |
| `agent_ui::calls::exam_group` | 94,312 | 568 |
| `setup::case::update` | 93,912 | 152 |
| `planner::update_one` | 81,080 | 712 |
| `planner::update` (wrapper, was by value) | 54,216 | 632 |

Chain sums (each function counted once in the filtered listing): planner (`planner::*`) 212,056 -> 51,200;
rehearsal (`rehearsal*`, without bridge closures) 244,224 -> 244,224 (unchanged, its callees are not converted).

Bridge instances removed: 8 (`Msg::Plan`, `Msg::Case`, `Msg::Profile`, `Msg::Agent`, and the four vault arms
`Started`, `VaultFolderPicked(Some)`, `OpenVaultClicked`, `OpenRecent`). The rehearsal group keeps its bridges, because
`setup::update`, `run_update`, the choice, speech and read-aloud updates are still by value.

Largest remaining functions (not in this task): `folders_ui::open` 81,336; `canvas::ui::update` 81,160;
`library_ui::update` 80,904; `reading_test::update` 80,744; `stack_view_ui::update` 80,744; `setup::update` 71,672
(rehearsal chain); `planner::apply::apply` 39,912 (already in place before this task).

Tests: `cargo test -p studyfrog-ui` 1,257 passed, 0 failed, before and after. Clippy `-D warnings` clean.

- Work one function at a time; build and test after each. The gate runs once on the final tree.
- Use `cargo clean` when free space is under 30 GB.
