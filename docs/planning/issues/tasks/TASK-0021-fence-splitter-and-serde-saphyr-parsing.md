---
id: TASK-0021
type: task
title: "Fence splitter and serde-saphyr parsing"
status: done
resolution: completed
priority: medium
story: STORY-0009
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [9c29eb73, 2df80399]
pull_requests: []
labels: [m2, md]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0021: Fence splitter and serde-saphyr parsing

## Description

P10 applied: in-house splitter, no gray_matter (ADR 0005 amendment). Prototype: tools/repo-lint/src/issues.rs.

Fence splitter and serde-saphyr parsing.

## Definition of done

- [x] `split_front_matter` handles `---` fences, CRLF, missing trailing newline and absent front-matter
- [x] Typed deserialisation and serialisation via serde-saphyr
- [x] Key order preserved on rewrite

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

**Spike result:** key order is no longer a serde-saphyr concern. Top-level keys are split into verbatim blocks (`fence::split_blocks`); only known keys go through serde-saphyr. Known keys are written in canonical order with defaults omitted; unknown keys (including keys valid only for another kind) are kept byte-for-byte after them in their original relative order. Comments attached to known keys are not preserved on rewrite. serde-saphyr quoting verified against 28 YAML-lookalike scalars plus 1000 random documents.

### Dependencies

TASK-0020.

### Open Questions

None (answered in Design Notes).
