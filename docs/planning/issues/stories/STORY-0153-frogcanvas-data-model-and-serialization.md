---
id: STORY-0153
type: story
title: "FrogCanvas Data Model and Spatial Serialization"
status: done
resolution: completed
priority: medium
epic: EPIC-050
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, graph]
estimate: 5
created: 2026-11-13
updated: 2026-11-13
---

# STORY-0153: FrogCanvas Data Model and Spatial Serialization

## User story

Implement pure data representations of spatial canvas nodes, edges, and frames, with TOML serialization and quadtree viewport culling.

## Acceptance criteria

- [x] Data structs represent CanvasNode, CanvasEdge, CanvasFrame, and CanvasDoc
- [x] Serialization and deserialization to _canvas.toml in stack directories
- [x] Spatial quadtree index efficiently queries nodes and edges within viewport bounds

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Part of STORY-0153.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-050
