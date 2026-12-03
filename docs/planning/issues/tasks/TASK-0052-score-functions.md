---
id: TASK-0052
type: task
title: "Score functions"
status: done
resolution: completed
priority: medium
story: STORY-0024
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [264ba850]
pull_requests: []
labels: [m6, slm]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0052: Score functions

## Description

Scoring contract v1.

Score functions.

## Definition of done

- [x] Text normalised (NFC, trimmed, whitespace collapsed) before embedding
- [x] Best cosine over reference and accepted answers; rubric points blended 0.6/0.4
- [x] Verdict bands Correct / Partial (within 0.2) / Incorrect; verdict suggests a rating
- [x] An in-house lexical runtime (hashed words, word pairs, character trigrams) works offline with no download

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Build vs buy (P10): the lexical runtime is about 100 lines and needs no model; it measures shared wording, not meaning, and says so in its docs. `unicode-normalization` is kept for NFC (tables are a hard general problem).

### Dependencies

TASK-0049.
