# Speech spike: Whisper small on candle, CPU (STORY-0262, EPIC-083)

Date: 2026-11-30. Tool: `tools/speech-spike/` (standalone, not a workspace member). Runner: `bench.py`; WER: `wer.py`.

## Machine (`machine.txt`, `scripts/bench-machine.sh`)
Intel Core i5-10210U @ 1.60 GHz (ADR 0014 reference machine), 8 logical CPUs, kernel 7.3.5-arch1-1, rustc 1.99.1,
commit 88832219 plus 3 uncommitted files (the spike's own files). **Hygiene not met**: governor `powersave`, turbo `enabled`,
SMT on, and the machine was shared with other sessions' builds during the runs (1-minute load 6 to 36, 3 to 17 processes
above 10% CPU). Each run records its own load and busy count in its header, so the contended runs can be told apart.
Figures below are therefore upper bounds for an idle, owner-tuned machine.

## Runtime and model
- Runtime: candle-core, candle-nn, candle-transformers 0.11.1 (`candle_transformers::models::whisper`), tokenizers 0.22.2,
  hound 3.5.1. CPU device, f32, greedy decoding without timestamps, one 30-second window per clip. Language forced by flag.
- Model: `openai/whisper-small` (multilingual, 244 M parameters, MIT), Hub revision `973afd24965f72e36ca33b3055d56a652f456b4d`.
  Source: https://huggingface.co/openai/whisper-small
  - `model.safetensors` 966,995,080 bytes, SHA-256 `1d7734884874f1a1513ed9aa760a4f8e97aaa02fd6d93a3a85d27b2ae9ca596b`
  - `config.json` SHA-256 `e6a2b489da1b5aed65a8eb8d1e7466fa867ad5643a8bc138ba708bd56b2875c4`
  - `tokenizer.json` SHA-256 `27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566`
- The weights are read into memory (no mmap, so the tool has no `unsafe`), which is why the peak is about twice the file size.

## Clips and references
- Source: FLEURS validation split, `google/fleurs` (Hub dataset revision `70bb2e84b976b7e960aa89f1c648e09c59f894dd`, CC-BY-4.0),
  16 kHz mono WAV, with the dataset's reference transcription. Manifest with IDs, durations and references:
  `clips-manifest.json` (its SHA-256 `2cc80009acc384b5bedf97b9b4ee701113eb523cf542121306d07f161b9d8d09`).
