---
id: DEC-0001
title: "Epics do not count against the WIP limit"
status: superseded by DEC-0021
date: 2026-12-01
decided_by: owner
related: [TASK-0318]
---

## Context
An epic seldom holds the specific task being done, so counting epics against the WIP limit of 3 blocked work that could proceed.

## Options
- Keep counting epics: the limit stays strict, but the board blocks a story from starting while its own epic is open.
- Count only stories, tasks, subtasks and bugs (chosen).

## Decision
Only stories, tasks, subtasks and bugs count toward the WIP limit of 3. Epics do not.

## Consequences
`tools/repo-lint` counts the four kinds; column headings still count every kind of item (TASK-0318).
