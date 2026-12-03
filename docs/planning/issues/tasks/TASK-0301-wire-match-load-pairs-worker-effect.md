---
id: TASK-0301
type: task
title: "Wire MatchEffect::LoadPairs worker job and remove biology demo fallback"
status: done
resolution: completed
priority: medium
story: STORY-0244
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 68405e1e]
pull_requests: []
labels: [m14, ui]
estimate: 2
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0301: Wire MatchEffect::LoadPairs worker job and remove biology demo fallback

## Description

Part of `STORY-0244`. Connects `studyfrog-service`'s pair loader (`TASK-0300`) to `studyfrog-ui`'s Elm-style update loop and worker.

Add `MatchEffect::LoadPairs` and `MatchMsg::PairsLoaded(Result<Vec<(String, String)>, String>)` in `studyfrog-ui`, execute it on the worker, and trigger it automatically on navigating to `Screen::Match` or updating scope/filter.

## Definition of done

- [x] Navigating to `Screen::Match` or changing scope dispatches `MatchEffect::LoadPairs` on the worker and populates `MatchUiState` with real vault pairs
- [x] `view/match_grid.rs` no longer dispatches `default_match_pairs()` on live vaults; `default_match_pairs()` is reserved for tests only
- [x] `MatchMsg::NewRound` samples a fresh randomized subset from the loaded vault pool

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Preserve clean `Effect` separation (no blocking I/O on the UI thread).

### Dependencies

- `STORY-0244`, `TASK-0300`
