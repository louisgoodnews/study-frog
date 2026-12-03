---
id: STORY-0212
type: story
title: "First-run wizard: optional model setup after the vault, with confirmed downloads"
status: done
resolution: completed
priority: medium
epic: EPIC-069
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [16f047d6, 067a3f5a, 0ce03159, ef0f1d13, 02cde2a4, 2de293f1, 460a58bf, 19df1eec, f2cdfe1b, 5d5d85b5, 62f8e5e9]
pull_requests: []
labels: [m14, slm, ui, tooling]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0212: First-run wizard: optional model setup after the vault, with confirmed downloads

## User story

A pure step model (TASK-0297), confirmed downloads with checksums (TASK-0298), and the screens with Settings and control
protocol hooks (TASK-0299).

## Acceptance criteria

- [x] Optional steps after the vault, each skippable
- [x] Confirmed, checksum-verified downloads with retry
- [x] Reopen from Settings and from the control protocol

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

See EPIC-069.

### Design Notes

Step order: local model, remote provider, MiniLM, summary. Remote providers are opt-in.

### Dependencies

- EPIC-069; STORY-0206, STORY-0083, STORY-0084.

### Open Questions

- Resolved 2026-11-25: STORY-0206 now allows any model provider with the source shown and confirmed.
