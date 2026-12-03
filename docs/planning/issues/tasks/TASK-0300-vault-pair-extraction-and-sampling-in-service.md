---
id: TASK-0300
type: task
title: "Vault flashcard and question pair extraction and sampling in studyfrog-service"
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
labels: [m14, rehearse, service]
estimate: 2
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0300: Vault flashcard and question pair extraction and sampling in studyfrog-service

## Description

Part of `STORY-0244`. Match mode needs real front/back and prompt/answer text from the vault instead of item titles or hardcoded biology cards.

Add a `match_pairs` module in `studyfrog-service` that loads cards and questions matching the requested scope, strips Markdown syntax into clean tile strings, deduplicates, and returns the pair pool for round sampling.

## Definition of done

- [x] A pure service function reads Card front/back and Question prompt/answer pairs from the open vault filtered by scope (all vault, selected stack folders, due/weak filter)
- [x] Markdown formatting is stripped into clean plain text and empty or duplicate pairs are skipped
- [x] A deterministic sampler draws fresh N-pair rounds from the full pair pool using a seed

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Reuse existing `studyfrog-store` item loading and `studyfrog-md` parsing helpers; keep files $\le 250$ LOC (P6).

### Dependencies

- `STORY-0244`
