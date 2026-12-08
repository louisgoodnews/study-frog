---
id: EPIC-094
type: epic
title: "Image editor inside the application"
status: backlog
resolution: null
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-093]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [images, ui]
created: 2026-12-07
updated: 2026-12-07
---

# EPIC-094: Image editor inside the application

## Summary

Let a user prepare an image without leaving StudyFrog: crop, rotate, resize and annotate it, then place it in an
item's Markdown (EPIC-093). No external editor is needed for the common cases.

## Acceptance criteria

- [ ] A user can crop, rotate and resize an image inside the app
- [ ] A user can add simple annotations (text and marks) to an image
- [ ] The edited image is saved to the vault, and the original is kept unless the user removes it
- [ ] Editing a large image stays responsive on the reference machine (measured, not estimated)
- [ ] The editor is usable from the keyboard

## Resolution

When closed: what was delivered. When dropped: why.

## Notes

Depends on the storage decision in EPIC-093. Related: EPIC-093 (inline images in item Markdown).
