# DEC-0046: A GPL phonemiser may be used for the STORY-0270 spike, for measurement only

- **Status:** accepted
- **Date:** 2026-12-07
- **Decided by:** the owner, recorded by the coordinator
- **Research:** DEC-0014 (Piper engine is GPL-3.0), DEC-0043 (eSpeak-ng data accepted as Apache-2.0)
- **Items affected:** STORY-0270
- **ADR:** none

## Question

The sherpa-onnx 2.0.3 Windows wheel cannot phonemise German for a Piper voice (no frontend is selected), so the spike cannot
synthesise. Phonemes can be supplied from outside. The usual phonemiser for Piper is GPL-3.0. May the spike use it?

## Decision

1. The spike may use a GPL-3.0 phonemiser (the Piper engine, `piper-tts`, or `piper-phonemize`) to produce phoneme codepoints
   for measurement.
2. This applies to measurement only. Nothing GPL is linked into, bundled with, or shipped by StudyFrog.
3. The GPL tools stay in the spike's scratch environment, outside the repository.

## Consequences

- The spike's timings and listening samples are measured with externally phonemised input, so they describe the voice, not the
  product's phonemiser path. The spike must say so.
- A product path that needs a GPL phonemiser remains a separate decision.
