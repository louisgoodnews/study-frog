---
id: TASK-0345
type: task
title: "Convert the dispatch spine (hooks::around, update::step, Group) to &mut State"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0344]
blocks: []
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/research/state-size-options.md, crates/studyfrog-ui/src/hooks.rs, crates/studyfrog-ui/src/update.rs, crates/studyfrog-ui/src/update/route.rs]
commits: []
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-07
updated: 2026-12-07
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

- [ ] `hooks::around` frame is 20,000 bytes or less (TASK-0342 script)
- [ ] `update::step` frame is 20,000 bytes or less
- [ ] Each of the nine group functions is 20,000 bytes or less
- [ ] The static worst chain, recomputed with the same script, is 300,000 bytes or less (research note chains
      recomputed on the commit of this change)
- [ ] `cargo test -p studyfrog-ui` passes at least as many tests as before this change
- [ ] `update::update` keeps its public signature `(State, Msg) -> (State, Vec<Effect>)`, or the callers in
      `app` are updated in the same commit (state the choice in the commit body)
- [ ] A changelog line under `## [Unreleased]` names TASK-0345

## Notes

`hooks::after` takes `&mut State` already; no change is needed there. The 150-line limit applies to `hooks.rs` and
`route.rs`.
