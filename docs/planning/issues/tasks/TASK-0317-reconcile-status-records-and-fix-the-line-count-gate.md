---
id: TASK-0317
type: task
title: "Reconcile the status records with the issue files and stop the line-count gate scanning linked worktrees"
status: done
resolution: completed
priority: medium
story: STORY-0002
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a69f65c9]
pull_requests: []
labels: [m14, docs, tooling]
estimate: 2
created: 2026-11-30
updated: 2026-11-30
---

# TASK-0317: Reconcile the status records with the issue files and stop the line-count gate scanning linked worktrees

## Description

Before this task, the status documents disagreed with the issue files: STATUS.md listed TASK-0282 as in review (it is done), called EPIC-082 closed (it is reopened until STORY-0258 to STORY-0261 are done), and called EPIC-083 in progress (it is blocked). The ROADMAP still listed closed redesign stories as review. The line-count gate also failed on files inside another session's linked worktree, so `scripts/check.sh` could not pass on `main`.

- Fix `scripts/linecount.sh` to skip `.claude/`.
- Correct the status of EPIC-083 and its blocker text. Its blocker said the measurements were not possible from this container, but the machine is the reference machine named in ADR 0014.
- Regenerate BOARD.md and update the counts and open-item lists in STATUS.md, the ROADMAP and priority-list.md.
- Replace the unverified statement that CI had not run on this code with the measured result (the CI runs on `main` are green).

## Definition of done

- [x] `scripts/linecount.sh` ignores `.claude/`, and the line-count step passes on `main`
- [x] `scripts/board.sh --check` and `scripts/priority-list.sh --check` pass after the regeneration
- [x] STATUS.md, the ROADMAP and priority-list.md name each epic with its status from its issue file
- [x] Every measured claim in those documents cites its measurement, or says that none has been made

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- The gate itself is the measurement: `scripts/check.sh` was run on `main` on 2026-11-30 and the line-count step failed on the linked worktree. The other gate steps passed. After this change the full gate is run again before the commit.
