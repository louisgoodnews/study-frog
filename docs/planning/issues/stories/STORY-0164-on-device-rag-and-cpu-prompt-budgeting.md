---
id: STORY-0164
type: story
title: "On-Device Vault RAG Pipeline and CPU Prompt Budgeting"
status: done
resolution: completed
priority: medium
epic: EPIC-055
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, service]
estimate: 5
created: 2026-11-13
updated: 2026-11-16
---

# STORY-0164: On-Device Vault RAG Pipeline and CPU Prompt Budgeting

## User story

Implement local on-device RAG: embed notes with MiniLM, store vectors in SQLite, assemble top-3 context snippets, and enforce strict 1024-token prompt budgeting.

## Acceptance criteria

- [x] SQLite table vault_embeddings stores 384-dimensional MiniLM note embeddings
- [x] Cosine vector similarity ranking retrieves top relevant vault snippets in sub-15ms
- [x] Strict 1024-token prompt budgeting limits CPU prefill latency to under 3.5 seconds
- [x] UI displays distinct 'Thinking / Analyzing vault...' feedback during prefill phase

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Grounding assistant answers in user notes without exceeding CPU compute limits.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-055
