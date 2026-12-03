# DEC-0020: Read-aloud playback through rodio, and the Kokoro licence reading for STORY-0272

- **Status:** accepted
- **Date:** 2026-12-03
- **Decided by:** owner (2026-12-03, answered in the session)
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0272, DEC-0014, DEC-0016, STORY-0269, ADR 0016
- **ADR:** ADR 0016

# DEC-0020: Read-aloud playback through rodio, and the Kokoro licence reading

## Context

STORY-0272 (read cards aloud in English) has two open choices the spike could not settle:

1. How the sherpa-onnx output is played. `sherpa-onnx-offline-tts` writes a WAV file, and STORY-0272 requires that no
   audio file is left in the vault, in git or in the output directory after a read.
2. Criterion 1 asks for the model repository's licence file. The `hexgrad/Kokoro-82M` repository has no LICENSE file;
   its `LICENSE` URL returns HTTP 404 (`docs/benchmarks/kokoro-en-spike-2026-12-02/results.md`, section 1).

## Decision

1. **Playback: the `rodio` crate.** The WAV is read into memory and the file is deleted before playback starts, so no
   audio file exists during or after a read. `rodio` plays the samples in process. The crate is a product dependency
   added with this story. P10 allows a crate for hard general problems, and audio output is one.
2. **Licence reading: accepted.** The model card field `license: apache-2.0` (model card at `hexgrad/Kokoro-82M`) and the
   upstream code LICENSE (`hexgrad/kokoro`, Apache License 2.0, SHA-256 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`)
   are the licence of record for the Kokoro-82M v1.0 files. The 404 is recorded in the results file, not hidden.
   STORY-0272 criterion 1 is met on this reading.

## Consequences

- The product gains the `rodio` dependency (and its audio backend, cpal and ALSA on Linux). The layering rule in
  `scripts/check-deps.sh` needs a new speech crate entry; `ui` and `app` depend on it.
- A missing LICENSE file upstream stays a fact to re-check. If the upstream repository adds one that differs from the
  model card field, this reading is revisited, not silently kept.
- The no-model state (criterion 6) and the no-network state (criterion 5) stay as STORY-0272 defines them. This decision
  does not change them.
