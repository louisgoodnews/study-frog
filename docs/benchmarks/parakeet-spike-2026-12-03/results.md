# Parakeet TDT v3, Whisper small (sherpa-onnx) and Whisper small (candle), one interleaved quiet batch

Date: 2026-12-03 (batch 08:00 to 08:03 wall clock, started 07:38). STORY-0269 criteria 5 and 6 (EPIC-083).
Batch: 5 runs per language, the three runtimes interleaved for every run (Parakeet, sherpa-onnx Whisper, candle Whisper),
on the six FLEURS clips of STORY-0262 (three German, three English). Every run started at a 1-minute load of
1.74 to 2.00 (gate `<= 2.0`, `tools/speech-spike/quiet_batch3.py`). No run was skipped or timed out (`quiet/log.txt`).
Raw output: `quiet/parakeet/`, `quiet/whisper-small/`, `quiet/candle/` (`<lang>-run<i>.txt`), machine identity:
`quiet/machine-before.txt`.

## Model files and checks

- Parakeet TDT v3 int8, sherpa-onnx: as recorded in `docs/benchmarks/parakeet-spike-2026-12-02/results.md` (same files).
- Whisper small fp32, sherpa-onnx: as in `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`.
- Whisper small f32, candle: `openai/whisper-small` at Hub revision `973afd24965f72e36ca33b3055d56a652f456b4d`. The
  weights were fetched again for this batch (the cached copy was gone) and match the SHA-256 values in
  `docs/benchmarks/speech-spike-2026-11-30/results.md`: `model.safetensors` `1d7734884874f1a1513ed9aa760a4f8e97aaa02fd6d93a3a85d27b2ae9ca596b`,
  `config.json` `e6a2b489da1b5aed65a8eb8d1e7466fa867ad5643a8bc138ba708bd56b2875c4`,
  `tokenizer.json` `27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566`.
- candle binary: the spike crate in `tools/speech-spike/` (candle 0.11, release build, default threads). sherpa-onnx
  runs use 4 threads, as in the 2026-12-02 batch.

## Results (median of 5 runs; range in brackets)

| Runtime | Language | RTF median [range] | Peak RSS, median (MB) | WER, run 1 (errors of words) |
|---|---|---|---|---|
| Parakeet TDT v3 int8, sherpa-onnx | de | **0.098** [0.097 to 0.099] | 1.43 | **6.8 %** (4 of 59) |
| Whisper small fp32, sherpa-onnx | de | 0.577 [0.572 to 0.587] | 1.75 | 5.1 % (3 of 59) |
| Whisper small f32, candle | de | 1.052 [1.040 to 1.071] | 1.91 | **1.7 %** (1 of 59) |
| Parakeet TDT v3 int8, sherpa-onnx | en | **0.136** [0.134 to 0.169] | 1.64 | **11.6 %** (8 of 69) |
| Whisper small fp32, sherpa-onnx | en | 0.561 [0.553 to 0.572] | 1.86 | 13.0 % (9 of 69) |
| Whisper small f32, candle | en | 1.083 [1.063 to 1.097] | 1.91 | 13.0 % (9 of 69) |

WER uses the normalisation of `tools/speech-spike/wer.py`, as in STORY-0262. Peak RSS is `ru_maxrss` of each child
process. The WER figures are from run 1; runs 1 and 5 transcripts are identical for each runtime in this batch
(decoding is deterministic here).

Per clip, run 1 (errors): Parakeet de 1586 1, 1588 0, 1581 3; en 1548 1, 1620 5, 1510 2.
Whisper small (sherpa) de 1586 3, 1588 0, 1581 0; en 1548 0, 1620 7, 1510 2.
candle de 1586 0, 1588 0, 1581 1; en 1548 0, 1620 7, 1510 2.

## Go or no-go: Parakeet TDT v3 stays a candidate for the speech runtime ADR (STORY-0271)

**Go.** Parakeet TDT v3 int8 through sherpa-onnx stays a candidate for STORY-0271. Recorded as `DEC-0019`.

The figures that decide it, German:

- RTF 0.098 against 0.577 for Whisper small on sherpa-onnx (about 5.9 times faster) and 1.052 for Whisper small on candle
  (about 10.7 times faster).
- German WER 6.8 % (4 errors of 59 words) against 5.1 % for sherpa-onnx Whisper (3 errors) and 1.7 % for candle (1 error).
  Parakeet is not the most accurate German model in this batch. The gap to Whisper on sherpa-onnx is one word out of 59,
  inside the clip-level noise of a set this small; the gap to candle is three words.
- Peak memory is the lowest of the three (1.43 GB against 1.75 and 1.91 GB).

English is a near tie in accuracy (Parakeet 11.6 % against 13.0 % for both Whisper rows) and Parakeet is again the
fastest (0.136 against 0.561 and 1.083).

What this does not show, so the ADR should not read it as more than it is:

- **German accuracy is the weak point.** candle has the best German WER in this batch (1.7 %), and Parakeet has the
  highest German WER of the three (6.8 %). Parakeet's advantage is speed and memory. The ADR has to weigh the German
  WER gap against the speed gap; this spike does not weigh them.
- **Different precisions.** Parakeet and sherpa-onnx Whisper are int8 and fp32 models; candle is fp32. The speed and
  memory gap is therefore not a like-for-like runtime comparison, as in `docs/benchmarks/parakeet-spike-2026-12-02/results.md`.
- **Small reference sets.** Three clips per language, 59 and 69 reference words. One word is a 1.7 to 1.9 percentage-point change.
- **This machine, not the owner's.** The batch ran on the development machine (8 logical CPUs, SMT on, governor
  `powersave`, 2 to 9 busy processes over 10 % before each run). Numbers are comparable within this table, not against
  the 2026-12-01 candle rows (4 CPUs, governor `performance`, turbo disabled, see
  `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`).
- **No budget.** Neither runtime's speed was measured against a read-aloud or push-to-talk budget here. STORY-0262
  recorded that neither Whisper runtime meets the push-to-talk budget for a 10-second answer. Parakeet's RTF of 0.098 to
  0.136 is the only one of the three measured here that would fit a 10-second answer at under 1.4 s of decoding. Whether
  that fits the budget is the owner's decision, not this spike's.
- **ADR not decided.** Acceptance of the ADR is the owner's (STORY-0271 criterion 1). This go only keeps Parakeet in the
  choice.

## Not measured

- The owner's reference machine (the owner's machine is the only place baselines count, `docs/contributing/BENCHMARKING.md`).
- Parakeet in fp32 (none is published for v3) and Whisper small in int8 (no int8 candle build exists).
- Clip sets beyond the six FLEURS clips.

## Files

- `quiet/parakeet/`, `quiet/whisper-small/`, `quiet/candle/`: per-run output (clip= and run= lines).
- `quiet/log.txt`: the waits and per-run loads and busy counts.
- `quiet/machine-before.txt`: CPU and governor at the start of the batch.
- `tools/speech-spike/quiet_batch3.py`: the batch driver.
