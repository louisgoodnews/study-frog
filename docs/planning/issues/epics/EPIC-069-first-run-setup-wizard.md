---
id: EPIC-069
type: epic
title: "First-run setup wizard: vault, local model (Ollama), remote provider and the MiniLM model"
status: done
resolution: completed
priority: medium
milestone: MS-017
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [16f047d6, 067a3f5a, c48dd40d, 5d5d85b5, 62f8e5e9]
pull_requests: []
labels: [m14, slm, ui, tooling]
created: 2026-11-25
updated: 2026-11-29
---

# EPIC-069: First-run setup wizard: vault, local model (Ollama), remote provider and the MiniLM model

## Summary

A new user meets the vault chooser first and has to find the local-model setup on their own. The models are optional
but make the assessment and exam features work (semantic answer comparison needs MiniLM; scoring and generation need a
local or remote model). Setting them up in one guided pass at first boot removes that gap.

Extend the first-boot flow with a sequence of optional steps. The wizard reuses the pieces that already exist: the vault
chooser, the hardware audit and Ollama status of STORY-0206, the remote providers of STORY-0083 and STORY-0084, and the
`ureq` download code in `studyfrog-net`.

## Acceptance criteria

- [x] Steps after the vault: local model (Ollama), remote provider, MiniLM, summary; each step can be skipped and the wizard can be left at any time
- [x] Local-model step shows the STORY-0206 audit and the suggestions for this machine, with the reason for each rank
- [x] Remote-provider step is opt-in and states that the text sent for scoring leaves the machine
- [x] MiniLM and suggested model downloads each show size and source and start only on a click; progress and failure are shown; checksums are verified
- [x] Wizard can be run again from Settings

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Downloads use the Hugging Face source for the MiniLM model: `sentence-transformers/all-MiniLM-L6-v2` (config.json, tokenizer.json, model.safetensors) into `~/.local/share/studyfrog/models/all-MiniLM-L6-v2`, the folder the candle tests read. The same files were installed by hand on 2026-11-25.
- Step state is a pure function of settings and what is installed, so the flow can be tested without a window.

### Dependencies

- STORY-0206 (Ollama assistant, done), STORY-0083 and STORY-0084 (remote providers, done), TASK-0050 (candle embedder, done).

### Open Questions

- Resolved 2026-11-25: STORY-0206's "no other host" wording was rewritten by the owner. Any model provider is allowed,
  provided the source is shown and the user confirms before anything is contacted or downloaded.
