---
id: TASK-0088
type: task
title: "Setting to compare answers by word matching only"
status: done
resolution: completed
priority: medium
story: STORY-0035
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [502e0b13]
pull_requests: []
labels: [m6, followup]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0088: Setting to compare answers by word matching only

## Description

An open flag from STATUS.md.

Setting to compare answers by word matching only.

## Definition of done

- [x] answer_engine = auto or words in app.toml, and a choice on the Settings screen
- [x] With words the language model is never loaded

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`AnswerEngine` in core, parsed by config, honoured per comparison by the executor.
