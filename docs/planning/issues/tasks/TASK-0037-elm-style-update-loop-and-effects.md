---
id: TASK-0037
type: task
title: "Elm-style update loop and effects"
status: done
resolution: completed
priority: medium
story: STORY-0016
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f25ed8f1]
pull_requests: []
labels: [m4, ui, service]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0037: Elm-style update loop and effects

## Description

ADR 0002: our own discipline on top of egui.

Elm-style update loop and effects.

## Definition of done

- [x] `update(State, Msg) -> (State, Vec<Effect>)` is pure and unit-tested
- [x] Effects (disk, DB, clock, SLM) run at the edge and return as Msg
- [x] Poll-based vault reindex wired as an effect

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Pure core with no egui types: `State`, `Msg`, `Effect`, `update(State, Msg) -> (State, Vec<Effect>)`. Effects run on a worker thread (`runtime.rs`) through `exec.rs`, which only maps `studyfrog-service` results to messages; the vault session logic (open, index, poll) lives in `studyfrog-service::session`. A once-a-second `Tick` triggers at most one outstanding `PollVault`, which re-reads the index and `studyfrog.toml`. 9 update tests, 5 executor tests over a real vault, 7 headless view tests.

### Dependencies

TASK-0036.
