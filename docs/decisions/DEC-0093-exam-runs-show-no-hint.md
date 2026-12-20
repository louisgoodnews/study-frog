# DEC-0093: Exam runs show no hint

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the coordinator, on the recommendation of the research agent AGT-218, with the owner's
  instruction to accept the pending decisions and continue.
- **Items affected:** STORY-0326 (hint field on cards and questions); DEC-0056 (exam grading)
- **ADR:** none. The exam grader and the run modes keep their current shape.

## Question

An exam run (`RunMode::Exam`, written answers, scored by the exam grader) could offer the hint of an item.
Should it?

## Options

- **A. No hint in exams.** No collapsible hint, no hint event, and the grade is unchanged.
- **B. Hint in exams, counted as a lowered grade.** Needs a new scoring rule on top of DEC-0056.
- **C. Hint in exams, not counted.** Breaks the exam's meaning as a timed check of recall.

## Decision

Option A. Exam runs show no hint.

## Rationale

An exam measures recall without help. A hint that lowers the grade needs a new scoring rule (B), and a hint
that does not count (C) lets the exam record a result it did not test. A stays within DEC-0056 and needs no
grader change.

## Consequences

- STORY-0326 criteria that reach exam runs are limited to the rehearsal mode. The engine does not raise the hint
  action in exams.
- Revisit this if the owner asks for hints in exams. That would be a new decision, not an edit to this one.
