---
id: STORY-0271
type: story
title: "ADR: speech runtime, candle against sherpa-onnx"
status: backlog
epic: EPIC-083
parents: ['EPIC-083']
estimate: 2
labels: [m14, docs, slm]
acceptance_criteria:
  - "A new ADR in docs/adr/ (the next free number after 0015) follows the structure of ADR 0014 (status, date, context, decision, consequences) and has status Proposed until the owner accepts it"
  - "The ADR compares candle and sherpa-onnx for speech-to-text on real-time factor, peak memory, German and English WER, binary size and licence, and cites the results file for every figure"
  - "The ADR compares the speech-to-text runtime with the runtime of the German speech output spike (STORY-0270, Piper) and says whether one runtime serves both"
  - "The ADR settles the German WER point left open by STORY-0262 (sherpa-onnx 5.1% against candle 1.7%) with the figures of STORY-0269 and the reason for the choice"
  - "The ADR records the build-versus-buy (P10) position: which parts are built on the chosen runtime and which are not, with the reason"
  - "The ADR names the push-to-talk latency it does not meet, if any, and the model or quantisation step that would be the next measurement, as a follow-up story to be filed rather than a decision"
  - "Every figure in the ADR matches its results file (checked by a second reader, recorded in the story's review note)"
---

## Context
EPIC-083 follow-up 4. STORY-0262 found that candle is a no-go for push-to-talk latency (real-time factor about 2.0) and that sherpa-onnx ran at about 0.96 on the same clips and load, with a German WER of 5.1% against candle's 1.7%. The ADR records the runtime choice that the rest of the speech work builds on, so it is written only after the measurements of STORY-0269 (Parakeet) and the German speech output spike (STORY-0270, Piper) are in.

## Description
- Write the ADR that chooses the speech runtime for the first release (candle, sherpa-onnx, or both for different models), with the figures from STORY-0262, STORY-0269 and STORY-0270 and their results files.
- Settle the German WER point of STORY-0262 on the same clips.
- State the consequences: the dependency added to the product, the model files to be downloaded through the wizard rules (EPIC-083 follow-up 7), and the push-to-talk latency that remains unmet.
- Leave the status at Proposed. The owner accepts or rejects the ADR; the story does not decide the owner's open questions.

## Acceptance Criteria
- [ ] A new ADR in `docs/adr/` (the next free number after 0015) follows the structure of ADR 0014 (status, date, context, decision, consequences) and has status Proposed until the owner accepts it
- [ ] The ADR compares candle and sherpa-onnx for speech-to-text on real-time factor, peak memory, German and English WER, binary size and licence, and cites the results file for every figure
- [ ] The ADR compares the speech-to-text runtime with the runtime of the German speech output spike (STORY-0270, Piper) and says whether one runtime serves both
- [ ] The ADR settles the German WER point left open by STORY-0262 (sherpa-onnx 5.1% against candle 1.7%) with the figures of STORY-0269 and the reason for the choice
- [ ] The ADR records the build-versus-buy (P10) position: which parts are built on the chosen runtime and which are not, with the reason
- [ ] The ADR names the push-to-talk latency it does not meet, if any, and the model or quantisation step that would be the next measurement, as a follow-up story to be filed rather than a decision
- [ ] Every figure in the ADR matches its results file (checked by a second reader, recorded in the story's review note)

## Design Notes
- Benchmark plan (`docs/contributing/BENCHMARKING.md`): this story takes no new measurement. Its inputs are the quiet-batch rows of STORY-0262, STORY-0269 and STORY-0270, each produced under the batch rules of BENCHMARKING.md (machine identity, quiet gate, 5 runs, medians with ranges, peak RSS). If a figure the ADR needs is missing or was taken above the gate, the ADR states that it is missing; it does not fill the gap with a new run. A new run is a new story.
- Figures from contended batches (the 2026-11-30 candle runs and the contended 2026-12-01 batch) are cited only as records, never in the comparison table.
- The ADR does not set a speech budget. BENCHMARKING.md budgets belong to crates; the push-to-talk budget is set by its feature story.

## Dependencies
- Depends on STORY-0269 (Parakeet TDT v3 through sherpa-onnx) and the German speech output spike (STORY-0270, Piper): both must be `done` before this story starts.
- Depends on STORY-0262 (the speech-to-text runtime measurements and the go or no-go against candle). STORY-0262 is `done`.
- EPIC-083 (the research note and the privacy position the ADR must respect).

## Open Questions
- Acceptance of the ADR is the owner's decision. Until then the status stays Proposed and nothing depends on it as decided.
