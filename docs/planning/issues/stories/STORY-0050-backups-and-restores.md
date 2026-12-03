---
id: STORY-0050
type: story
title: "Backups and restores"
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

# STORY-0050: Backups and restores

## User story

Backups and restores.

## Acceptance criteria

- [x] A backup holds the vault content and the configuration, and optionally the keys
- [x] A restore brings them back after a check and a confirmation

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner asked for this after reviewing the app on 2026-10-30.

### Design Notes

service::backup and restore write and read a plain tar (service::tar), with manifest.toml first, a VACUUM INTO copy of the database, the vault files, and optionally settings and keys. A restore goes into a new or empty folder. A zip-like archive written to a folder the user picks; the database is rebuilt from the files.
