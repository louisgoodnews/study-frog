---
id: TASK-0378
type: task
title: "Convert the remaining by-value functions over 90 KB and the bridge callees to in-place updates"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-086, BUG-0064, TASK-0346, TASK-0345]
duplicate_of: null
references: [docs/decisions/DEC-0059-bridge-by-value-updates-in-the-dispatch-spine.md, docs/decisions/DEC-0060-start-task-0346-on-the-linux-frame-sizes.md, scripts/measure/frame_sizes.py]
commits: []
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

When closed: the before and after figures, the chain sums and the test count. When dropped: why.

## Notes

- Work one function at a time; build and test after each. The gate runs once on the final tree.
- Use `cargo clean` when free space is under 30 GB.
