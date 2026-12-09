---
id: TASK-0345
type: task
title: "Convert the dispatch spine (hooks::around, update::step, Group) to &mut State"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/research/state-size-options.md, crates/studyfrog-ui/src/hooks.rs, crates/studyfrog-ui/src/update.rs, crates/studyfrog-ui/src/update/route.rs]
commits: [36ba72fa]
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-07
updated: 2026-12-09
---

# TASK-0345: Convert the dispatch spine (hooks::around, update::step, Group) to &mut State

After the callees are in place (TASK-0344 and TASK-0346), the spine is the largest fixed cost on every message:
`hooks::around` is 122,768 bytes in the debug rlib (research note), `update::step` 13,840 and each `families_*`
group 53 to 81 KB. This task changes the spine's signatures to take `&mut State`, so that `State` is no longer moved
on each message.

## Method

- `hooks::around(state, msg, step)` takes `&mut State` and runs the loop in place. The `step` argument's type
  becomes `fn(&mut State, Msg) -> Vec<Effect>`.
- `update::step` and the `Group` type in `update/route.rs` change to the same shape.
- Each group function converts to the new shape. Its callees are already in place (TASK-0344, TASK-0346).

## Acceptance criteria

- [x] `hooks::around` frame is 20,000 bytes or less (TASK-0342 script)
- [x] `update::step` frame is 20,000 bytes or less
- [x] Each of the nine group functions is 20,000 bytes or less
- [x] The static worst chain, recomputed with the same script, is 300,000 bytes or less (research note chains
      recomputed on the commit of this change)
- [x] `cargo test -p studyfrog-ui` passes at least as many tests as before this change
- [x] `update::update` keeps its public signature `(State, Msg) -> (State, Vec<Effect>)`, or the callers in
      `app` are updated in the same commit (state the choice in the commit body)
- [x] A changelog line under `## [Unreleased]` names TASK-0345

## Resolution

Delivered in 36ba72fa (2026-12-09). The spine (`hooks::around`, `update::step`, `Group` and all 17 group functions)
runs on `&mut State`; callees still by value go through `update::bridge::in_place` (DEC-0059) until TASK-0346.
`update::update` keeps its public signature. Linux debug rlib (DEC-0058): `hooks::around` 123,928 to 1,912 bytes,
`update::step` 13,944 to 552, every group 72 to 1,656, planner chain 395,200 to 246,832, rehearsal chain 234,816 to
99,152. `cargo test -p studyfrog-ui`: 1,257 passed before and after.

## Notes

`hooks::after` takes `&mut State` already; no change is needed there. The 150-line limit applies to `hooks.rs` and
`route.rs`.

### Method used

- `hooks::around(&mut State, msg, step)` runs the same loop on the state in place. `step` is `fn(&mut State, Msg) ->
  Vec<Effect>`. `update::step` and `Group` (`update/route.rs`) take the same shape.
- The 17 group functions in `update/` (not nine: seven `families_*`, browse, editor, graph, rehearsal, import and five
  vault) each take `&mut State`. `Group` is one type, so all of them convert together.
- A by-value callee is reached through `update::bridge::in_place`: `std::mem::take` moves the state out (`State` is
  `Default`), the callee returns the next state, and `in_place` stores it back. Callees are not changed here.
  Trivial vault arms (path edit, close, dismiss, tick) are plain assignments. Decision: DEC-0059.
- `update::update` keeps `(State, Msg) -> (State, Vec<Effect>)`; no `app` caller changes.

### Before and after (Linux debug rlib, DEC-0058)

Measured with `scripts/measure/frame_sizes.py --rlib` on the newest `target/debug/deps/libstudyfrog_ui-*.rlib`, at
commit 7dfbb7a4 (before, the TASK-0344 tree) and on the working tree of this change. rustc 1.99.1 (58cf8f9c3),
llvm-objdump LLVM 23.1.5. Raw output: `frames-0345-before.txt` and `frames-0345-after.txt` in the session scratchpad.

