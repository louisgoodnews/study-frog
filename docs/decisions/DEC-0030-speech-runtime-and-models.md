# DEC-0030: Speech runtime and models

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** ADR 0016 (STORY-0271); the licence and size research of 2026-12-05 (see ATTRIBUTIONS.md)
- **Items affected:** STORY-0271, STORY-0270, STORY-0272, STORY-0262, EPIC-083
- **ADR:** ADR 0016 (accepted by this decision)

## Decision

1. **Speech-to-text and English read-aloud run on sherpa-onnx.** candle is not used for speech. candle stays in
   the product for the semantic answer comparison (`studyfrog-candle`).
2. **Both speech-to-text models ship:** NVIDIA Parakeet TDT v3 (int8) and OpenAI Whisper small. The first-release
   default between them is not set here.
3. **Push-to-talk latency estimates are accepted** as the basis for the budget: for a 10-second answer, about 1.0 to
   1.4 seconds with Parakeet and about 5.6 to 5.8 seconds with Whisper small (real-time factors, excluding model load).
   **No latency budget number is set.** The owner sets it in a later decision.
4. **German speech output keeps the Piper route** (STORY-0270, DEC-0015). It is gated on a licence check of
   `espeak-ng-data` before any German voice is shipped.
5. **Attribution is kept in ATTRIBUTIONS.md** for every shipped component, with its licence and any notice duty.

## Consequences

- Shipped model weights add roughly 1.4 GB to the installer (Parakeet int8 about 671 MB; Whisper small about 374 MB
  as int8 or 969 MB as fp32; Kokoro about 336 MB). The model-download wizard (EPIC-083 follow-up 7) is not built.
- The sherpa-onnx Windows binary size is unknown and must be recorded before packaging.
- Parakeet's CC-BY-4.0 requires attribution to NVIDIA in every shipped build.
- The eSpeak-ng data licence is unresolved. Kokoro and Piper both depend on it, so the English and German speech
  output paths are not cleared for shipping until it is.
