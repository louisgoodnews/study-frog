---
id: EPIC-050
type: epic
title: "FrogCanvas: 2D Spatial Mind-Map and Concept Board"
status: done
resolution: completed
priority: medium
milestone: MS-015
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [803f66cd]
pull_requests: []
labels: [m13, graph, ui]
created: 2026-11-13
updated: 2026-11-30
---

# EPIC-050: FrogCanvas: 2D Spatial Mind-Map and Concept Board

## Summary

Visual thinkers and learners synthesizing complex domains need spatial layouts to structure concepts beyond linear lists or outliners.

Deliver FrogCanvas: an infinite 2D spatial canvas connecting cards, notes, and PDF visual crops with force-directed layouts and spatial persistence in _canvas.toml.

## Acceptance criteria

- [x] Stack directories support optional _canvas.toml spatial layout serialization
- [x] Spatial quadtree indexing provides viewport culling with 60 FPS pan and zoom
- [x] Cards, notes, and visual PDF excerpts can be arranged, clustered, and connected
- [x] Interactive 2D canvas view with node dragging, edge linking, and card previews
- [x] Canvases open from their stack and save their layout in the app (STORY-0256)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

See docs/v0.9.0-roadmap.md.
