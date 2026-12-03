---
id: TASK-0065
type: task
title: "Example card type and importer"
status: done
resolution: completed
priority: medium
story: STORY-0031
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [97fb109b]
pull_requests: []
labels: [m8, ext, ui]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0065: Example card type and importer

## Description

Example card type and importer.

## Definition of done

- [x] A tab-separated importer and a cloze card type in `examples/studyfrog-ext-example`, depending on `studyfrog-ext` only (checked by `scripts/check-deps.sh`)
- [x] The UI offers card types in the new-card form and an Import from a file panel; cards are written through the service with one reindex
- [x] Bad lines and sources are reported with their reason

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`service::import`, `ui::import_ui`, `ui::exec_import`; the application registers the example with one call; the file dialog is injected through `Host`.

### Dependencies

TASK-0064.
