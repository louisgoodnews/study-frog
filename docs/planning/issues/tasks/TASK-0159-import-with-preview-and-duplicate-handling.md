---
id: TASK-0159
type: task
title: "Import with preview and duplicate handling"
status: done
resolution: completed
priority: medium
story: STORY-0065
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d6975e2e]
pull_requests: []
labels: [m10, app, ext]
estimate: 5
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0159: Import with preview and duplicate handling

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add decoders and the dry-run engine and register the formats in the extension registry.

## Definition of done

- [x] A dry run reports creates, duplicates and errors without writing
- [x] The user chooses to skip, replace or keep both for duplicates, and nothing is written on a cancel
- [x] Malformed and hostile files cannot crash the app, shown by a corpus test
- [x] The existing TSV import runs through the same path

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The specification task of this story.
