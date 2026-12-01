# Speech spike: Whisper small on sherpa-onnx, CPU, against candle (STORY-0262 criterion 2, EPIC-083)

Date: 2026-12-01 (contended batch) and the quiet batch of the same day. Tool: `tools/speech-spike/sherpa_bench.py` (runs the sherpa-onnx CLI; reuses `bench.py` for the busy count
and `wer.py` for WER). The candle figures were re-measured in this session, on the same machine state, with `bench.py`.
Clips, reference texts and the WER normalisation are those of `docs/benchmarks/speech-spike-2026-11-30/results.md`.

**Quiet-machine batch (decisive, below).** The earlier batch (the first sections) ran at load 9 to 36 and is kept as a
contended record. The quiet batch ran interleaved, candle and sherpa-onnx alternately for each run, with the load checked
before every run: every run started at a 1-minute load of 1.70 to 1.99, and the gate waited 50 to 170 seconds in total per run.
The files are in `quiet/` (`candle-<lang>-run<i>.txt`, `sherpa-<lang>-run<i>.txt`, `log.txt` with the gaps).

## Quiet-machine batch (5 runs per language, interleaved, same clips)

| Runtime | Language | RTF median | RTF range | 1-min load at start of each run | Peak RSS |
|---|---|---|---|---|---|
| candle, Whisper small f32, default threads (4 logical CPUs) | de | **1.97** | 1.96 to 1.99 | 1.81 to 1.99 | 1.91 GB |
| candle, Whisper small f32, default threads (4 logical CPUs) | en | **2.02** | 1.96 to 2.10 | 1.70 to 1.97 | 1.91 GB |
| sherpa-onnx, Whisper small fp32, 4 threads | de | **0.97** | 0.93 to 1.05 | 1.79 to 1.99 | 1.75 to 1.77 GB |
| sherpa-onnx, Whisper small fp32, 4 threads | en | **0.96** | 0.90 to 1.03 | 1.73 to 1.95 | 1.82 to 1.86 GB |

WER, run 1 of the quiet batch (same normalisation): candle 1.7% (German, 1 error), 13.0% (English, 9 errors); sherpa-onnx
5.1% (German, 3 errors), 13.0% (English, 9 errors).

**Go or no-go on candle against sherpa-onnx: no-go for candle as the push-to-talk runtime.** On the same clips, under the same
quiet load, candle runs at about twice the processing time of sherpa-onnx (RTF about 2.0 against 0.96), and it has the higher
peak memory. The price of sherpa-onnx is a higher German WER on three clips (3 errors against 1, one clip). English WER is equal.
Neither runtime is well under real time for a 10-second answer: sherpa-onnx at RTF 0.96 needs about 10 seconds for a 10-second
answer, so the push-to-talk budget is not met by either; the model size or quantisation (int8 is not measured here) is the lever.
The ADR (EPIC-083 follow-up 4) can take sherpa-onnx as the runtime candidate, with the German WER as its open point.

## Machine state (`machine-before.txt`, `scripts/bench-machine.sh`, taken before the runs)
Intel Core i5-10210U @ 1.60 GHz, kernel 7.3.5-arch1-1. **Logical CPUs: 4 (SMT off)**, governor `performance`, turbo `disabled`.
Load 1-minute 14.6 and 11 busy processes at the start. The owner's settings were left as they were.

This differs from the 2026-11-30 candle runs (8 logical CPUs, SMT on, governor `powersave`, turbo `enabled`). The candle
runs below were repeated under the present settings, so candle and sherpa-onnx ran on the same state. The earlier 1.9 GB and
RTF 1.5 to 2.0 figures are not comparable with these.

## Model and runtime
- Runtime: sherpa-onnx **v2.0.3**, official release `sherpa-onnx-v2.0.3-linux-x64-shared.tar.bz2`
  (https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.3/sherpa-onnx-v2.0.3-linux-x64-shared.tar.bz2),
  archive SHA-256 `615b1bf0140bf09051c15fde6579e48543696352ebd477217d2e69b49d9aec13`. Binary: `bin/sherpa-onnx-offline`,
  onnxruntime bundled in the release. No build from source, no system package, no sudo.
- Model: **`sherpa-onnx-whisper-small`**, the sherpa-onnx export of `openai/whisper-small` (multilingual, the same size as the
  candle model). Fp32 encoder and decoder, so the precision matches candle's f32. int8 files are in the archive and were not
  measured.
  Source: https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-whisper-small.tar.bz2
  (archive SHA-256 `486a46afbb7ba798507190ffe02fea2dd726049af212e774537efac6afb210a6`, 639,387,718 bytes)
  - `small-encoder.onnx` SHA-256 `119bd1e8ba0524baee1687f6b22bf0abd2fe539549cd000734edbca81c66751e` (409,528,992 bytes)
  - `small-decoder.onnx` SHA-256 `a4165cca5c77e381938c0e111032a384901b1e434ae2ad948859035392d21d2c` (559,127,829 bytes)
  - `small-tokens.txt` SHA-256 `b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126`
  - Local copies (outside git): `/home/louisgoodnews/.cache/studyfrog-speech-spike/sherpa/`.
