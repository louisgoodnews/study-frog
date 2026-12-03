---
id: STORY-0163
type: story
title: "GGUF Model Catalog, Downloader, and Streaming Generation"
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
labels: [m13, slm]
estimate: 5
created: 2026-11-13
updated: 2026-11-16
---

# STORY-0163: GGUF Model Catalog, Downloader, and Streaming Generation

## User story

Deliver a vetted GGUF model catalog, resumable HTTP model downloader with checksum verification, and token streaming in chat and exam interfaces.

## Acceptance criteria

- [x] Catalog supports Qwen2.5-1.5B-Instruct and SmolLM2-360M GGUF models with SHA-256 validation
- [x] 1-click model download manager supports HTTP Range resumption and progress reporting
- [x] Server-Sent Events (SSE) streaming client delivers token-by-token responses to UI

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

User-friendly model acquisition and responsive token generation.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-055
