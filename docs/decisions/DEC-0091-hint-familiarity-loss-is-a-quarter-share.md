# DEC-0091: The hint familiarity loss is a quarter share, the same as a Hard rating

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the implementing agent (AGT-215) under DEC-0057, which leaves the value of `loss_hint` to the
  implementing task. The owner may change the value.
- **Items affected:** STORY-0326 (hint field on cards and questions); builds on DEC-0057
- **ADR:** none. A constant in `FamParams`; no crate boundary changes.

## Question

DEC-0057 adds a `loss_hint` share to familiarity for an opened hint. It must stay below `loss_again` (0.50). Which
value?

## Options

1. **0.10.** A light nudge, below a Hard rating's share (0.25). A hinted Easy still gains almost as much as an unhinted
   Good.
2. **0.25.** The same share as a Hard rating. A hint costs as much as "recalled with serious effort".
3. **0.40.** Close to an Again rating (0.50), which would make a hint almost a lapse on top of the lowered rating.

## Decision

Option 2: `loss_hint = 0.25`.

## Rationale

The hint is already paid for by the lowered rating (DEC-0056), so the extra share should not stack up to a lapse. A
share equal to the Hard loss is the mildest value that clearly separates a hinted item from an unaided one with the
same saved rating, and it is easy to explain. Any value in (0, 0.50) keeps the required ordering.

## Consequences

- `FamParams.loss_hint` is 0.25 in `fam_params_default` and is documented in `docs/specs/familiarity.md` section 7.
- The value is not yet applied to familiarity: that waits for the hint to reach the familiarity events
  (STORY-0326 criterion 10).
