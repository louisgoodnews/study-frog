# DEC-0118: Retry failed runtime and model downloads: five tries, pauses up to 60 seconds

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** STORY-0325, DEC-0030, DEC-0037
- **ADR:** none.

## Decision

1. Every `fetch_confirmed` plan (sherpa-onnx runtime, Kokoro, Parakeet, Whisper) gets the same retry policy.
2. Five attempts. The pause before attempt n is 5 seconds, doubling, capped at 60 seconds: 5, 10, 20, 40 seconds, about 75 seconds of pauses in total.
3. Retry only on network errors, HTTP 408, 429 and 5xx, and a digest mismatch. Never retry 404 or other 4xx.
4. For a digest mismatch on a large file, retry once only, because each retry re-downloads the whole file.
5. The retry counts stalls too: connect, response and read timeouts (30, 60 and 120 seconds) are separate from the pauses.

## Consequences

The current branch (`8683838e`) retries three times with 2 and 4 second pauses, and retries 404s. It must change to this policy before it merges. The numbers are judgement, not measurement.
