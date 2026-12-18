# DEC-0074: The graph layout step uses a grid of cells half the cutoff wide

- **Status:** accepted (owner decision, 2026-12-17)
- **Date:** 2026-12-17
- **Decided by:** the owner, on the options in the TASK-0385 resolution
- **Items affected:** TASK-0385, EPIC-067
- **ADR:** none

## Question

The repel pair scan is about 90 percent of the layout step. A grid whose cells are as wide as the cutoff searches
9 cells per node. Can the scan be cut without changing the layout's meaning, and is the output change acceptable?

## Options

1. **Finer grid**: cells half the cutoff wide, so each node searches a 5 by 5 block of smaller cells. The summation
   order changes, so the output bits change. Fewer candidate pairs.
2. **Keep the grid order and the output bits**: no change; the budget is not reached on the measured machine
   under the current load, so the budget stays unclaimed.

## Decision

Option 1, accepted by the owner. The golden hash in `crates/studyfrog-graph/tests/layout/golden.rs` is re-recorded
for the new output, and a test checks that the layout after 150 steps keeps the old spread and energy within 2 to 5
percent. Cell sizes of cutoff/3 and cutoff/4 were measured and are slower.

## Consequences

- The layout's exact positions change; its spread and energy do not change by more than the tolerances.
- The budget (8 ms) is met on the development machine under load (paired bench, 5.3 ms against 6.6 ms for the
  previous build). The reference machine was not measured, so the claim is limited to this machine.
