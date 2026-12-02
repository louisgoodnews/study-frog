# Speech spike: Parakeet TDT v3 through sherpa-onnx (STORY-0269, EPIC-083)

Date: 2026-12-02. Status: **the model is identified and recorded; the measurement is not done.** The spike's inputs
(model, runtime, Whisper model and clips under `~/.cache/studyfrog-speech-spike/`) were no longer on disk when the batch
was about to run (see "Blocker"). No RTF, peak RSS or WER for Parakeet exists yet, so no go or no-go is written.

## Model (criterion 1)
- Name: NVIDIA `parakeet-tdt-0.6b-v3`, sherpa-onnx int8 export `sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8`
  (25 European languages, German and English among them).
- Source: https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2
  (official sherpa-onnx `asr-models` release). Upstream weights: https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3
- Archive: 487,211,443 bytes, SHA-256 `1495e91b59d7fc53ddca91f3431758ec99f8fa253fdb0e1e851be0f72b14b0f9`.
- Files used (SHA-256, bytes):
  - `encoder.int8.onnx` `1afbe69c1ffdabee94755f42e4daf1d93549131a3da11356bda84fcef0f2c479` (652,282,294)
  - `decoder.int8.onnx` `0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5` (11,845,274)
  - `joiner.int8.onnx` `cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98` (6,355,277)
  - `tokens.txt` `d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d` (93,939)
  - `README.md` (bundled with the package) `701a3375e3fe77308d280c673d34146162d2f1602b44f97d99086e3f537a1119` (4,905)
- Precision: int8 only. The asr-models release lists no fp32 package for v3 (only `-v3-int8`), so this row cannot share
  a median with the fp32 Whisper small rows. The Whisper rows of this spike are fp32, as in STORY-0262.
- Licence: CC BY 4.0. The model card (`license: cc-by-4.0`, "GOVERNING TERMS ... CC-BY-4.0", read 2026-12-02) and the
  bundled README agree; the sherpa-onnx export code is Apache-2.0. Licence text: https://creativecommons.org/licenses/by/4.0/legalcode.txt,
  SHA-256 `9ba9550ad48438d0836ddab3da480b3b69ffa0aac7b7878b5a0039e7ab429411` (fetched 2026-12-02).
- The bundled README quotes the model's own FLEURS WER (German 6.84%, English 11.16%, 300 clips per language, the
  project's own harness). These are not our figures and are not comparable with `wer.py` on our six clips.

## Runtime (criterion 7)
- The same official sherpa-onnx v2.0.3 linux-x64 shared release binary (`sherpa-onnx-offline`) as STORY-0262, archive
  SHA-256 `615b1bf0140bf09051c15fde6579e48543696352ebd477217d2e69b49d9aec13`. No build from source, no system package, no
  sudo, no crate, no change to `Cargo.toml`. Parakeet runs with `--model-type=nemo_transducer`, greedy search, 4 threads,
  no forced language (the model does not take one).
- A one-clip-set smoke test (three German clips, not a timed run, at a 1-minute load of about 16) produced valid
  transcripts and the CLI's `Elapsed seconds` / `Real time factor` lines, so the output format is the one the WER and
  RTF tools read. Its RTF of 0.37 is not a result: it is outside the quiet gate and is not in any table.

## Machine state (`quiet/machine-before.txt`)
Intel Core i5-10210U, **8 logical CPUs (SMT on), governor `powersave`, turbo `enabled`**, kernel 7.3.5-arch1-1. This differs
from the 2026-12-01 quiet batch (4 logical CPUs, SMT off, governor `performance`, turbo disabled). The owner's settings
were left as they are, as instructed, so any batch on this state is not directly comparable with the candle and
sherpa-onnx Whisper rows of STORY-0262.

## Load
The 1-minute load was 16 to 28 between 06:40 and 07:00. The quiet gate of `tools/speech-spike/quiet_batch.py` (start a run
only at a load of 2.0 or less, wait up to 30 minutes, skip and log a run that does not get quiet) was waiting for the
first Parakeet run from 06:46. The load was 1.9 at 07:07, by which time the batch process had ended and the cache
directory was gone (below).

## Blocker
At about 07:05 the directory `~/.cache/studyfrog-speech-spike/` was gone. It held the Parakeet model, the sherpa-onnx
runtime, the Whisper small model, the six clips and the manifest copy used by the tools, and the other
`~/.cache/studyfrog-*` build directories were gone as well. This session ran no delete command outside its worktree.
The batch process ended before its first timed run (its `log.txt` is empty and its stdout file went with the cache).
Nothing was timed, so the table in the criteria cannot be filled.

To finish the spike, the inputs must be restored from the same official sources (the model archive and the sherpa-onnx
runtime and Whisper archives in their recorded SHA-256s; the six FLEURS clips, whose per-file hashes are in
`docs/benchmarks/speech-spike-2026-11-30/results.md`). Then `quiet_batch.py` (`<parakeet-model-dir> <whisper-model-dir>
<clips-dir> <manifest> <out-dir> 5`) runs 5 interleaved Parakeet and Whisper small runs per language under the gate.

## Criteria (STORY-0269)
1. Model, source, archive and file SHA-256s, licence checked against the model card: **met** (above).
2. RTF median over 5 runs per language with range and pre-run load: **not met** (no timed runs).
3. Peak RSS per run from the child process: **not met** (no timed runs).
4. German and English WER as error counts and percent: **not met** (no transcripts from the batch).
5. Parakeet in the same quiet batch as Whisper small (and candle) rows: **not met** (batch did not run; the candle rows of
   12-01 were measured under a different machine state anyway).
6. Written go or no-go for the ADR candidate list: **not met** (no figures). No Parakeet comparison paragraph is written
   until figures exist; the runtime choice stays with DEC-0009 and STORY-0271.
7. Official sherpa-onnx release binary, no build, no crate: **met** (above).
8. No audio and no model in git: **met** (`git status` shows no audio or model file; the cache is outside the repository).

## Files
- `quiet/machine-before.txt`: machine identity before the batch (`scripts/bench-machine.sh`).
- `quiet/log.txt`: the batch log (empty: the batch stopped before its first run).
- `tools/speech-spike/quiet_batch.py`: the interleaved batch driver with the 2.0 load gate.
