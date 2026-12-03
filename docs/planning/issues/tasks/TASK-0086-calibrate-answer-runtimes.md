---
id: TASK-0086
type: task
title: "Calibrate the answer runtimes"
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

# TASK-0086: Calibrate the answer runtimes

## Description

An open flag from STATUS.md.

Calibrate the answer runtimes.

## Definition of done

- [x] Each runtime reports a pivot and scores are stretched around it
- [x] A labelled set of 44 answers measures both runtimes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The earlier worry that 0.7 is too strict for the semantic runtime came from 10 trivial pairs and was wrong; word matching was the one that needed a pivot (0.44). Wrong-fact answers cannot be told apart by similarity (documented).
