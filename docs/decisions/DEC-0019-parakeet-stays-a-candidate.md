# DEC-0019: Parakeet TDT v3 stays a candidate for the speech runtime ADR

- **Status:** accepted
- **Date:** 2026-12-03
- **Decided by:** coordinator, under the owner's 2026-12-02 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0269, STORY-0271, DEC-0009, DEC-0018
- **ADR:** none

# DEC-0019: Parakeet TDT v3 stays a candidate for the speech runtime ADR

## Context

STORY-0269 (spike: Parakeet TDT v3 through sherpa-onnx) has to end in a written go or no-go: does Parakeet stay a candidate
for the speech runtime ADR (STORY-0271), with the German WER and RTF figures that decide it. Criterion 5 also needs the
Parakeet, sherpa-onnx Whisper small and candle Whisper small rows in one interleaved quiet batch. The 2026-12-02 batch
measured Parakeet and sherpa-onnx Whisper together, but the candle rows of STORY-0262 came from a different machine state.

The batch was run on 2026-12-03 (`docs/benchmarks/parakeet-spike-2026-12-03/results.md`): five runs per language,
three runtimes interleaved, every run at a 1-minute load of 1.74 to 2.00.

## Decision

**Go.** Parakeet TDT v3 int8 through sherpa-onnx stays a candidate for the speech runtime ADR (STORY-0271).

The decisive figures, German (median RTF, 5 runs; German WER on three clips, 59 words):

| Runtime | RTF | German WER |
|---|---|---|
| Parakeet TDT v3 int8, sherpa-onnx | 0.098 | 6.8 % |
| Whisper small fp32, sherpa-onnx | 0.577 | 5.1 % |
| Whisper small f32, candle | 1.052 | 1.7 % |

Parakeet is about 6 times faster than sherpa-onnx Whisper and about 11 times faster than candle on German, with the lowest
peak memory of the three. It is not the most accurate German model in this batch.

## Why go and not no-go

- Speed is the constraint that STORY-0262 measured. Neither Whisper runtime met the push-to-talk budget for a 10-second
  answer. Parakeet's 0.098 RTF (German) and 0.136 (English) are the only figures here that would fit a 10-second answer
  in under 1.4 seconds of decoding. Whether that is within budget is the owner's call.
- The German WER gap to Whisper on sherpa-onnx is one word out of 59, inside the noise of a set this small. The gap
  to candle is three words. Neither gap disqualifies Parakeet as a candidate; it is a reason for the ADR to test more clips.

## What this decision does not do

- It does not choose the runtime. STORY-0271 compares candle with sherpa-onnx and weighs the German WER against the speed.
- It does not set a budget. The push-to-talk and read-aloud budgets are the owner's (see STORY-0272).
- It does not accept the ADR. Acceptance is the owner's decision (STORY-0271 criterion 1).
- It does not change any shipped behaviour. The speech runtime is not wired into the product.

## Caveats carried into the ADR

- Parakeet is int8; the Whisper rows are fp32 (candle) or fp32 through sherpa-onnx. The speed and memory gap is not a
  like-for-like runtime comparison.
- The batch ran on the development machine, not the owner's reference machine. Numbers are comparable within the table only.
- Three clips per language. The ADR must not treat these WER figures as a measured accuracy for the owner's own speech.
