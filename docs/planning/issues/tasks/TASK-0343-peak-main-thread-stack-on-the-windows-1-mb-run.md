---
id: TASK-0343
type: task
title: "Measure the peak main-thread stack on a Windows 1 MB debug run, draw path included"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/research/state-size-options.md, docs/planning/issues/bugs/BUG-0064-windows-debug-build-overflows-the-stack-in-the-first-frame.md]
commits: []
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-07
updated: 2026-12-07
---

# TASK-0343: Measure the peak main-thread stack on a Windows 1 MB debug run, draw path included

The research note estimates the static frame sum on the worst update path at about 491 KB (planner chain),
but it does not measure the draw path (`view::draw` and egui) or real stack depth. BUG-0064 is marked fixed on the
strength of a manual run on 2026-12-05; this task replaces that with a measured number, so EPIC-086's stack
criterion can be judged.

## Method

Temporary stack-address markers (not committed), in the same way as BUG-0064's bisect: print the address of a local
at entry to `update::update`, `hooks::around`, `update::step`, the group function, and at entry to the first
`view::draw` callee. The difference between the highest and lowest address is the peak for that frame. Run
`studyfrog.exe` (debug, `.cargo/config.toml` absent, so the default 1 MB stack) for 20 seconds on each screen
reached by a click, as BUG-0064's verification table did.

## Acceptance criteria

- [ ] A table in this task's Resolution or a note under `docs/research/`: peak stack bytes per screen, with the
      screen name and the measured peak at the dispatch and draw points
- [ ] No overflow on any screen in the table on the 1 MB stack
- [ ] The peak for the worst screen is no more than 500,000 bytes (half the stack). If it is more, the draw path
      becomes the first EPIC-086 target and this task says so
- [ ] Markers removed before commit; `git status` clean for product code
- [ ] Machine and toolchain recorded (Windows 11, rustc 1.99.1, not homebox-ref)

## Notes

Screens reached by name only (exam, focus, run) and PDF ink mode were not checked in BUG-0064. Include them.
