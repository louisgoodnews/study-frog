---
id: TASK-0344
type: task
title: "Convert the four largest frames on the worst update chains to in-place updates"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: [TASK-0345]
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/research/state-size-options.md, docs/decisions/DEC-0058-start-task-0344-on-the-linux-frame-sizes.md, crates/studyfrog-ui/src/planner.rs, crates/studyfrog-ui/src/update/rehearsal.rs, crates/studyfrog-ui/src/run_update.rs, crates/studyfrog-ui/src/view/wizard/update.rs]
commits: []
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-07
updated: 2026-12-09
---

# TASK-0344: Convert the four largest frames on the worst update chains to in-place updates

The research note (`docs/research/state-size-options.md`) found the largest by-value frames on the two worst
update chains: `planner::exam_sched::update_impl::update` (179,616 bytes), `view::wizard::update::update`
(159,968), `run_update::update` (148,016) and `run_update::choice::update` (120,208). Each takes `State` by value
and returns it. The in-place pattern is already used by TASK-0335 (for example `homework_apply::apply` at 7,664
bytes and `library_bulk::apply::apply` at 4,528).

## Method

For each function, move its state changes into an `apply` function that takes `&mut State` and returns only the
effects. The by-value wrapper stays for callers that have not been converted, and is itself converted when its last
by-value caller is gone. Behaviour does not change. Measure with the TASK-0342 script before and after.

## Acceptance criteria

- [ ] Each of the four functions has an in-place `apply` path. Its frame, by the TASK-0342 script, is 10,000 bytes
      or less (measured on the debug rlib built from the commit of this change)
- [ ] `cargo test -p studyfrog-ui` passes at least as many tests as before this change (51 of 52 at the last
      recorded run; the one failing path-separator test is GAP-012 and is unchanged)
- [ ] The worst planner chain, recomputed with the same script (planner chain in the research note), drops by at
      least 150,000 bytes
- [ ] Each file touched stays at 150 lines or fewer, or is split
- [ ] A changelog line under `## [Unreleased]` names TASK-0344

## Notes

Unblocked on 2026-12-09 by DEC-0058: measured with the TASK-0342 script on the Linux debug rlib, before TASK-0342's
Windows measurement.

Keep `hooks::around` and `update::step` by value in this task; TASK-0345 converts them.
