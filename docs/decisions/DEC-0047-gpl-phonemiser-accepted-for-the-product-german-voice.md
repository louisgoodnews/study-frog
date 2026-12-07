# DEC-0047: The GPL phonemiser is accepted for the product German voice path

- **Status:** accepted
- **Date:** 2026-12-07
- **Decided by:** the owner, recorded by the coordinator
- **Research:** DEC-0014 (Piper engine is GPL-3.0), DEC-0043 (eSpeak-ng data accepted as Apache-2.0), DEC-0046 (GPL phonemiser for measurement only)
- **Items affected:** STORY-0270, STORY-0271 (ADR on German speech), the German speech path
- **ADR:** none

## Question

DEC-0046 allowed a GPL-3.0 phonemiser (piper-tts) for the STORY-0270 measurements only. The sherpa-onnx release CLI accepts no
phoneme input, so the product path needs either an API integration with a phonemiser, or a phonemiser that ships. May the
product German voice path use a GPL-3.0 phonemiser?

## Decision

The owner accepts a GPL-3.0 phonemiser (the piper-tts phonemiser) as a dependency of the product German voice path.

## Consequences

- Shipping it means the GPL-3.0 obligations apply to the distributed build that includes it: source for the phonemiser, the
  licence text, and notices. Those steps are required before a release that includes the path. They are not yet written
  down; they belong to the release work.
- The product still needs a sherpa integration that passes phoneme codepoints (the release CLI cannot). That is a separate
  build item.
- The known limitation stands: the Piper symbol `aɪ` is split into two codepoints (STORY-0270).
- Speed on this Windows machine is RTF 0.105 (STORY-0270). The reference machine has not been measured.
