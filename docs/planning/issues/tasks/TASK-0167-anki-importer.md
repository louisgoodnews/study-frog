---
id: TASK-0167
type: task
title: "Anki importer"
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
commits: [06d18a4a, 482fb76e]
pull_requests: []
labels: [m10, app, ext]
estimate: 5
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0167: Anki importer

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Write the adapter: zip, SQLite collection, media map, mapping to the interchange model.

## Definition of done

- [x] Decks become stacks, basic and cloze notes become cards, and tags and pictures are kept
- [x] Review history is imported as reviews and the schedule is adapted from it, with a checkbox to leave it out
- [x] A corpus of broken and hostile .apkg files neither crashes nor hangs the app

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The import engine task of STORY-0065.
