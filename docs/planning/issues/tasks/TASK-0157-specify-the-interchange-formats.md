---
id: TASK-0157
type: task
title: "Specify the interchange formats"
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
labels: [m10, docs, decision]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0157: Specify the interchange formats

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Write the formats down before building them.

## Definition of done

- [x] docs/specs/interchange.md defines the JSON schema with its version, the CSV columns, the Markdown layout and how duplicates and conflicts are decided
- [x] The spec names Anki and Obsidian as the first importers and says how a new format adapter is added

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.
