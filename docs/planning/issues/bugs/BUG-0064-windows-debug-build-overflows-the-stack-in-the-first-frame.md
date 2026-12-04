---
id: BUG-0064
type: bug
title: "Windows debug builds overflow the 1 MB main-thread stack in the first UI frame"
status: in-progress
resolution: null
severity: major
priority: high
epic: EPIC-085
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-012]
duplicate_of: null
references: [crates/studyfrog-ui/src/model.rs, crates/studyfrog-ui/src/view/mod.rs, .cargo/config.toml]
commits: [6ddc0e5e]
pull_requests: []
labels: [windows, ui, perf]
estimate: 3
created: 2026-12-04
updated: 2026-12-04
---

# BUG-0064: Windows debug builds overflow the 1 MB main-thread stack in the first UI frame

## Steps to reproduce

1. On Windows 11 with the MSVC toolchain (rustc 1.99.1), run `cargo build -p studyfrog-app`.
2. Run `target\debug\studyfrog.exe`.
3. The process prints `thread 'main' has overflowed its stack` and exits with `STATUS_STACK_OVERFLOW` (0xc00000fd).

## Evidence

- Logging starts; the CLI and the window setup start; `app_new_with` completes (markers A1 to A6 all printed).
- The first call into `app_ui` prints, and the overflow happens during that first frame's drawing.
- The app state structs are small (`Model` 15,952 bytes, `StudyFrogApp` 16,976 bytes), so copying them does not explain it.
- The starting commit of the logging work (`133ad295`), with only the Windows `cfg` fix in `backup.rs` applied, overflows the same way.
- A 16 MB and a 4 MB main-thread stack (`/STACK`) both run: the window stays open. So the cause is stack depth in the draw path, not unbounded recursion.
- The egui harness test `studyfrog-ui --test console` overflows its 2 MB test thread in `the_screen_shows_the_transcript_and_sends_what_is_typed`, which runs the same drawing code.

## Interim fix (committed)

`.cargo/config.toml` reserves a 4 MB stack for `x86_64-pc-windows-msvc` (commit `6ddc0e5e`). This is a workaround: it hides the frame size.

## Real fix (to do)

Find the function or view in the first draw (`model::frame` → `view::draw`) that holds the large frame, shrink it (move large locals to the heap, or split the function), and then remove the interim setting. The target is a clean run with the default 1 MB stack.

Method: add markers around `view::draw`'s screen dispatch, rebuild the UI crate, and bisect until the last marker printed names the frame.

## Status

In progress. Bisect not yet done.

## Findings (2026-12-04)

- Tested on the default 1 MB stack, with `.cargo/config.toml` moved out: the clean two-level split still overflows.
- Earlier "no overflow" runs had the 4 MB config in place, so they say nothing about the default stack.
- With temporary markers (update, hooks, step), the last marker reached is the one before `step()`'s first line.
  The overflow is therefore in the entry of `step()` itself, where a debug build reserves the frame for every
  match arm. Each arm that returns `(State, Vec<Effect>)` gets its own ~16 KB temporary.
- Fix direction: keep each function's `State`-returning arms few (route by a small enum, then one function per
  group), or reduce `State` (EPIC-086). The `Result`-based split is not the answer, because clippy rejects it.

## Findings (router, 2026-12-04)

- `update::step` now routes by a small function (`update/route.rs`) and calls one group function. With the 4 MB
  config removed, the crash moved: the router runs, the Folders group runs, and the overflow happens inside
  `folders_ui::update`, in its first arm's callee.
- The same pattern is in every feature update: many arms, each building `(State, Vec<Effect>)` by value. In a
  debug build each arm's `State` temporaries reserve stack space in the function's frame, so a function with about
  fifteen such arms needs hundreds of kilobytes.
- So the router only moves the overflow. The fix that removes the cause is to stop moving `State` through
  update functions: feature updates take `&mut State` and return only the effects. That is EPIC-086, and it needs
  its decision record before it is built.
