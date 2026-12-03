---
id: TASK-0288
type: task
title: "SQLite schema migration and local classroom session store in studyfrog-store"
status: done
resolution: completed
priority: medium
story: STORY-0208
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f0cbee95, d81db19d, 6f129ff5]
pull_requests: []
labels: [m14, store]
estimate: 3
created: 2026-11-23
updated: 2026-11-23
---

# TASK-0288: SQLite schema migration and local classroom session store in studyfrog-store

## Description

Part of `STORY-0208`. Classroom sessions must persist locally across app restarts so students can resume lectures, finish assignments, and review past feedback.

Add the next sequential SQLite migration and `classroom` persistence module in `studyfrog-store`:
- Store session headers, source references, participant rosters, ordered chat turns, solo/group task assignments, group members, submissions, and grades.
- Provide pure Markdown export rendering a session's transcript, assignments, submissions, and grades.

## Definition of done

- [x] A new SQLite migration in `studyfrog-store` creates normalized tables for classroom sessions, participants, chat turns, assignments, group memberships, submissions, and grades
- [x] Repository free functions save, load, list, update, and delete full classroom sessions atomically, plus export a session to Markdown
- [x] Integration tests verify round-trip persistence across store reopen and cascading deletes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Use parameterized SQL queries and transactions so partial writes never corrupt a session.
- Keep migration idempotent and compatible with existing vault databases.

### Dependencies

- `STORY-0208`, `TASK-0287`
