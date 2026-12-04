# DEC-0027: Feature updates take `&mut State` and return only their effects

- **Status:** accepted
- **Date:** 2026-12-04
- **Decided by:** coordinator, on the research below
- **Research:** AGT-001, forum entry of 2026-12-04 (RESEARCH, EPIC-086), and its report
- **Items affected:** EPIC-086, BUG-0064
- **ADR:** none (no change to the crate layout)

## Question

BUG-0064: the app overflows the 1 MB main-thread stack on Windows in debug builds, inside the first UI frame.
Feature update functions take `State` (about 15.9 KB) by value and return `(State, Vec<Effect>)`. A debug build
gives every such temporary its own stack slot, so a function with many arms reserves hundreds of kilobytes.
Routing was already split out (`update/route.rs`), and the overflow moved into `folders_ui::update`. Which change
removes the cause?

## Options

- **A. Feature updates take `&mut State` and return `Vec<Effect>`.** About 359 signatures return
  `(State, Vec<Effect>)` and 406 take `State` by value. Arms then build only `Vec<Effect>`, so their per-arm
  `State` slots go away. Risk low to medium, mostly mechanical; the borrow checker catches aliasing.
- **B. Split `State` into sub-states passed separately.** High cost. Does not change how cost grows with the
  number of arms. Useful only together with A.
- **C. Box the largest fields.** Measured: about 6 KB saved for about 158 call sites. Does not fix the scaling.
- **D. Run `update` on a thread with a large explicit stack.** Hides the overflow rather than fixing it, and
  needs winit's any-thread option on Windows. A fallback only.

## Decision

Option A, migrated leaf-first, in route order. The group functions and `hooks::around` keep a by-value wrapper
until the end, then the wrappers go.

Struct updates on a borrowed state are written as field assignments, not as `State { f, ..state }`, and a field
is moved out with `std::mem::take` or `Option::take`, not by cloning a sub-state.

## Consequences

- The overflow is verified on the 1 MB stack after each step: move `.cargo/config.toml` aside, build
  `studyfrog.exe`, run about 60 s; "overflowed its stack" means failure, exit code 124 means the window ran.
- Each file stays within 150 lines. `folders_ui.rs` is over the limit already and is split as part of its change.
- Option D stays a fallback, recorded here so it is not rediscovered.
