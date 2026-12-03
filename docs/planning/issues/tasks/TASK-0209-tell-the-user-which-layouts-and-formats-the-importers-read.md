---
id: TASK-0209
type: task
title: "Tell the user which layouts and formats the importers read"
status: done
resolution: completed
priority: medium
story: STORY-0078
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [92e54e0c]
pull_requests: []
labels: [m11, ui, docs]
estimate: 3
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0209: Tell the user which layouts and formats the importers read

## Description

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports. The owner answered the open questions the same day (recorded below).

The application does not say what it expects, so users and their AIs guess. The owner did not know which CSV format the application expects.

## Definition of done

- [x] The import dialog lists every format it reads with the layout it expects and a short example, and a Save example button writes a sample file
- [x] The Anki export settings and the Obsidian vault rules are told in words, with a link to a help page
- [x] Error messages name the expected layout
- [x] The help has an Import formats page and the list in the dialog is generated from the same table as the importers
- [x] The prompts of TASK-0205 take their layouts and examples from the same table (the table is ready: `ADAPTERS`, `OBSIDIAN_LAYOUT`; TASK-0205 reads it)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Add a `layout` text and `example` to each `Adapter` record (`xfer_adapters.rs`) so the dialog, the help page and the prompts read one source.
