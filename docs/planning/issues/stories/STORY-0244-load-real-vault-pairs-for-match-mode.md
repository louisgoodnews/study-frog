---
id: STORY-0244
type: story
title: "Load real front/back pairs from vault flashcards and questions for Match mode"
status: done
resolution: completed
priority: medium
epic: EPIC-075
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 68405e1e]
pull_requests: []
labels: [m14, rehearse, service]
estimate: 5
created: 2026-11-26
updated: 2026-11-26
---

# STORY-0244: Load real front/back pairs from vault flashcards and questions for Match mode

## User story

Build real vault pair loading across `studyfrog-service` and `studyfrog-ui`:
- Service-layer pure extraction of `Card` front/back and `Question` prompt/answer pairs with scope filtering and Markdown cleanup.
- Async worker effect (`MatchEffect::LoadPairs`) wired into `studyfrog-ui` so Match mode loads live vault pairs automatically on navigation and scope changes.

## Acceptance criteria

- [x] `studyfrog-service` extracts real prompt/answer pairs from vault Cards (front/back) and Questions (prompt/answer) filtered by scope (entire vault, selected stacks, or due/weak items)
- [x] Markdown formatting is stripped cleanly into concise tile text and empty or duplicate pairs are skipped
- [x] Opening Match mode or changing scope dispatches an async worker effect that loads vault pairs instead of hardcoded biology demo cards
- [x] Dealing a new round samples a fresh randomized subset of pairs from the loaded deck

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Match mode (`EPIC-075`) currently dispatches `default_match_pairs()` (hardcoded biology cards) on screen entry and its unused `StartFromVault` handler only fabricates `"Answer for <title>"` strings from item titles.

### Design Notes

- Keep `default_match_pairs()` strictly for tests/fixtures, never as a silent runtime fallback when a vault is open.
- Follow Invariant P1 (pure free functions) and P6 ($\le 250$ LOC per file).

### Dependencies

- `EPIC-075`
- Child tasks: `TASK-0300`, `TASK-0301`
