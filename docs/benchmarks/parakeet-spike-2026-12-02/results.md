# Speech spike: Parakeet TDT v3 through sherpa-onnx (STORY-0269, EPIC-083)

Date: 2026-12-02. Batch: one quiet batch, 5 runs per language, Parakeet and Whisper small interleaved, on the six
FLEURS clips of STORY-0262 (three German, three English). Driver: `tools/speech-spike/quiet_batch.py`. Per-run output:
`quiet/parakeet/` and `quiet/whisper-small/` (`<lang>-run<i>.txt`), gate and waits: `quiet/log.txt`, machine identity:
`quiet/machine-before.txt`. Clips and reference texts: `docs/benchmarks/speech-spike-2026-11-30/` (clip SHA-256 values
checked on 2026-12-02, see the restore note there). Audio and model files are outside git
(`~/.cache/studyfrog-speech-spike/`).

## Results (criteria 2 to 4)

RTF = the CLI's `Elapsed seconds` (decode loop of the language's three clips in one process) / audio seconds. Model
load is excluded. Peak RSS is `ru_maxrss` of the child process (wait4), in KiB. WER uses run 1 of each language, the
normalisation of `tools/speech-spike/wer.py` (lower case, punctuation removed, no number conversion), as in STORY-0262.

| Runtime | Language | Runs | RTF median | RTF range | 1-min load before each run (runs 1 to 5) | Peak RSS KiB, median (range) | WER, run 1 |
|---|---|---|---|---|---|---|---|
| Parakeet TDT v3 int8, sherpa-onnx | de | 5 | **0.140** | 0.128 to 0.150 | 2.00, 1.98, 1.87, 1.89, 1.92 | 1,412,336 (1,404,108 to 1,426,708) | **4 errors of 59 words, 6.8%** |
| Parakeet TDT v3 int8, sherpa-onnx | en | 5 | **0.201** | 0.191 to 0.205 | 1.98, 1.88, 1.87, 1.86, 1.93 | 1,639,336 (1,616,248 to 1,657,372) | **8 errors of 69 words, 11.6%** |
| Whisper small fp32, sherpa-onnx, 4 threads | de | 5 | **0.656** | 0.645 to 0.683 | 1.97, 1.87, 1.93, 1.89, 1.99 | 1,752,712 (1,748,728 to 1,774,824) | **3 errors of 59 words, 5.1%** |
| Whisper small fp32, sherpa-onnx, 4 threads | en | 5 | **0.638** | 0.634 to 0.641 | 1.99, 1.95, 1.95, 1.91, 1.91 | 1,843,388 (1,835,424 to 1,872,320) | **9 errors of 69 words, 13.0%** |

Per clip, run 1 (errors): Parakeet de_de_1586 1, de_de_1588 0, de_de_1581 3; en_us_1548 1, en_us_1620 5, en_us_1510 2.
Whisper small de_de_1586 3, de_de_1588 0, de_de_1581 0; en_us_1548 0, en_us_1620 7, en_us_1510 2.
The transcripts of run 1 and run 5 are identical for both models and both languages (decoding is deterministic here).

Every run started at a 1-minute load of 1.86 to 2.00 (gate `<= 2.0`, `quiet_batch.py`), with 3 busy processes over 10 %
before each run. The gate waited 10 to 90 s per run. The batch ran from 15:16 to 15:36 (wall clock, 2026-12-02).

Whisper small run 1 reproduces the 2026-12-01 quiet batch WER exactly (German 3 errors, 5.1 %; English 9 errors,
13.0 %), which checks the transcript path. Its RTF is not comparable with the 2026-12-01 rows (see Machine state).

## Settings

- Parakeet: `--model-type=nemo_transducer`, greedy search (the CLI default), 4 threads, no language flag (the model takes none).
- Whisper small: as the STORY-0262 sherpa-onnx rows: `--whisper-task=transcribe`, `--whisper-language` forced to de or en,
  greedy search, 4 threads, `--whisper-tail-paddings` at its default.
- Precision: Parakeet is int8 only (the v3 release has no fp32 package); Whisper small is fp32. The two rows are separate and
  are not mixed in a median.

## Model (criterion 1)

- Name: NVIDIA `parakeet-tdt-0.6b-v3`, sherpa-onnx int8 export `sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` (25 European
  languages, German and English among them).
- Source: https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2
  (official sherpa-onnx `asr-models` release). Upstream weights: https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3.
- Archive: 487,211,443 bytes, SHA-256 `1495e91b59d7fc53ddca91f3431758ec99f8fa253fdb0e1e851be0f72b14b0f9`
  (re-downloaded and verified on 2026-12-02).
