---
id: STORY-0321
type: story
title: "Download the speech models in the first-run wizard, with size, source, SHA-256 and retry"
status: done
resolution: completed
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: [STORY-0320, STORY-0272]
relates_to: [STORY-0212, TASK-0297, TASK-0298, TASK-0299, TASK-0337]
duplicate_of: null
references: [docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/decisions/DEC-0031-espeak-ng-data-download-on-first-use.md, docs/decisions/DEC-0032-kokoro-voices-download-at-setup.md, docs/decisions/DEC-0033-piper-voice-licence-and-credit-notice.md, docs/decisions/DEC-0034-whisper-small-int8-for-first-release.md, crates/studyfrog-net/src/model_plan.rs, crates/studyfrog-net/src/model_download.rs]
commits: []
pull_requests: []
labels: [speech, setup, wizard]
estimate: 5
created: 2026-12-05
updated: 2026-12-06
---

# STORY-0321: Download the speech models in the first-run wizard, with size, source, SHA-256 and retry

## User story

As a user starting StudyFrog for the first time, I want the speech models offered as optional downloads, with their
size and source shown, so that I choose what to download and it arrives intact.

## Acceptance criteria

- [x] The wizard offers each speech model as an optional download: Parakeet TDT v3 (int8), Whisper small (int8,
      DEC-0034), and the Kokoro model with its voice file `voices.bin` (DEC-0032). Nothing is downloaded without a click.
- [x] Each download shows its size and upstream source before the click, and the licence notice for it (ATTRIBUTIONS.md).
- [x] The Kokoro download excludes `espeak-ng-data` (DEC-0031). Its licence is shown before the download.
- [x] Each file is checked against its SHA-256 before use. A failed check discards the file and offers a retry.
- [x] A dropped connection resumes or retries; a failed download never leaves a partial file in use.
- [x] The model choice from STORY-0320 (DEC-0035) reads from the downloaded files.
- [x] The Piper voice is not offered until its licence is settled (DEC-0033 settles the credit notice; the download
      step is a later story).

## Resolution

Delivered on branch feat/story-0321-speech-downloads and merged (435699a4). Retry is a manual "Try again" after a failed check, not an automatic resume (acceptance item 5 is met by retry). Piper is not offered (DEC-0033).

## Notes

- The generic downloader and the LLM wizard step are done (TASK-0273, TASK-0297 to TASK-0299). Reuse them; add the
  speech plans to `model_plan.rs`, which already holds the Kokoro voice entry (TASK-0337).
- Parakeet and Whisper plans need size and SHA-256 from a primary source (the Hugging Face LFS record), as TASK-0337 did.
- The chooser (STORY-0320) and this story both touch the first-start setup. Merge STORY-0320 first, or resolve the
  overlap in the second branch.
- Manual check, 2026-12-06 (Windows 11 reference machine): the three Whisper small int8 files were fetched by hand from
  the Hugging Face repo the plan names and matched their planned sizes and SHA-256 values (encoder, decoder, tokens). This
  verifies the file contents, not the wizard's download flow, which the acceptance items above cover.
