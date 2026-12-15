# DEC-0065: Items whose code is already on main wait for the owner's screenshots; open gaps are new items

- **Status:** accepted
- **Date:** 2026-12-14
- **Decided by:** COORD, from the reports of AGT-107 (TASK-0325) and AGT-108 (TASK-0326)
- **Items affected:** TASK-0325, TASK-0326, TASK-0330, TASK-0331, TASK-0333
- **ADR:** none

## Question

Two agents found that their item's code is already on `main` (TASK-0325 in 49e6764, TASK-0326 through the `filling_frame`
and `card_filling` change). Both asked whether to close the item or extend it to two open gaps: the 780 px `kit::column`
still used by the mock exam, math, case study and memory board screens, and setup prose not inside `kit::reading`.

## Decision

1. An item whose code and tests are on `main` stays `in-progress`, with the screenshot check as its only open
   criterion. The owner closes it. No agent rebuilds that code.
2. The two gaps are not added to TASK-0325 or TASK-0326. Each is a separate scope decision for the owner to prioritise
   as its own item, so this batch does not widen. The candidates are recorded here, not created as items.
3. Agents whose item is already on `main` post `QUESTION` only when a gap is unresolved, and then stop. They do not
   build.

## Consequences

- Worktrees for TASK-0325 and TASK-0326 hold no work of their own and are removed once `remove-merged` reports them.
- The batch's other items (TASK-0328, TASK-0329, TASK-0333) are checked against `main` the same way before any build.
