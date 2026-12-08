---
id: EPIC-093
type: epic
title: "Inline images in item Markdown"
status: backlog
resolution: null
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [markdown, images]
created: 2026-12-07
updated: 2026-12-07
---

# EPIC-093: Inline images in item Markdown

## Summary

Items (cards, notes and the like) hold Markdown. Let a user place an image inside that Markdown, so that the image
shows in the item where the text refers to it. The image is stored with the vault, not linked to an outside file
that may move or disappear.

## Acceptance criteria

- [ ] An item's Markdown can reference an image stored in the vault, and the image renders inline
- [ ] Images are stored in the vault with a stable reference, and survive export and import
- [ ] A missing or unreadable image shows a visible placeholder, not a crash or a blank gap
- [ ] Image size stays within a measured memory budget on the reference machine
- [ ] Image references survive a vault backup and restore

## Resolution

When closed: what was delivered. When dropped: why.

## Notes

The image editor that creates or changes these images is tracked in EPIC-094. The Markdown syntax, the storage
location and the decoding crate are open questions for research (see the research note this epic will link to).