| Function | Before (bytes) | After (bytes) |
|---|---:|---:|
| `hooks::around` | 123,928 | 1,912 |
| `update::step` | 13,944 | 552 |
| `update::update` | 13,896 | 13,944 |
| `families_a::setup_group` | 81,256 | 936 |
| `families_b::exam_learn_group` | 81,768 | 1,432 |
| `families_c::people_group` | 81,944 | 1,608 |
| `families_d::shell_group` | 81,928 | 1,608 |
| `families_e::study_group` | 81,112 | 792 |
| `families_f::tools_group` | 95,000 | 1,272 |
| `families_g::canvas_group` | 54,184 | 632 |
| `browse::browse_group` | 28,344 | 1,112 |
| `browse::editor_group` | 13,896 | 520 |
| `browse::graph_group` | 13,896 | 520 |
| `rehearsal::rehearsal_group` | 68,776 | 1,416 |
| `import::import_group` | 41,192 | 824 |
| `vault::open_group` | 95,560 | 1,656 |
| `vault::recent_group` | 68,088 | 936 |
| `vault::tick_group` | 26,888 | 72 |
| `vault::settings_group` | 94,472 | 760 |
| `vault::flags_group` | 41,112 | 840 |

Unchanged callees on the chains (by-value, left for TASK-0346): `planner::update` 54,216, `planner::update_one` 81,080,
`planner::exam_sched::update` 13,496, `planner::exam_sched::update_impl::update` 13,528, `run_update::choice::update`
13,464, `run_update::update` 13,944, `view::wizard::update::update` 13,608, `setup::update` 71,672. The `in_place`
instance for each bridged arm is 53,624 to 53,752 bytes (one per arm, in the chain), with its closure 13,400 to 13,600.

### Chain sums (full call path, debug frames)

| Chain | Before | After |
|---|---:|---:|
| Planner: `update` + `around` + `step` + `study_group` + `planner::update` + `update_one` + `exam_sched::update` + `update_impl::update` | 395,200 | 246,832 |
| Rehearsal: `update` + `around` + `step` + `rehearsal_group` + `run_update::choice::update` + `choice_apply::apply` | 234,816 | 99,152 |
| Vault tick: `update` + `around` + `step` + `tick_group` + `tick` + the largest tick callee (`setup::mock_exam::clock::tick_in_place` 55,224) | not in the note's table | 72,240 plus its own callees |

The planner after-sum is `13,944 + 1,912 + 552 + 792 + 53,752 + 13,560 + 54,216 + 81,080 + 13,496 + 13,528`. The TASK-0344
member set (without `planner::update` and `exam_sched::update`) gave 327,488 before this change. The research note's
`vault::tick` figure (146,528) does not match the tree: `vault::tick` measures 536 bytes at 7dfbb7a4, so the vault chain
is far below the note's 310,296. Nested callees of the tick are not summed.

### Tests and checks

- `cargo test -p studyfrog-ui`: 1,257 passed, 0 failed before and after.
- `cargo clippy -p studyfrog-ui --all-targets -- -D warnings`: clean. `studyfrog-app` is not touched.
- `scripts/source/check_source.py`: passes. `type_Stepped.md` (the removed type) is deleted; the `around` and `Group`
  pages carry the new purpose; `update/bridge/function_in_place.md` is new.
- `vault.rs` grows from 123 to 127 lines; `hooks.rs` is 44 lines, `route.rs` 91. `scripts/source/baseline.txt` is unchanged.

### Targets

Every criterion is met: `hooks::around` 1,912 (limit 20,000), `update::step` 552, each group 72 to 1,656, the three
chains 246,832, 99,152 and about 72,240 plus callees (limit 300,000), tests 1,257 as before. The planner chain is the
worst at 246,832; `planner::update_one` (81,080) and the by-value callees are what is left for TASK-0346.

