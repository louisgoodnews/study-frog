---
id: STORY-0249
type: story
title: "Verify and preserve Question items and answer types across all import formats"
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
commits: [bd67e60f, d745b63d]
pull_requests: []
labels: [m14, import, service, qa]
estimate: 3
created: 2026-11-26
updated: 2026-11-26
---

# STORY-0249: Verify and preserve Question items and answer types across all import formats

## User story

Audit all supported importers for `Question` items and answer types, fix any preservation gaps in `studyfrog-service`, and cover them with integration tests (`TASK-0312`).

## Acceptance criteria

- [x] Question items and their answer types (`open`, `single`, `multiple`, `case`, `cloze`) are audited across all supported import formats
- [x] Front-matter metadata (including `answer_type` and choice options) survives import and export -> import round-trips without data loss
- [x] Automated service tests verify Question and answer-type import fidelity

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

With choice questions (`EPIC-072`) and other question answer types (`open`, `single`, `multiple`, `case`, `cloze`) supported in StudyFrog, the universal import/export pipeline (`xfer_*`) needs verification to ensure questions and their answer types import and round-trip cleanly without silent data loss.

### Design Notes

- Child task: `TASK-0312`

### Dependencies

- `EPIC-072`
