---
id: TASK-0020
type: task
title: "Schema structs and validation"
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
commits: [2df80399]
pull_requests: []
labels: [m2, md]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0020: Schema structs and validation

## Description

Spec: docs/specs/markdown-schema.md.

Schema structs and validation.

## Definition of done

- [x] Typed front-matter structs per kind (stack, note, card, question) with defaults
- [x] Validation errors carry file and key; duplicate ids detected
- [x] Unknown keys preserved in a remainder map

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Docs (`NoteDoc`, `CardDoc`, ...) carry no stack reference: stack membership comes from the folder (scanner). Validation lives in `build.rs`: ULID id, non-blank single-line title/tags/aliases (no control or line-break characters), RFC 3339 timestamps (years 0000-9999), `min_score` in [0,1], `srs.request_retention` in (0,1); unknown `srs` override keys are an error (never silently dropped). Duplicate ids: `validate::find_duplicate_ids`. Unknown keys are kept verbatim (`RawEntry`). ULID and RFC 3339 codecs are in-house (P10).

### Open Questions

Where do remainder keys live in core types (side table keyed by Uid vs field)?
