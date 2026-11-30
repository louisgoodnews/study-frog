---
id: TASK-0318
type: task
title: "Epics do not count against the WIP limit"
status: done
epic: EPIC-001
parents: [STORY-0002]
estimate: 1
labels: [m14, docs, tooling]
acceptance_criteria:
  - "`tools/repo-lint` counts only stories, tasks, subtasks and bugs toward the WIP limit of 3"
  - "`docs/issues/README.md` states the rule as it is enforced"
  - "BOARD.md is regenerated, and `scripts/board.sh --check` passes"
---

## Context
The owner asked that epics stop counting against the work-in-progress limit, because an epic seldom holds the specific task being done. Until now the limit counted epics too.

## Description
Change the WIP count in the board generator and update the rule in the issue README.

## Acceptance Criteria
- [x] `tools/repo-lint` counts only stories, tasks, subtasks and bugs toward the WIP limit of 3
- [x] `docs/issues/README.md` states the rule as it is enforced
- [x] BOARD.md is regenerated, and `scripts/board.sh --check` passes

## Design Notes
- The limit itself stays at 3.

## Dependencies
None.

## Open Questions
None.
