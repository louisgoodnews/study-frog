# DEC-0117: Drop the automatic rating criterion; keep the button rating lowered by a hint

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** STORY-0326 (criterion 8), DEC-0056, DEC-0093, DEC-0098
- **ADR:** none.

## Decision

1. The rehearsal rule of DEC-0056 stands: the button pressed is saved one step lower when a hint is opened in that step.
2. STORY-0326 criterion 8 (an automatic rating from typed-answer comparison, lowered when a hint was opened) is dropped. No automatic rating path changes the schedule, and a suggested rating is only displayed.
3. Any automatic rating added later must call `after_hint` before it saves.
4. Lowering the post-run suggestion automatically is rejected. A practice run must not change the schedule silently (rehearsal-run.md).
5. DEC-0098 calls its "Change the rating" action criterion 8. That label is a slip; the post-run action is a separate thing from the story's criterion 8. This record uses the story's meaning.
6. Exam runs show no hint (DEC-0093), so this decision does not reach exams.

## Consequences

Criteria 5 to 7 of STORY-0326 remain the work. The effect of extra lapses on FSRS is not measured; that is the owner's to judge when the feature ships.
