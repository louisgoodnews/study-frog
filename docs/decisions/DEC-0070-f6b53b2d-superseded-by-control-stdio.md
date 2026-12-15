# DEC-0070: The m12 stdin control commit is superseded by `control_stdio` on main

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** owner, when asked to finish the m12 branch merge
- **Items affected:** STORY-0124, EPIC-038
- **ADR:** none

## Question

Branch `m12-models-and-extensibility` carries commit `f6b53b2d`, which adds a headless stdin and stdout control
protocol (`control.rs`, `control_run.rs`). Main already has `studyfrog --control-stdio`, which handles the same
commands (open, nav, state, logs, quit) and shares the window's apply and execute functions. Should `f6b53b2d` be
ported onto main, or recorded as superseded?

## Decision

Do not port it. Record `f6b53b2d` as superseded by `control_stdio` on main. The branch is merged into main with
`git merge -s ours`, so main's tree is unchanged by it. The commit's `control.rs` and `control_run.rs` are a five-command
subset that main already covers, and porting them would create a second, parallel implementation.

## Consequences

- The protocol is described once, in `docs/specs/scripting.md` section 1. The commit's proposed
  `docs/specs/control-protocol.md` is not added.
- STORY-0124's status line on the m12 branch is not carried over. STORY-0124's status on main is the source of truth.
- The commit stays in history; nothing on main is reverted.
- Commit `67fcd365` ports the commit's benchmark change onto main (STORY-0085).
