---
id: STORY-0224
type: story
title: "Edit and view choice items: options and correct answers in the editor and the item viewer"
status: done
resolution: completed
priority: medium
epic: EPIC-072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f14e0349, c4d0035b, 9605813e, 01b9a1a3, 84d223af, 6e860831]
pull_requests: []
labels: [m14, ui, md]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0224: Edit and view choice items: options and correct answers in the editor and the item viewer

## User story

Show choice items as options in the editor and the viewer, and keep the Markdown as the stored form.

## Acceptance criteria

- [x] Option list editing with correct/wrong switch, writing Markdown
- [x] Viewer and Details show the options and the correct ones
- [x] No silent save with zero correct options
- [x] Confirmation before a choice item becomes open text

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Choice items are data in the Markdown body (STORY-0220), so the editor shows the raw text and nothing shows the choices
as choices. The owner reported that choice items cannot be edited or viewed.

### Design Notes

The Markdown stays the source of truth; the option list is a view of the same text. Reuse the editor's existing save path.

### Dependencies

- STORY-0220 (parser).

### Open Questions

- None.
