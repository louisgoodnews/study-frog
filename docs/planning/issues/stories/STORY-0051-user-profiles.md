---
id: STORY-0051
type: story
title: "User profiles"
status: done
resolution: completed
priority: medium
epic: EPIC-021
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f082bdef]
pull_requests: []
labels: [m8, ui]
estimate: 5
created: 2026-10-31
updated: 2026-11-13
---

# STORY-0051: User profiles

## User story

User profiles.

## Acceptance criteria

- [x] More than one profile can exist, each with its own settings and recent vaults
- [x] The profile menu switches between them

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner asked for this after reviewing the app on 2026-10-30.

### Design Notes

profiles.toml in the config folder; the Default profile keeps app.toml in the config folder itself, the others live in profiles/<slug>/ with their own settings and keys. Per-profile directory under the config dir.
