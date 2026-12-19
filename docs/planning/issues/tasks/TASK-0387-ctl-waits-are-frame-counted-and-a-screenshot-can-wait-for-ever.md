---
id: TASK-0387
type: task
title: "ctl waits are counted in frames and a screenshot can wait for ever: count time, bound the screenshot"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0332]
duplicate_of: null
references: [crates/studyfrog-ui/src/control_window.rs, crates/studyfrog-ui/src/control_window/shots.rs, crates/studyfrog-ui/src/control_window/ui/mod.rs]
commits: []
pull_requests: []
labels: [control, tooling]
estimate: 1
created: 2026-12-19
updated: 2026-12-19
---

# TASK-0387: ctl waits are counted in frames and a screenshot can wait for ever: count time, bound the screenshot

## Description

While checking STORY-0332 in a running window, `studyfrog ctl` requests sometimes took 4 to 25 seconds or timed out
after the window had been idle. Two causes in the window's side of the protocol:

- A command waited up to 600 frames for the worker to be idle before each phase. The frame rate varies, so the wait
  varied with it.
- A screenshot was answered only by the frame that took it. If no frame came, the caller waited for ever.

## Acceptance criteria

- [x] A phase waits at most `PHASE_WAIT` (10 s) for the worker, measured in time, not frames.
- [x] A screenshot that no frame takes in `SHOT_WAIT` (10 s) is answered with an error, and the late picture is not
      sent twice.
- [x] An answer that takes 1 s or more is logged with its request id and frame count.
- [x] Tests cover the screenshot timeout and the single answer (`tests/control_shots.rs`).
- [x] Live: the scratch window answers `state`, `nav` and `screenshot` within a second after 200 s idle (checked
      2026-12-19: 82 ms, 82 ms, 1361 ms).

## Notes

- The earlier stall did not reproduce under full CPU load, and thread stacks could not be read (ptrace restricted), so
  the root cause of the slow first answer after idle is not known. The time-based waits bound the damage; the slow
  answers are now logged, so the next occurrence can be read from the logs.
- The screenshot path does not need a repaint request: the picture itself takes about one second in a debug build.
