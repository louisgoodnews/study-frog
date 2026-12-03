---
id: EPIC-055
type: epic
title: "Offline Local SLM Internal Assistant"
status: done
resolution: completed
priority: medium
milestone: MS-015
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [16b9cedd, 5cac1392, 9973d34e]
pull_requests: []
labels: [m13, slm, agent]
created: 2026-11-13
updated: 2026-11-23
---

# EPIC-055: Offline Local SLM Internal Assistant

## Summary

Students require intelligent tutoring, card extraction, and question answering without cloud subscriptions, paid API keys, or privacy leakage.

Deliver a permanent, fully offline internal AI assistant powered by a managed local background sidecar running Qwen2.5-1.5B with on-device RAG and strict CPU prompt budgeting.

## Acceptance criteria

- [x] Managed local background sidecar supervisor runs Qwen2.5-1.5B-Instruct on loopback port
- [x] Automatic 5-minute idle shutdown ensures 100% RAM reclamation (0 MB idle footprint)
- [x] Local on-device RAG queries SQLite vault embeddings for grounded answers
- [x] Strict 1024-token prompt budgeting limits CPU prefill latency to under 3.5 seconds
- [x] Streaming token generation delivers real-time assistant responses via SSE

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

See docs/v0.9.0-roadmap.md.
