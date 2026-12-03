---
id: EPIC-072
type: epic
title: "Choice questions in rehearsal: single choice and multiple select"
status: done
resolution: completed
priority: medium
milestone: MS-017
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e866dbec, f14e0349, 92c6c2ea, 4e977cde, 27a728f6, 01b9a1a3, 4a8be8ec, 68d8da42, f877d5c1, 4d8df70c, bd67e60f, c48dd40d, 6dc685bb, dc4c10f4, 6e860831, 4c4edd0c]
pull_requests: []
labels: [m14, rehearsal, md, ui]
created: 2026-11-25
updated: 2026-11-29
---

# EPIC-072: Choice questions in rehearsal: single choice and multiple select

## Summary

The mock exam (Altklausur) already generates and grades single-select and multiple-select questions. Ordinary rehearsal
items (cards, questions) cannot be choice questions yet. The owner asked for this as a new issue.

Make a choice item an ordinary rehearsal item: a Markdown list of options with `[x]` marking the correct ones, parsed by
studyfrog-md, graded by the rehearsal engine with the mock exam's rules, and shown by the rehearsal card.

## Acceptance criteria

- [x] Options in Markdown; one `[x]` gives single choice, more gives multiple select
- [x] Rehearsal shows, grades and records the choice; the correct options are shown afterwards
- [x] Mouse, number keys and the control protocol all answer the choice
- [x] The mock exam's grading is reused

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Answer type (decided 2026-11-25): stored in the item front matter as `answer_type: open | single | multiple`; the body
  options must agree with it.
- Syntax (proposal, decided in STORY-0220): a list whose items start with `- [ ]` (wrong) or `- [x]` (correct), placed
  in the body of a card or question, after the prompt. Example:
  ```
  Which organelle makes ATP?
  - [ ] Ribosome
  - [x] Mitochondrion
  - [ ] Golgi apparatus
  ```
- Multiple select: grade all-or-nothing by default (every correct option chosen, no wrong option); a partial score can be
  added later.

### Dependencies

- studyfrog-md (parser), studyfrog-rehearsal (grading, exam_answer.rs), studyfrog-ui (rehearsal card), control protocol.

### Open Questions

- Stories STORY-0223 (creating) and STORY-0224 (editing and viewing) added 2026-11-25 for the owner's report that choice items cannot be created, edited, viewed or rehearsed.
- Partial credit for multiple select: all-or-nothing for now (see Design Notes).
