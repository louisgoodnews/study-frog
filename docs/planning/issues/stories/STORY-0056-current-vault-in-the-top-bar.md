---
id: STORY-0056
type: story
title: "Current vault in the top bar"
status: done
resolution: completed
priority: medium
epic: EPIC-023
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [07be5c3b]
pull_requests: []
labels: [m10, ui]
estimate: 2
created: 2026-11-02
updated: 2026-11-13
---

# STORY-0056: Current vault in the top bar

## User story

Show which vault is open, because several vaults and profiles can be used and the bar does not say which one is active.

## Acceptance criteria

- [x] The top bar shows the name of the open vault next to the StudyFrog name
- [x] A long name is shortened with an ellipsis and the full name and path are in a tooltip

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

### Design Notes

This reverses STORY-0041, which removed the vault folder name from the bar, status line and notices. The owner now asks for the name in the bar. Show the folder name only (not the path) in the bar; the path appears only in the tooltip. Status line and notices stay as STORY-0041 left them unless the owner says otherwise. Update `docs/specs/UX_EVIDENCE.md` with the reason for the reversal.

Tasks: TASK-0128.

### Open Questions

The owner confirmed on 2026-11-02 that reversing STORY-0041 is wanted. Still open: folder name or profile name when they differ? Proposal: the folder name, with the profile in the tooltip.
