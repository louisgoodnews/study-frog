# DEC-0101: The nine open voice questions of EPIC-083 are decided

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-231 (docs/research/voice-handling-decisions.md), at the owner's request that research agents decide. The coordinator records it.
- **Items affected:** EPIC-083, STORY-0322 to 0324, STORY-0270 (German voice)
- **ADR:** none.

## Decisions

1. **Reference machine:** the owner's local machine, per DEC-0096. The 2026-12-03 batch and ADR 0016 wording that says "not the owner's machine" is corrected by this decision.
2. **Latency budget:** no number yet. It is set by rule after a key-release-to-transcript measurement: 2 s if the default model's p90 is at or under 2 s, otherwise 6 s if Whisper meets it.
3. **Default speech-to-text model:** Parakeet, as recommended. It changes only after the larger accuracy set (confirms DEC-0035).
4. **German voice (Thorsten, Piper via sherpa-onnx):** measurement allowed now. Shipping waits for the voice file's own licence, or the owner's acceptance of the unknown-per-file reading.
5. **Read-aloud language:** English only, as DEC-0045.
6. **Always-listening:** no. Push-to-talk only, as DEC-0040.
7. **Consent:** a first-use notice, the opt-in rule for remote services, and no speaker identification or voiceprint. Design as if GDPR applies; the EDPB text was not read, so its paragraph numbers are unverified.
8. **Windows closed-answer and MSIX:** no spike. sherpa-onnx only.
9. **eSpeak-ng data licence:** treat as GPL-3.0-or-later for compliance. The accepted DEC-0127 (Apache reading, renumbered from DEC-0043) stays the owner's record. The duplicate DEC-0043 numbering is a separate fix, not done here.

## Consequences

- The EPIC-083 open questions are closed as decided here. The owner may amend any of them.
- The duplicate DEC-0043 renumbering is done: the 7 December record is DEC-0127 (2026-12-21). The DEC-0031 cross-reference is recorded in DEC-0031.
