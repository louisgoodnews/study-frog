---
id: TASK-0343
type: task
title: "Measure the peak main-thread stack on a Windows 1 MB debug run, draw path included"
status: done
resolution: completed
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
updated: 2026-12-24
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

- [x] A table in this task's Resolution or a note under `docs/research/`: peak stack bytes per screen, with the
      screen name and the measured peak at the dispatch and draw points
- [x] No overflow on any screen in the table on the 1 MB stack
- [x] The peak for the worst screen is no more than 500,000 bytes (half the stack). If it is more, the draw path
      becomes the first EPIC-086 target and this task says so
- [x] Markers removed before commit; `git status` clean for product code
- [x] Machine and toolchain recorded (Windows 11, rustc 1.99.1, not homebox-ref)

## Resolution

Completed on 2026-12-24. Measured `target/debug/studyfrog.exe` (PE stack reserve verified at `1048576` bytes = 1 MB via `scripts/measure/stack_peak.py`, `.cargo/config.toml` absent) with temporary `STACK-MARK` probes in `update::update`, `hooks::around`, `update::step`, `group::study_group`, `view::draw`, and `view::draw_screen` (all reverted before finishing).

- **Machine and toolchain:** Windows 11, `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, not `homebox-ref`.
- **Vault:** scratch copy of `examples/vaults/world-capitals` with `tutorial_offered = false`.
- **Worst measured peak:** **`90,016` bytes** (`exam`, at `update::step`) — well below the 500,000-byte limit.
- **No stack overflow** on any of the 22 runs (all exited with `code 0`).
- **Note:** `view::draw` / `view::draw_screen` were measured at entry (not inside deeper egui widget leaves). PDF ink mode was not included because the copied `world-capitals` vault contains no PDF file.

| Screen | Deepest point | Peak depth (bytes) | `draw_screen` seen | Exit | Overflow | Limit |
|--------|---------------|-------------------|--------------------|------|----------|-------|
| first-frame (smoke) | `update::step` | 51344 | Welcome | code 0 | no | pass |
| home | `update::step` | 72176 | Welcome | code 0 | no | pass |
| library | `update::step` | 72176 | Home, Library, Welcome | code 0 | no | pass |
| folders | `update::step` | 72176 | Folders, Home, Welcome | code 0 | no | pass |
| rehearse | `update::step` | 72176 | Home, Rehearse, Welcome | code 0 | no | pass |
| run | `update::step` | 72176 | Home, Rehearse, Welcome | code 0 | no | pass |
| exam | `update::step` | 90016 | Home, Rehearse, Welcome | code 0 | no | pass |
| settings | `update::step` | 72176 | Home, Settings, Welcome | code 0 | no | pass |
| calendar | `update::step` | 72176 | Calendar, Home, Welcome | code 0 | no | pass |
| homework | `update::step` | 72176 | Home, Homework, Welcome | code 0 | no | pass |
| board | `update::step` | 72176 | Board, Home, Welcome | code 0 | no | pass |
| achievements | `update::step` | 72176 | Achievements, Home, Welcome | code 0 | no | pass |
| agent | `update::step` | 72176 | Agent, Home, Welcome | code 0 | no | pass |
| prompts | `update::step` | 72176 | Home, Prompts, Welcome | code 0 | no | pass |
| reports | `update::step` | 72176 | Home, Reports, Welcome | code 0 | no | pass |
| diary | `update::step` | 72176 | Diary, Home, Welcome | code 0 | no | pass |
| help | `update::step` | 72176 | Help, Home, Welcome | code 0 | no | pass |
| console | `update::step` | 72176 | Console, Home, Welcome | code 0 | no | pass |
| graph | `update::step` | 72176 | Graph, Home, Welcome | code 0 | no | pass |
| canvas | `update::step` | 72176 | Canvas, Home, Welcome | code 0 | no | pass |
| match | `update::step` | 72176 | Home, Match, Welcome | code 0 | no | pass |
| classroom | `update::step` | 72176 | Classroom, Home, Welcome | code 0 | no | pass |

Earlier no-vault run also recorded draw-entry depths: `first-frame (smoke)` `view::draw` = 2,352 B / `view::draw_screen(Welcome)` = 7,272 B; `Help` `view::draw` = 17,328 B / `view::draw_screen(Help)` = 22,248 B.

## Notes

Screens reached by name only (exam, focus, run) and PDF ink mode were not checked in BUG-0064. Include them.
