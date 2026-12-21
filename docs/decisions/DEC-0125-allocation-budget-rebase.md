# DEC-0125: Re-base the frame allocation budgets for the rehearsal card and reports

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** COORD (owner instruction: "Rebase")
- **Research:** research brief on the `fix/t-alloc` branch (budgets measured against the stack tip)
- **Items affected:** STORY-0325 (test suite), DEC-0116 (gate)
- **ADR:** none

## Question

The two allocation-count tests (`alloc_rehearsal_card`, `alloc_reports`) fail on the integration
branch. Measured allocations per frame are above their budgets. Should the budgets be raised, or
should the code be changed to get back under the old numbers?

## Options

1. **Keep the budgets and fix the code.** Keeps the original guard, but the rise comes from
   several merged UI changes (run card reserve, item layout, dialog changes). Reducing it is
   speculative work with no measured target.
2. **Re-base the budgets to the measured values plus about 1 to 2 per cent.** Keeps the guard as a
   regression tripwire; the cost is that a rise of up to the new headroom passes unreviewed.
3. **Delete the allocation tests.** Removes the signal entirely; rejected.

## Decision

Option 2. The budgets are re-based to 1130 (rehearsal card, was 1030) and 1440 (reports, was 1420).

Measured on `fix/stack-tests` at `f1802fa9`, debug build, 50 frames after 3 warm-up frames:

- rehearsal card: 1115.9 per frame, budget 1130 (headroom about 1.3 per cent)
- reports: 1422.1 per frame, budget 1440 (headroom about 1.3 per cent)

## Rationale

The original budgets were set when TASK-0285 was done. Since then, merged layout and dialog fixes
legitimately add allocations. The owner chose to re-base rather than tune the code. The headroom
is small so that a real regression still fails the test, while run-to-run noise does not.

## Consequences

- The two budget constants and their doc comments change in
  `crates/studyfrog-ui/tests/alloc_rehearsal_card.rs` and `alloc_reports.rs`.
- Any future rise above these numbers is a review item, as the test comments already say.
- Allocation budgets remain measured in debug builds; release figures are not claimed here.
