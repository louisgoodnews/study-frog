# DEC-0034: Whisper small ships as int8 in the first release

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the int8 measurement of 2026-12-05 (`docs/benchmarks/whisper-int8-spike-2026-12-05/results.md`)
- **Items affected:** TASK-0338, STORY-0271, STORY-0262, DEC-0030, EPIC-083
- **ADR:** none (ADR 0016 status is recorded separately, see Consequences)

## Question

DEC-0030 ships Whisper small but left open whether to ship the int8 or the fp32 weights.

## Evidence

Same machine, one interleaved batch, 5 runs per language, medians, six FLEURS clips (three per language):

| Precision | Language | Real-time factor | Peak working set | Word error rate |
|---|---|---|---|---|
| int8 | German | 0.485 | 959 MB | 5.1% (3 of 59 words) |
| fp32 | German | 0.678 | 1,509 MB | 5.1% (3 of 59 words) |
| int8 | English | 0.513 | 1,052 MB | 13.0% (9 of 69 words) |
| fp32 | English | 0.734 | 1,604 MB | 13.0% (9 of 69 words) |

Weights: int8 encoder 112 MB plus decoder 262 MB (about 375 MB); fp32 encoder 410 MB plus decoder 559 MB (about 969 MB).

## Decision

1. The first release ships Whisper small as **int8** weights (sherpa-onnx export).
2. fp32 is not shipped in the first release.
3. This decision does not set the default speech-to-text model. DEC-0030 leaves that open.

## Consequences

- The Whisper download is about 375 MB, not 969 MB. DEC-0030's installer total falls by about 600 MB.
- The evidence is weak on accuracy: three clips per language, and one word is about 1.8 points. Int8 matched fp32 on
  this sample, not on a large one. The measurement set of STORY-0203 is the test that would confirm it.
- The speed and memory gains were measured on Windows only. int8 still runs at about half real time on that machine.
- The fp32 rows in ADR 0016 come from another machine and are not comparable. ADR 0016's status update to accepted
  is recorded on its own branch, not by this decision.
