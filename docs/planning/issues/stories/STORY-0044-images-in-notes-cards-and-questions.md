---
id: STORY-0044
type: story
title: "Images in notes, cards and questions"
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
commits: [e0394d43]
pull_requests: []
labels: [m8, ui]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0044: Images in notes, cards and questions

## User story

Images in notes, cards and questions.

## Acceptance criteria

- [x] Images are copied into the vault, referenced from Markdown and shown in the editor, preview and rehearsal

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner reviewed the app again and asked for a knowledge workspace: an item page, images, subjects, reports, an AI agent and more.

### Design Notes

Pictures live in the vault's assets folder (png, jpg, gif up to 20 MB), are referenced as ![alt](assets/name.png) and drawn by view/image.rs, which loads them itself because egui's image widget prints a warning sign the bundled fonts cannot draw. Needs an image loader (egui_extras).