- German: `de_de_1581`, `de_de_1586`, `de_de_1588` (33.30 s in total).
- English: `en_us_1510`, `en_us_1548`, `en_us_1620` (30.84 s in total).
- The audio is not in the repository (CC-BY-4.0 clips kept out of git). Local copy: `/home/louisgoodnews/.cache/studyfrog-speech-spike/clips/`.
  Per-file SHA-256 (WAV files as downloaded from the dataset's audio URLs):
  - `de_de_1581.wav` `0da25646c505454f762cf556d15a8396ca5f0f380568f51ef36783cdacc5cd72`
  - `de_de_1586.wav` `1942763aa0b6903ba0305fe95d665497efdd75aacbb605f79d6484ac6470b33d`
  - `de_de_1588.wav` `530b2731ea11b737116853d9c2a2fc4d081c8d618dcef195c608e068c41997d3`
  - `en_us_1510.wav` `e5664ae10a6273fbe0009068e512f4c416cccbeff19d3d2d11e5fb8d72d03fb7`
  - `en_us_1548.wav` `048169439c0328b758349af74aeb54a82a7a476e309709eb791dced06db25d48`
  - `en_us_1620.wav` `5fefdcd12d4c136762cc7841b084126fc60c6d6410f983cc9f82b6cfc45737a2`

## Real-time factor and peak memory (5 runs per language, each run a fresh process)
RTF = processing time (mel, encoder, greedy decoding; model load excluded) / audio duration, summed over the 3 clips.
Peak RSS = `VmHWM` read by the process at exit.

| Language | Run | Load (1 min, before run) | Busy processes >10% | Processing s | RTF | Load s (excluded) | Peak RSS |
|---|---|---|---|---|---|---|---|
| de | 1 | 23.4 | 16 | 321.9 | 9.67 | 14.2 | 1.91 GB |
| de | 2 | 36.2 | 17 | 260.1 | 7.81 | 15.8 | 1.91 GB |
| de | 3 | 29.5 | 6 | 62.8 | 1.89 | 7.1 | 1.91 GB |
| de | 4 | 17.3 | 6 | 65.8 | 1.98 | 1.3 | 1.91 GB |
| de | 5 | 12.3 | 6 | 62.5 | 1.88 | 4.9 | 1.91 GB |
| en | 1 | 10.2 | 6 | 54.4 | 1.77 | 2.3 | 1.91 GB |
| en | 2 | 7.6 | 4 | 47.9 | 1.55 | 2.4 | 1.91 GB |
| en | 3 | 7.4 | 4 | 54.5 | 1.77 | 1.3 | 1.91 GB |
| en | 4 | 8.9 | 4 | 39.9 | 1.29 | 1.1 | 1.91 GB |
| en | 5 | 6.7 | 3 | 38.8 | 1.26 | 1.6 | 1.91 GB |

- German, 5 runs: median RTF **1.98**, range 1.88 to 9.67 (runs 1 and 2 under load 23 to 36; excluding them, 1.88 to 1.98).
- English, 5 runs: median RTF **1.55**, range 1.26 to 1.77.
- Peak resident memory: **1.91 GB** in every run (1,910,424 to 1,911,008 KiB).
- Model load: 1.1 to 15.8 s, mostly under contention.

Reading: on this machine, candle Whisper small runs slower than real time: about 1.3 to 2 times the audio duration on the
runs with the lowest load (English runs 4 and 5, German runs 3 to 5 at load 12 to 29, all shared). A 10-second answer would
take roughly 13 to 20 seconds to transcribe, which misses the "well under 10 seconds" responsiveness that the research report
asks for. Tuning the machine (performance governor, turbo off, no other load) could lower this, but it is not measured here,
and the spike does not show that it would close a gap of about 2x.

## Word error rate (strict, against the FLEURS reference; run 1 of each language)
Normalisation: lower case, punctuation removed, no number conversion. Only 3 clips per language, so the figure is an
indication, not a benchmark.

| Language | Words | Errors | WER | Notes |
|---|---|---|---|---|
| German | 59 | 1 | 1.7% | "meilen" heard as "malen" (the only error) |
| English | 69 | 9 | 13.0% | "javanese" heard as "japanese" (x3), "archipelago" split, "u.n." as "un", "peanuts" as "peanut", "chillies" as "chilies" |

Full per-clip output: `wer.txt`. The English WER is dominated by one clip with proper nouns and spelling variants.

## Not measured, and why
- Accuracy on a larger clip set: only 3 clips per language were used, to keep the runs within the session's time.
- Other model sizes (base, medium, large-v3-turbo) and quantised weights: not built; candle's Whisper example has no quantise
  option for this path.
- sherpa-onnx and Parakeet: not built here. The comparison that EPIC-083 follow-up 4 asks for needs its RTF on this machine.
- Idle-machine figures: not possible here (governor needs root; the machine was shared).
- Energy, first-token latency and streaming: not in scope.

## Sources of the tool
- candle 0.11.1 whisper module (mel via `pcm_to_mel`; decoder loop written for this spike, after the candle example's
  single-window path).
- Slaney mel filterbank computed in `tools/speech-spike/src/mel.rs`; it is not Whisper's shipped `mel_filters.npz`, so
  small numeric differences from the reference front end are possible.

## Clip restoration (STORY-0269, 2026-12-02)

Re-fetched from the Hub dataset `google/fleurs` at revision `70bb2e84b976b7e960aa89f1c648e09c59f894dd` (the revision recorded above), official files only:
`data/de_de/audio/dev.tar.gz`, `data/en_us/audio/dev.tar.gz` (the validation split), and `data/de_de/dev.tsv`, `data/en_us/dev.tsv` for the ID mapping.
Archive members are named by opaque IDs, and FLEURS has several recordings per sentence ID, so each candidate recording was hashed and matched by SHA-256 to the recorded value.
All six clips match the recorded hashes (no mismatch; no re-measurement was needed):

| Clip | Archive member | Bytes | SHA-256 | Result |
|---|---|---|---|---|
| `de_de_1581.wav` | `dev/10249467818655484680.wav` | 576,058 | `0da25646c505454f762cf556d15a8396ca5f0f380568f51ef36783cdacc5cd72` | match |
| `de_de_1586.wav` | `dev/10031412691154736538.wav` | 829,498 | `1942763aa0b6903ba0305fe95d665497efdd75aacbb605f79d6484ac6470b33d` | match |
| `de_de_1588.wav` | `dev/10128878214126221959.wav` | 725,818 | `530b2731ea11b737116853d9c2a2fc4d081c8d618dcef195c608e068c41997d3` | match |
| `en_us_1510.wav` | `dev/1009709090964908274.wav` | 506,938 | `e5664ae10a6273fbe0009068e512f4c416cccbeff19d3d2d11e5fb8d72d03fb7` | match |
| `en_us_1548.wav` | `dev/10010138729160973689.wav` | 418,618 | `048169439c0328b758349af74aeb54a82a7a476e309709eb791dced06db25d48` | match |
| `en_us_1620.wav` | `dev/10035998729701048400.wav` | 1,048,378 | `5fefdcd12d4c136762cc7841b084126fc60c6d6410f983cc9f82b6cfc45737a2` | match |

The same revision's TSV lists other recordings of the same sentence IDs (for example `de_de_1586` also has `10031412691154736538` and `13416209024459339640`), which do not match the recorded hashes and were not used.
`clips-manifest.json` also matches its recorded SHA-256 (`2cc80009acc384b5bedf97b9b4ee701113eb523cf542121306d07f161b9d8d09`).
The clips are stored outside git in `/home/louisgoodnews/.cache/studyfrog-speech-spike/clips/` under the names above.
The Parakeet model and the whisper-small weights were not re-downloaded, because no batch was re-run.
