---
id: STORY-0159
type: story
title: "Embedding-Powered Distractor Generator for Multiple-Choice Exams"
status: done
resolution: completed
priority: medium
epic: EPIC-053
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, rehearsal]
estimate: 5
created: 2026-11-13
updated: 2026-11-16
---

# STORY-0159: Embedding-Powered Distractor Generator for Multiple-Choice Exams

## User story

Generate challenging multiple-choice tests by finding semantically related distractor answers across the active stack using MiniLM vector embeddings.

## Acceptance criteria

- [x] Semantic distractor extractor finds nearest-neighbor answers using MiniLM embeddings
- [x] Multiple-choice question builder generates 4 options (1 correct, 3 plausible distractors)
- [x] Exam simulator integrates multiple-choice sections with automated scoring

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Authentic multiple-choice exam preparation with semantically challenging distractors.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-053
