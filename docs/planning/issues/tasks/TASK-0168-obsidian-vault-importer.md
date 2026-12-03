---
id: TASK-0168
type: task
title: "Obsidian vault importer"
status: done
resolution: completed
priority: medium
story: STORY-0067
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [06d18a4a, 37fee5d0, d103240d, db57037d]
pull_requests: []
labels: [m10, app, ext, md]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0168: Obsidian vault importer

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Write the adapter for an Obsidian folder.

## Definition of done

- [x] Folders become stacks, Markdown files become notes with their front-matter, wikilinks, tags and pictures kept
- [x] Syntax StudyFrog does not support is kept as text and counted in the preview

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The import engine task of STORY-0065.
