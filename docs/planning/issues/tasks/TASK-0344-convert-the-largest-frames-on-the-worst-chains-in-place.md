---
id: TASK-0344
type: task
title: "Convert the four largest frames on the worst update chains to in-place updates"
status: done
resolution: completed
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

- [x] Each of the four functions has an in-place `apply` path. Its frame, by the TASK-0342 script, is 10,000 bytes
      or less (measured on the debug rlib built from the commit of this change)
- [x] `cargo test -p studyfrog-ui` passes at least as many tests as before this change (1,257 passed, 0 failed before
      and after; the 51 of 52 figure in the earlier text is from an older run)
- [x] The worst planner chain, recomputed with the same script (planner chain in the research note), drops by at least
      150,000 bytes (495,248 to 327,488: a drop of 167,760)
- [x] Each file touched stays at 150 lines or fewer, or is split
- [x] A changelog line under `## [Unreleased]` names TASK-0344

## Resolution

Completed on 2026-12-09.

- **In-place apply paths:** each of the four functions keeps its by-value wrapper, which now calls an `apply(&mut State,
  msg) -> Vec<Effect>` that does the work. Every wrapper still has by-value callers (`planner::update`,
  `update::families_c`, `update::rehearsal`, `agent_ui`, `vault_ui`), so none is removed. Callees on those arms
  (wizard lifecycle, navigate, minilm, pull, speech, `agent_types::ollama`, run engine, run results, choice) were
  converted to `&mut State` too, because a by-value State call in an `apply` costs a State-sized frame.
- **Frames (debug rlib, DEC-0058):** the in-place `apply` functions are 952 to 3,400 bytes; the by-value wrappers that
  remain are 13,464 to 13,944 bytes. Table in the Notes.
- **Splits:** `run_update.rs` (249 lines) is now a 48-line module with `run_update/apply.rs` (134 lines) and
  `run_update/engine.rs` (109 lines); `run_update/choice.rs` (211 lines) keeps 109 lines, and the message handling moved to
  `run_update/choice_apply.rs` (119 lines). `exam_ui.rs` (164 lines) lost `score_arrived`, which moved to
  `run_results.rs` (94 lines) with its only caller.
- **Behaviour:** unchanged. The state changes are the same field writes, in the same order, as before.

## Notes

Unblocked on 2026-12-09 by DEC-0058: measured with the TASK-0342 script on the Linux debug rlib, before TASK-0342's
Windows measurement.

Keep `hooks::around` and `update::step` by value in this task; TASK-0345 converts them.

### Before and after (Linux debug rlib, DEC-0058)

Measured with `scripts/measure/frame_sizes.py --rlib` on the newest `target/debug/deps/libstudyfrog_ui-*.rlib`, at
commit cdbbc819 (before) and on the working tree of this change (after; the commit hash is recorded in `commits:` in the
follow-up `docs(planning)` commit). rustc 1.99.1, llvm-objdump LLVM 23.1.5. Raw output:
`frames-0344-before.txt` and `frames-0344-after.txt` in the session scratchpad.

| Function | Before (bytes) | After, by-value wrapper (bytes) | After, `apply` (bytes) |
|---|---:|---:|---:|
| `planner::exam_sched::update_impl::update` | 181,288 | 13,528 | 3,400 |
| `view::wizard::update::update` | 161,848 | 13,608 | 952 |
| `run_update::update` | 149,416 | 13,944 | 2,136 (`run_update::apply::apply`) |
| `run_update::choice::update` | 121,320 | 13,464 | 808 (`run_update::choice_apply::apply`) |

Chain sums (frames only, with the research note's chain members; `update` is `update::update`, `planner::update_one`
and `families_e::study_group` are unchanged):

| Chain | Before | After | Drop |
|---|---:|---:|---:|
| Planner: `update` 13,896 + `around` 123,928 + `step` 13,944 + `study_group` 81,112 + `update_one` 81,080 + `exam_sched` | 495,248 | 327,488 | 167,760 |
| Rehearsal: `update` + `around` + `step` + `rehearsal_group` 68,776 + `choice::update` | 341,864 | 234,008 | 107,856 |

Tests: `cargo test -p studyfrog-ui` 1,257 passed, 0 failed before and after.

Other changes: `scripts/source/baseline.txt` lost 27 entries (the doc and page entries of the functions now documented or
moved, and the line entries of `exam_ui.rs`, `run_update.rs` and `run_update/choice.rs`, which are now at or under 150
lines). `run_update/status.rs` imports its types explicitly instead of through `super::*`.
