---
id: STORY-0155
type: story
title: "PDF Visual Bounding Box Cropping"
status: done
resolution: completed
priority: medium
epic: EPIC-051
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, pdf]
estimate: 5
created: 2026-11-13
updated: 2026-11-13
---

# STORY-0155: PDF Visual Bounding Box Cropping

## User story

Implement rectangular lasso cropping in the PDF reader, frontmatter coordinate metadata persistence, and excerpt rasterization caching.

## Acceptance criteria

- [x] Lasso selection tool in PDF viewer enables dragging rectangular bounding boxes
- [x] Frontmatter coordinate format source: path#page=N&bbox=x,y,w,h is parsed and rendered
- [x] Cropped excerpts are rasterized and cached in LRU memory and disk storage

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Visual capture from PDF textbooks into flashcards.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-051