- Files used (SHA-256, bytes; verified on the extracted copies):
  - `encoder.int8.onnx` `1afbe69c1ffdabee94755f42e4daf1d93549131a3da11356bda84fcef0f2c479` (652,282,294)
  - `decoder.int8.onnx` `0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5` (11,845,274)
  - `joiner.int8.onnx` `cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98` (6,355,277)
  - `tokens.txt` `d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d` (93,939)
  - `README.md` (bundled) `701a3375e3fe77308d280c673d34146162d2f1602b44f97d99086e3f537a1119` (4,905)
- Licence: CC BY 4.0. Checked against the model card (https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/raw/main/README.md,
  SHA-256 `7a4306a43f395e3a716e77f1d81c03db18a0a355d7b566bb1d6307213ba0302b`, fetched 2026-12-02: `license: cc-by-4.0`,
  "GOVERNING TERMS ... CC-BY-4.0"). The bundled README agrees. The sherpa-onnx export code is Apache-2.0.
  Licence text: https://creativecommons.org/licenses/by/4.0/legalcode.txt, SHA-256
  `9ba9550ad48438d0836ddab3da480b3b69ffa0aac7b7878b5a0039e7ab429411` (fetched 2026-12-02).
- The bundled README quotes the model's own FLEURS WER (German 6.84 %, English 11.16 %, 300 clips per language, the project's
  harness). These are not our figures and are not comparable with `wer.py` on our six clips.

## Runtime (criterion 7, P10)

- The official sherpa-onnx v2.0.3 linux-x64 shared release (`sherpa-onnx-offline`), the same binary as STORY-0262. Archive
  `sherpa-onnx-v2.0.3-linux-x64-shared.tar.bz2`, SHA-256 `615b1bf0140bf09051c15fde6579e48543696352ebd477217d2e69b49d9aec13`
  (re-downloaded and verified on 2026-12-02). No build from source, no system package, no crate, no change to `Cargo.toml`.
- Whisper small archive `sherpa-onnx-whisper-small.tar.bz2`, SHA-256 `486a46afbb7ba798507190ffe02fea2dd726049af212e774537efac6afb210a6`
  (re-downloaded and verified). The extracted files match the STORY-0262 values (checked 2026-12-02):
  `small-encoder.onnx` `119bd1e8ba0524baee1687f6b22bf0abd2fe539549cd000734edbca81c66751e`,
  `small-decoder.onnx` `a4165cca5c77e381938c0e111032a384901b1e434ae2ad948859035392d21d2c`,
  `small-tokens.txt` `b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126`.

## Machine state (`quiet/machine-before.txt`)

Intel Core i5-10210U, 8 logical CPUs (SMT on), governor `powersave`, turbo `enabled`, kernel 7.3.5-arch1-1. The script
warned about these settings and about 3 busy processes; the owner's settings were not changed (changing them needs root and
was out of scope). The 2026-12-01 quiet batch ran with 4 logical CPUs, SMT off, governor `performance` and turbo disabled.
So the RTF figures here are not comparable with the 2026-12-01 candle and sherpa-onnx rows; only the Parakeet and Whisper small
rows of this batch are comparable with each other.

## Comparison with Whisper small (no go or no-go here)

In this batch Parakeet TDT v3 int8 through the same runtime ran at RTF 0.140 (German) and 0.201 (English), against 0.656 and
0.638 for Whisper small fp32, which is about 4.7 times faster on German and 3.2 times faster on English. Its peak resident
memory was about 340,000 KiB lower on German (1.41 against 1.75 million KiB) and about 204,000 KiB lower on English. On WER,
German was 4 errors (6.8 %) against Whisper small's 3 (5.1 %) on the same three clips, a difference of one word out of 59;
English was 8 errors (11.6 %) against 9 (13.0 %), a difference of one word out of 69. The reference sets are small, so one
word is inside the run-to-run noise of a clip. The precisions differ (int8 against fp32), so the speed and memory gap is not
a like-for-like runtime comparison. Whether Parakeet TDT v3 stays a candidate is decided by DEC-0009 and the speech runtime
ADR (STORY-0271), not here.

## Not measured

- The candle rows of STORY-0262 were not part of this batch (the batch was specified for Whisper small only), so the
  "same table as candle" part of criterion 5 is open.
- No int8 Whisper small row and no fp32 Parakeet (none is published for v3).

## Files

- `quiet/log.txt`, `quiet/machine-before.txt`, `quiet/parakeet/*.txt`, `quiet/whisper-small/*.txt`.
- `tools/speech-spike/quiet_batch.py` (the batch driver, stdlib only).
- Parser note: the first start of the batch (15:14) stopped after its first Parakeet run, because a long Parakeet JSON line
  was cut by a stderr separator in the shared pipe and `json.loads` failed. That run was not written and is in no table.
  The driver now reads only the `text` field of each `{"lang"` line (checked on the captured output of the failed run);
  the timing and the gate are unchanged. The complete batch above was run after that fix.
