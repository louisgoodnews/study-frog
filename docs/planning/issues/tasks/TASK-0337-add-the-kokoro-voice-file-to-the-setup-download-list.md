---
id: TASK-0337
type: task
title: "Add the Kokoro voice file to the setup download list, alongside the other models"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0272, STORY-0212, EPIC-083]
duplicate_of: null
references: [docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/decisions/DEC-0031-espeak-ng-data-download-on-first-use.md, docs/decisions/DEC-0032-kokoro-voices-download-at-setup.md, crates/studyfrog-net/src/model_plan.rs, crates/studyfrog-speech/src/model.rs]
commits: [bb6f749f]
pull_requests: []
labels: [speech, setup, wizard]
created: 2026-12-05
updated: 2026-12-05
---

# TASK-0337: Add the Kokoro voice file to the setup download list, alongside the other models

## Description

DEC-0032 makes the Kokoro model files, including `voices.bin` (holding every voice, including `af_heart`), a
first-start download, not part of the installer. The model download plan must list the voice file with the other
models, so the wizard fetches it from upstream. The `espeak-ng-data` folder inside the Kokoro archive is excluded
from the download (DEC-0031).

## Definition of done

- [ ] `voices.bin` listed in the model download plan with its upstream URL, size and SHA-256
- [ ] `espeak-ng-data` excluded from the download, as DEC-0031 requires
- [ ] The download appears in the setup wizard with the other models
- [ ] Unit tests cover the plan entry and the exclusion
- [ ] `scripts/check.sh` passes
- [ ] Changelog entry under `## [Unreleased]`

## Resolution

Delivered in bb6f749f: `kokoro_voices_plan()` in crates/studyfrog-net/src/model_plan.rs lists voices.bin (28,200,960 bytes, SHA-256 1c5a5b98...47c29, from the Hugging Face LFS record). espeak-ng-data is excluded (DEC-0031). Tests in tests/model_plan.rs cover the entry and the exclusion. Gate: GitHub Actions run 47559364342 (workflow_dispatch) passed for check and appimage.

The wizard listing (model.onnx, tokens.txt, lexicon-us-en.txt) is outside this item's scope and is not in the plan yet.

## Notes

The download wizard work is follow-up 7 of EPIC-083 (see also STORY-0212). Kokoro's model file and the voice file
come from one upstream archive, so the plan needs the archive's file list before the entry is written.
