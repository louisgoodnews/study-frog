---
id: TASK-0317
type: task
title: "Reconcile the status records with the issue files and stop the line-count gate scanning linked worktrees"
status: done
epic: EPIC-001
parents: [STORY-0002]
estimate: 2
labels: [m14, docs, tooling]
acceptance_criteria:
  - "`scripts/linecount.sh` ignores `.claude/` (linked worktrees and their build output) and `scripts/check.sh` passes on the main checkout while another worktree holds files over 250 lines"
  - "BOARD.md is regenerated with `scripts/board.sh` from the issue files, and the counts in STATUS.md and the ROADMAP match it"
  - "STATUS.md, ROADMAP.md and priority-list.md agree with the status of each epic they name (EPIC-050, EPIC-082, EPIC-083 and the review items closed on 2026-11-29)"
  - "Each claim in those documents that depends on a measurement either cites the measurement or says it has not been made"
---

## Context
Before this task, the status documents disagreed with the issue files: STATUS.md listed TASK-0282 as in review (it is done), called EPIC-082 closed (it is reopened until STORY-0258 to STORY-0261 are done), and called EPIC-083 in progress (it is blocked). The ROADMAP still listed closed redesign stories as review. The line-count gate also failed on files inside another session's linked worktree, so `scripts/check.sh` could not pass on `main`.

## Description
- Fix `scripts/linecount.sh` to skip `.claude/`.
- Correct the status of EPIC-083 and its blocker text. Its blocker said the measurements were not possible from this container, but the machine is the reference machine named in ADR 0014.
- Regenerate BOARD.md and update the counts and open-item lists in STATUS.md, the ROADMAP and priority-list.md.
- Replace the unverified statement that CI had not run on this code with the measured result (the CI runs on `main` are green).

## Acceptance Criteria
- [x] `scripts/linecount.sh` ignores `.claude/`, and the line-count step passes on `main`
- [x] `scripts/board.sh --check` and `scripts/priority-list.sh --check` pass after the regeneration
- [x] STATUS.md, the ROADMAP and priority-list.md name each epic with its status from its issue file
- [x] Every measured claim in those documents cites its measurement, or says that none has been made

## Design Notes
- The gate itself is the measurement: `scripts/check.sh` was run on `main` on 2026-11-30 and the line-count step failed on the linked worktree. The other gate steps passed. After this change the full gate is run again before the commit.

## Dependencies
None.

## Open Questions
None.
