# Whisper small int8 vs fp32 on sherpa-onnx, one interleaved batch (STORY-0271)

Date: 2026-12-05. Machine: Windows 11 Pro, Intel Core Ultra 7 255U (12 cores, 14 logical CPUs), development machine,
not the owner's reference machine. Question: the int8 row for the speech-runtime ADR (`docs/adr/0016-speech-runtime.md`,
"Next measurement"). The same six FLEURS clips and the same WER scorer (`tools/speech-spike/wer.py`) as the earlier
spikes; 5 runs per language, median reported.

**Both precisions were run here, on this machine, in one interleaved batch.** The fp32 rows of the ADR were measured on
another machine (Linux, i5-10210U, 2026-12-03), so the ADR's fp32 RTF cannot be compared with these numbers directly.
The same-machine comparison is the int8 row against the fp32 row below.

## Results (5 runs per language, median; range in brackets)

| Model, precision (sherpa-onnx v2.0.3, 4 threads) | Language | RTF median [range] | Peak memory median (working set) | WER run 1 (errors of words) |
|---|---|---|---|---|
| Whisper small **int8** | de | **0.485** [0.435 to 0.540] | 959 MB | **5.1 %** (3 of 59) |
| Whisper small **fp32** (same machine) | de | 0.678 [0.640 to 0.709] | 1509 MB | 5.1 % (3 of 59) |
| Whisper small **int8** | en | **0.513** [0.480 to 0.573] | 1052 MB | **13.0 %** (9 of 69) |
| Whisper small **fp32** (same machine) | en | 0.734 [0.641 to 0.763] | 1604 MB | 13.0 % (9 of 69) |

ADR fp32 rows (2026-12-03 batch, other machine, for reference only): RTF 0.577 (de) and 0.561 (en); peak RSS 1.75 and 1.86 GB;
WER 5.1 % (3 of 59) and 13.0 % (9 of 69).

**Difference, int8 against fp32 on the same machine:**

- WER: **0 points in both languages.** The same error counts (3 of 59 German, 9 of 69 English). The German transcripts differ
  in one word group on `de_de_1586` ("dignat fingisch" for int8, "diddnert fingisch" for fp32, against "did not finish"), with
  the same three errors. English errors are identical (`javanese` heard as `japanese`, `archipelago` split, on `en_us_1620`).
- RTF: int8 takes **about 28 % (German) and 30 % (English) less processing time** than fp32 (0.485 against 0.678; 0.513 against 0.734).
  This is a ratio within one machine state; the absolute values are not comparable with the ADR's other-machine rows.
- Peak memory (working set): about **36 % lower** (959 against 1509 MB in German; 1052 against 1604 MB in English).
- Against the ADR's fp32 rows (other machine), the int8 RTF is 16 % lower (German) and 9 % lower (English), but this includes the
  machine difference and is not a like-for-like comparison.

**Real time.** int8 is still not real time here: RTF 0.49 to 0.51 means about 5 seconds of decoding for a 10-second answer, as the
ADR already says for fp32. Int8 narrows the gap but does not close it.

## Model files (`huggingface.co/csukuangfj/sherpa-onnx-whisper-small`, outside git)

| File | Bytes | SHA-256 |
|---|---|---|
| `small-encoder.int8.onnx` | 112,442,483 | `4cbe7b22fa9026b843b60a68640c747de05bafb1a11b57edc0e66c232d9f33a9` |
| `small-decoder.int8.onnx` | 262,226,114 | `acad50b5c782696e91b55914cc5ab4f756f1532f76e22aa6fc615f39fb69a8ee` |
| `small-tokens.txt` (shared) | 816,730 | `b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126` |
| `small-encoder.onnx` (fp32) | 409,528,992 | `119bd1e8ba0524baee1687f6b22bf0abd2fe539549cd000734edbca81c66751e` (as in the 12-03 spike) |
| `small-decoder.onnx` (fp32) | 559,127,829 | `a4165cca5c77e381938c0e111032a384901b1e434ae2ad948859035392d21d2c` (as in the 12-03 spike) |

