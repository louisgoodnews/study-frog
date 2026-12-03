---
id: TASK-0041
type: task
title: "Preview renderer"
status: done
resolution: completed
priority: medium
story: STORY-0018
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [56ec9892]
pull_requests: []
labels: [m4, ui, md]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0041: Preview renderer

## Description

pulldown-cmark per ADR 0005 (hard general problem, P10).

Preview renderer.

## Definition of done

- [x] CommonMark preview with wikilinks as clickable links
- [x] Renders cards as front/back

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-md::blocks::parse_blocks` turns Markdown into a block-and-span model (pulldown-cmark + wikilinks via `split_wikilinks`; links inside code or ordinary links stay literal). The editor caches the blocks and re-parses only the field that changed, so drawing allocates no parse results per frame. Wikilinks resolve by title (case-insensitive); aliases are not indexed yet. Cards render as front/back areas in the editor preview.

### Dependencies

TASK-0040.
