---
id: TASK-0128
type: task
title: "Vault name next to the StudyFrog name in the bar"
status: done
resolution: completed
priority: medium
story: STORY-0056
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

# TASK-0128: Vault name next to the StudyFrog name in the bar

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add a vault label to the bar in `view/bars.rs`, fed from the open vault in state.

## Definition of done

- [x] The bar shows the vault name next to the StudyFrog name
- [x] Long names are shortened; the tooltip carries the full name and path
- [x] A headless view test and the accessibility audit cover it, and UX_EVIDENCE.md records the reversal of STORY-0041

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The name comes from the open vault's folder (`vault_label` in `chrome.rs`, pure and tested), cut at 24 characters; the tooltip says "Open vault: <path>". Where the folder name and the profile differ, the folder name is shown. Not seen in a real window; tested headless with the accessibility audit.
