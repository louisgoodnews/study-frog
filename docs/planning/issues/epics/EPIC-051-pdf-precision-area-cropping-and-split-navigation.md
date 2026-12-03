---
id: EPIC-051
type: epic
title: "PDF Precision Area Cropping and 1-Click Split Navigation"
status: done
resolution: completed
priority: medium
milestone: MS-015
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, pdf, ui]
created: 2026-11-13
updated: 2026-11-16
---

# EPIC-051: PDF Precision Area Cropping and 1-Click Split Navigation

## Summary

Students studying histology, engineering, anatomy, and mathematics rely heavily on textbook diagrams that lose context when converted to pure text.

Enable visual rectangular area cropping from PDFs into cards with persistent source coordinate anchors and instant 1-click split-screen document jumping.

## Acceptance criteria

- [x] Lasso rectangular selection tool crops visual PDF regions directly into cards
- [x] Coordinate frontmatter anchor format tracks source document, page, and bounding box
- [x] 1-click split navigation button opens PDF viewer beside rehearsal card flashing the excerpt
- [x] LRU memory and disk rasterization cache maintains 60 FPS rehearsal pacing

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

See docs/v0.9.0-roadmap.md.
