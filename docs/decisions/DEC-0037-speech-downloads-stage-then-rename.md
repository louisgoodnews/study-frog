# DEC-0037: Speech model files are written as `.part` and renamed only after the SHA-256 check

- **Status:** accepted
- **Date:** 2026-12-06
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the implementation of STORY-0321 (`crates/studyfrog-net/src/model_fetch.rs`, `tests/speech_fetch.rs`)
- **Items affected:** STORY-0321, TASK-0298, DEC-0030
- **ADR:** none

## Decision

Each speech model file is first written under its own name with a `.part` suffix. It is renamed to the final name only
after its SHA-256 matches the plan. A file that fails the check is deleted, and the wizard offers "Try again". No code
reads a `.part` file as a model.

## Consequences

- A dropped or interrupted download never leaves a file at a model path that looks complete.
- A failed check costs a re-download, not a hunt for a corrupt file.
- The same rule applies to every speech model (Parakeet, Whisper small, Kokoro), as DEC-0030 requires checksums.
