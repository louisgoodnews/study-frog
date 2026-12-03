---
id: STORY-0223
type: story
title: "Answer type when creating a question: open text, single choice or multiple select"
status: done
resolution: completed
priority: medium
epic: EPIC-072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f14e0349, 4e977cde, c4d0035b, 9605813e, 01b9a1a3, 02cde2a4, dc4c10f4, 207f6845]
pull_requests: []
labels: [m14, ui, md, rehearsal]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0223: Answer type when creating a question: open text, single choice or multiple select

## User story

Add the answer type to the question creation path (the dialog and the control command), using the syntax of EPIC-072.

## Acceptance criteria

- [x] Answer type in the Create dialog for questions
- [x] Option template written for choice types
- [x] Control command accepts the answer type
- [x] Created choice items are recognised everywhere

## Resolution

### Decisions

- 2026-11-29, owner: the placeholder text "Option 1" and "Option 2" for a new option is kept.

## Notes

### Context

Questions can be created with open text only. The owner reported (2026-11-25) that single-select and multiple-select items
cannot be created, edited, viewed or rehearsed.

### Design Notes

Decided 2026-11-25 (owner): the answer type is stored in the item's front matter as `answer_type: open | single | multiple`.
The option markers in the body (STORY-0220) must agree with it: `single` needs exactly one `[x]`, `multiple` two or more,
`open` none. A body that disagrees is reported, not silently re-typed. The Create dialog writes both the front matter and
the option template.

### Dependencies

- STORY-0220 (parser), STORY-0221 (grading) for rehearsal.

### Open Questions

- None. Answer type in the front matter: decided 2026-11-25.