The int8 files total 375 MB against 969 MB for the fp32 pair (about 39 %). The fp32 hashes match the spike's recorded values.

Runtime: `sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2` from the official release (the same version as the spike,
Windows x64 build). Binary `bin/sherpa-onnx-offline.exe`, onnxruntime DLLs in the same folder. Not committed.

## Clips and scoring

Same six FLEURS validation clips as STORY-0262 (German `de_de_1581`, `1586`, `1588`; English `en_us_1510`, `1548`, `1620`), extracted
from the Hub dataset at the recorded revision and checked against the recorded per-file SHA-256 values: all six match. Reference
words: 59 (German) and 69 (English), per `wer.py` strict normalisation. The audio is not in git.

## Method and deviations

- Settings as in the 12-01 spike: greedy search, `--whisper-language` forced, `--whisper-task=transcribe`, tail paddings at the
  default, **4 threads**. This machine has 12 cores; 4 threads is kept so the rows match the spike, not because it is the
  physical-core count here.
- Each run is a fresh process that decodes the language's three clips in one call. RTF = CLI `Elapsed seconds` / audio seconds
  (model load excluded), as in the spike.
- The spike's `sherpa_bench.py` is Linux-only (`os.getloadavg`, `os.wait4`), so a Windows port was used:
  `windows-driver/run-batch.ps1` (same arguments, same `clip=`/`run=` output, so `wer.py` reads it unchanged) and
  `windows-driver/summarise.py` (medians). Windows has no 1-minute load average, so the load column of the spike is replaced
  by a count of processes above 10 % CPU in a 2-second sample before each run (`busy` in the run files). The CPU percentage
  column in the run headers is 0 and should be ignored (the counter read failed).
- No quiet-machine gate was used (none exists in the Windows port). The 20 runs were interleaved (int8 and fp32 alternately
  for each run and language), so both precisions saw the same background conditions on average. Busy processes before each
  run: int8 German 1, 1, 2, 3, 3; English 1, 2, 1, 3, 1. fp32 German 1, 1, 2, 1, 1; English 1, 2, 0, 2, 3.
- Peak memory: the peak in `quiet/*/**-run*.txt` (`peak_rss_kib=0`) is **not valid**: the first batch read the peak after
  exit and got 0. The memory values in this table come from a second pass of 5 runs per cell (`windows-driver/memory-pass.ps1`,
  `quiet/memory-log.txt`), which polled the working set every 100 ms and read `PeakWorkingSet64` at exit; both readings agree.
  Working set on Windows is not the same quantity as the spike's `ru_maxrss` on Linux, so the memory figures are comparable
  within this table only.
- Run-to-run consistency: the transcripts of run 1 and run 5 are identical for int8 in both languages, so decoding is deterministic here.

## Caveats

- **Machine.** Not the owner's reference machine and not the spike's machine. Only the same-machine int8/fp32 comparison is
  meaningful; the ADR's fp32 rows are from another machine.
- **Clip set.** Three clips per language, 59 and 69 reference words. One word is 1.7 to 1.9 points. Equal WER on this set is
  evidence of no large accuracy loss, not of equal accuracy on other speech.
- **Machine state.** The machine was in normal use (other processes at 10 % or more, 0 to 3 at a time); no quiet gate.
- **Speed budget.** No budget is defined here; the ADR's push-to-talk question stays with the owner.

## Files

- `quiet/whisper-int8/`, `quiet/whisper-fp32/`: per-run output (`<lang>-run<i>.txt`, the `clip=` and `run=` lines).
- `quiet/memory-log.txt`: the peak-memory pass (working set, polled and at exit).
- `quiet/batch-log.txt`: console log of the batch (the first run's error line is the stderr wrapper, not a failure).
- `windows-driver/`: `run-batch.ps1` (RTF batch), `memory-pass.ps1` (peak memory), `summarise.py` (medians).