- Settings of the CLI: greedy search, `--whisper-language` forced (de or en), `--whisper-task=transcribe`,
  `--whisper-tail-paddings` left at its default (-1, which sherpa resolves to 1000 frames for multilingual models).
  Threads: 1 and 4 (the physical cores of this CPU). Both were run.
- Timing: the CLI's `Elapsed seconds` covers the decode loop of the three clips in one process (features, encoder,
  greedy decoding); the recognizer creation (`recognizer created in ... s`) is reported as load time and excluded, as in the
  candle tool. Per-clip timing is not reported by the CLI, so only the run total is recorded.
- Peak RSS: `ru_maxrss` of the child process, read with `wait4` (the kernel's high-water mark, KiB).
- Clips: the same six FLEURS clips (three German, three English), `~/.cache/studyfrog-speech-spike/clips/`, per-file hashes in
  `docs/benchmarks/speech-spike-2026-11-30/results.md`. The audio is not in git.

## Real-time factor and peak memory (5 runs per language, each run a fresh process; RTF = processing / audio, 3 clips)

| Runtime | Language | Threads | RTF median | RTF range | Load before run (1 min) | Busy >10% | Peak RSS |
|---|---|---|---|---|---|---|---|
| candle (re-run, same state) | de | 4 (all) | **7.92** | 2.97 to 13.39 | 23.9, 25.3, 24.7, 19.1, 11.2 | 8, 8, 12, 3, 4 | 1.82 GB |
| candle (re-run, same state) | en | 4 (all) | **3.00** | 2.79 to 3.68 | 11.7, 11.5, 9.3, 10.9, 9.5 | 4, 3, 4, 3, 2 | 1.82 GB |
| sherpa-onnx | de | 1 | **4.12** | 2.81 to 6.35 | 15.2 to 17.5 | 8 to 10 | 1.66 to 1.79 GB |
| sherpa-onnx | en | 1 | **5.57** | 4.50 to 6.43 | 20.0 to 25.8 | 11 to 15 | 1.72 to 1.83 GB |
| sherpa-onnx | de | 4 | **4.71** | 3.76 to 7.47 | 20.9 to 36.2 | 7 to 15 | 1.64 to 1.78 GB |
| sherpa-onnx | en | 4 | **6.51** | 4.44 to 6.69 | 24.2 to 29.8 | 11 to 18 | 1.73 to 1.85 GB |

Per-run values: `candle-same-state/`, `threads-1/`, `threads-4/` (header line of each run: load, busy count, quiet-gate
seconds for sherpa runs (1800, the full wait), thread count, exit code; the `run=` line has processing seconds, RTF, load
seconds and peak RSS). The candle re-run files have no `quiet_wait_s` field because they were written by `bench.py`, which has
no gate; the gate waited 30 minutes before the candle batch as well.

Reading: none of the rows was taken on an idle machine, and the load differed between the rows (candle English at load 9 to
12; every sherpa run at load 15 or more). The two runtimes were therefore not measured under the same conditions, and the
RTF ranking flips between languages. No row is below RTF 2.7, so neither runtime is faster than real time here under this load.

## Word error rate (strict, run 1 of each language, `wer.py`, same normalisation as before)

| Runtime | German (59 words) | English (69 words) |
|---|---|---|
| candle Whisper small (re-run; same transcripts as 2026-11-30) | 1 error, **1.7%** | 9 errors, **13.0%** |
| sherpa-onnx Whisper small, fp32 | 3 errors, **5.1%** | 9 errors, **13.0%** |

sherpa-onnx German errors: "did not finish" on clip `de_de_1586` heard as "Diddnert Fingisch" (3 errors, the one clip).
Both runtimes give the same English errors (`javanese` as `japanese` and "archipelago" split, in clip `en_us_1620`).

## Decision (contended batch, superseded)
The contended batch alone could not decide the runtime. The go or no-go is the quiet-batch verdict above.

## Not measured, and why
- Contended batch: the load did not fall below 2 in the first 30 minutes (other sessions' builds). The quiet batch (above) followed when the load dropped.
- int8 sherpa-onnx weights (`small-encoder.int8.onnx`, `small-decoder.int8.onnx`) and other sizes: not in scope of the same-model
  comparison. int8 is the likely production choice and should be a separate row once the machine is quiet.
- Parakeet TDT through sherpa-onnx (EPIC-083 follow-up 2) and Kokoro (follow-up 3): separate stories.
- Per-clip timing for sherpa-onnx, first-token latency and streaming: the CLI reports only the run total.
