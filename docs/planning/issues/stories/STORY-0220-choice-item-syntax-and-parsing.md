---
id: STORY-0220
type: story
title: "Choice item syntax: options in Markdown, parsed into single-choice or multiple-select items"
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
commits: [e866dbec, 92c6c2ea, 56e78ceb]
pull_requests: []
labels: [m14, md, rehearsal]
estimate: 3
created: 2026-11-25
updated: 2026-11-25
---

# STORY-0220: Choice item syntax: options in Markdown, parsed into single-choice or multiple-select items

## User story

Add a pure parser in studyfrog-md for choice blocks, and the data type that carries them. Keep it independent of the UI.

## Acceptance criteria

- [x] Parses options and the prompt
- [x] Single versus multiple decided by the number of correct options
- [x] Reports a missing correct option
- [x] Tests for each case

## Resolution

### Verification note

Verified 2026-11-25 by a verification pass against the code and tests: every acceptance criterion is met (studyfrog-log and studyfrog-debug tests pass; studyfrog-md choice tests pass).

## Notes

### Context

EPIC-072 needs items to say which options exist and which are correct, in a form the vault can keep as plain text.

### Design Notes

Syntax as in EPIC-072. Use the existing studyfrog-md list parsing where possible.

### Dependencies

- EPIC-072.
