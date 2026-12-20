# DEC-0098: A changed rating after a hint explains that the hint lowering is not applied

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the owner.
- **Items affected:** STORY-0326 (criterion 8, post-run "Change the rating")
- **ADR:** none.

## Decision

The post-run "Change the rating" action keeps writing the rating the user picks. It does not apply the lowered rating
for an opened hint. When the item had its hint opened in that run, the review screen shows an informational note,
translated through the catalogue, that says the rating was saved as chosen and that the hint lowering applies only to
the rating pressed during rehearsal.

## Consequences

- The note is a hint in the application, not a silent rule change.
- Covered by a view test in the UI.
