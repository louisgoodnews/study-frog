---
id: TASK-0163
type: task
title: "User-added and user-edited help pages"
status: done
resolution: completed
priority: medium
story: STORY-0066
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e795388d]
pull_requests: []
labels: [m10, ui, md, store]
estimate: 5
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0163: User-added and user-edited help pages

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the wiki folder to the vault scanner and the editing to the help screen.

## Definition of done

- [x] A user can create a page, edit it, rename it and delete it, and it is stored as Markdown under wiki/ in the vault
- [x] Supplied pages are read-only but can be copied into a user page
- [x] User pages appear in the page tree and the help search, and are included in backups

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The vault scanner skips the `wiki/` folder at the vault root for Markdown, so user pages are not items (a stack folder named `wiki` at the root is no longer indexed). Backups take every file, so they take the pages.

### Dependencies

The viewer task of this story.
