# DEC-0097: A reviews column records whether a hint was opened

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the owner, on the recommendation in the AGT-221 question for STORY-0326.
- **Items affected:** STORY-0326 (criterion 10, familiarity penalty); DEC-0057 (`loss_hint`)
- **ADR:** none. A schema change with a migration, recorded here because it changes the store.

## Decision

Option A: the reviews table gets a `hinted` column. It is set when the review is saved and the hint of the item was
opened for that step. The familiarity fold reads it and applies `loss_hint` (DEC-0091).

Option B (derive it by joining run events to reviews) is rejected: it is fragile and has no store test.

## Consequences

- A schema migration adds the column with a default of false. Existing reviews stay unhinted.
- The store round-trip test for the column is required.
