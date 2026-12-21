---
id: STORY-0270
type: story
title: "Spike: German Piper voice through sherpa-onnx"
status: dropped
resolution: wont-do
priority: medium
epic: EPIC-083
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/decisions/DEC-0121-piper-spike-unblocked.md, docs/decisions/DEC-0127-espeak-ng-data-licence-accepted-as-apache.md, docs/decisions/DEC-0101-voice-handling-open-questions-decided.md]
commits: [aa5c454a, c27ec515, 537ecaf2, 62af1419, a7490941]
pull_requests: []
labels: [m14, docs, slm]
estimate: 3
created: 2026-12-02
updated: 2026-12-21
---

# STORY-0270: Spike: German Piper voice through sherpa-onnx

## User story

- Check the licence of the eSpeak-ng data first, from its source, and record it as found with the URL of its licence text.
  Stop and go to the owner if it is GPL-3.0 or unclear. No German voice file is downloaded before this check passes.
- Pick one named German Piper voice from the de_DE voices listed in DEC-0014 (rhasspy/piper-voices), record the reason for
  the choice, and check and record its voice-data licence as found, with the URL of the licence text.
- Run it through sherpa-onnx on a fixed German text, the same runtime as STORY-0262 and STORY-0269, so the ADR (STORY-0271)
  compares one runtime.
- Measure real-time factor (synthesis time divided by audio duration) and peak memory on the reference machine, and have the
  owner listen to each of five sentences.
- Write a go or no-go for German speech output on the reference machine: licence and speed only. Choosing the product voice
  is an owner decision.

## Acceptance criteria

- [x] One named German Piper voice is recorded with its voice id, model version, source URL and SHA-256 of each file, and the licence of its voice data is recorded as found, with the URL of the licence text
- [x] The licence of the eSpeak-ng data that the German path loads is recorded as found, with the URL of its licence text, before any German voice file is downloaded; if that data is GPL-3.0 or the licence is unclear, the result is a no-go and the question goes to the owner, not decided by the spike
- [x] The Piper engine (GPL-3.0) is not linked into the product: the results file records that only the ONNX voice files run through sherpa-onnx (Apache-2.0), and `cargo tree` shows no Piper engine crate in the dependency graph
- [ ] The recorded voice-data licence permits offline local use in the product; if it does not, or is unclear, the result is a no-go and the question goes to the owner, not decided by the spike
- [ ] Real-time factor is recorded as a median over 5 runs for a fixed German text (five sentences of 10 to 15 words, written into the results file), with the range and the 1-minute load before each run, measured in the quiet batch (every run started at a 1-minute load of 2.0 or less)
- [ ] Peak resident memory of each run is recorded in KiB from the child process
- [ ] The generated WAV files are written outside git, and their sample rate, channel count and duration are recorded
- [ ] A listening check by the owner is recorded as pass or fail for each of the five sentences; no automatic quality score is reported as a result
- [x] The runtime is the same sherpa-onnx release as STORY-0262 and STORY-0269, or the results file records why it is not, and a no-go is written if the Piper voice does not run on it
- [x] The time to first audio for a card is not claimed: the results file states it is not measured, and the read-aloud budget is left to STORY-0272

## Resolution

Unblocked 2026-12-20 (DEC-0121): the 2026-12-06 gate was cleared by DEC-0127 (renumbered from DEC-0043) on 2026-12-07, and `blocked_by` is empty, so the status is backlog. The earlier gate result was no-go until the owner decided. The eSpeak-ng data licence is unstated
upstream (the program is GPL-3.0 or later), so criterion 2 treats it as unclear. No German voice was downloaded.
Done: voice metadata and digests from primary sources, the download plan in `crates/studyfrog-net/src/piper_plan.rs`
(not offered without the credit notice, 5 tests pass), and the results file
`docs/benchmarks/speech-spike-2026-12-06-piper-de/results.md`. Not done: the voice's offline-use licence (unknown per
file, criterion 4), and every measurement and the owner's listening check (criteria 5 to 8).

## Notes

### Context

EPIC-083 follow-up 3, rescoped by DEC-0015 (option b, accepted 2026-12-02). The original story was a spike for one
German Kokoro voice. DEC-0014 found that the official Kokoro v1.0 release has no German voice, and that the community German
fine-tunes have a training-data provenance question the owner has not decided. DEC-0014 accepted English-only read-aloud now
(STORY-0272) and a German Piper spike later, after the eSpeak-ng data licence is checked. This story is that spike.

The Kokoro criteria of the earlier version (one Kokoro German voice, its fine-tune's licence) are withdrawn by DEC-0014 and
DEC-0015. The story was `blocked` on that point and moves to `backlog` on the owner's acceptance of DEC-0015. Its ticked
criterion (time to first audio) was unticked: it holds only as a statement that the work is not done.

The research note (`docs/research/voice-local-models-report.md`) recommends Piper not as the default, because its engine is
GPL-3.0 and its upstream repository is archived. The spike runs only the ONNX voice files through sherpa-onnx, which is
Apache-2.0, so the GPL engine is not linked. Whether the eSpeak-ng data that Piper uses is GPL is unverified (DEC-0014,
Option B) and is the first check.

### Design Notes

- Benchmark plan (`docs/guides/BENCHMARKING.md`): the same batch rules as STORY-0269: machine identity from
  `scripts/bench-machine.sh` before the batch, the quiet gate before every run, 5 runs, the load and busy count in each header,
  medians with ranges, results under `docs/benchmarks/speech-spike-<date>-piper-de/`. The text is fixed so that runs are
  comparable; the duration of the output is the denominator, so a longer output does not make a run look faster.
- Speech output has no budget in BENCHMARKING.md yet. This spike records figures; it sets none.
- The listening check is recorded as a file in the results folder (one pass or fail line per sentence, with the owner's name
  or handle as given). It is not claimed in the story or in a commit message without that file.
- Model files and WAV output stay outside git, as the spike clips do.

- Owner decision DEC-0127 (renumbered from DEC-0043, 2026-12-07) accepts the eSpeak-ng data as Apache-2.0, so the precondition in criterion 2 was met by that decision. That decision is reversed by DEC-0126 (2026-12-21): the data is GPL-3.0-or-later, so the German path is a no-go.

### Dependencies

- EPIC-083 (research note and privacy position).
- STORY-0262 (the sherpa-onnx runtime, the quiet-batch method and the machine rules). STORY-0262 is `done`.
- STORY-0269 (the same sherpa-onnx release and the same batch rules).
- DEC-0014 (German speech output voice: English now, German Piper spike later) and DEC-0015 (this re-scope).
- EPIC-067 (reference machine and benchmark rules).
- Precondition: the eSpeak-ng data licence check (criterion 2). It comes before any download, and a GPL-3.0 or unclear result stops the story.
- Feeds STORY-0271 (ADR: speech runtime), which depends on this story and STORY-0269.

### Open Questions

- Is the eSpeak-ng data licence GPL-3.0, or permissive? This is unverified (DEC-0014, Option B). If it is GPL-3.0 or unclear,
  the German path is a no-go and the question is an owner or lawyer question; the spike does not decide it.
- Does the owner accept the voice-data licence of the chosen German voice for offline use in the product? If unclear, it is
  an owner question.

## Progress (2026-12-07): blocked on phonemisation

- **Voice chosen for the spike:** `de_DE-thorsten-medium` (Piper, rhasspy/piper-voices). It is the only de_DE voice whose
  data licence has been checked (CC0 dataset, DEC-0014 and DEC-0033). This is a spike choice; the product voice stays an
  owner decision.
- **Files and SHA-256 (as downloaded 2026-12-07):**
  - `de_DE-thorsten-medium.onnx` (63 221 984 bytes): `fd270eb3d1ebf91d763f8a0f949b1b1bebdfefaea18c3aaf8577dd34536e064f`
  - `de_DE-thorsten-medium.onnx.json`: `e5bb7410dcbbcc0be6f4544f6bc66612b315ab5cb3099ec44bb46d860bc7cca9`
  - `MODEL_CARD`: `c638118fb06eb07d59e60270097c250cf2de81a037320a8a6306fec652ad13b0`
  - sherpa-onnx archive `vits-piper-de_DE-thorsten-medium.tar.bz2` (k2-fsa tts-models release, 67 214 254 bytes):
    `50487d9c95fdf2191f31d2588569381063ba1591dcd4c7d4bdd30f12b2191714`. It bundles the model, `tokens.txt` and `espeak-ng-data`.
- **Runtime:** sherpa-onnx 2.0.3 from the pip wheel (Python), the same version as the project's Windows runtime. The wheel is a
  different package from the app's setup-wizard archive, so this is not yet the same binary.
- **Blocker:** synthesis returns no audio. The log reads `phoneme_codepoints is empty, no lexicon, and no frontend available`.
  The eSpeak frontend is not initialised for this model in this build, even with `data_dir` pointing at the bundled
  `espeak-ng-data`. Each configuration tried (`data_dir`, `data_dir` with `dict_dir`, `lexicon` empty) produced zero samples.
  The runtime's DLL contains eSpeak-ng and piper-phonemize strings, so the frontend may exist but not be selected.
- **Not measured:** real-time factor, peak memory and the five listening samples. No WAV files were produced.
- **Machine:** the measurements would have been taken on a Windows machine. The reference machine (`homebox-ref`, per
  `docs/benchmarks/reference-1.0.0/machine.txt`) is a different machine, so any timing here would need labelling.
- **Next:** find out why the frontend is not selected (check sherpa's Piper example with the same archive), or run the spike
  on the reference machine. Then measure RTF over five runs and peak memory, and produce five WAV files for the owner.

## Progress (2026-12-07, second pass): measurement blocked on phoneme symbols

- The owner allowed a GPL phonemiser for measurement only (DEC-0046). `piper-phonemize` has no Windows wheel. `piper-tts` 1.9.0
  was installed in a separate scratch environment and its `PiperVoice.phonemize` returns the phonemes.
- The rhasspy model (`de_DE-thorsten-medium.onnx`, sha `fd270eb3...`) and the archive model (sha `2d98b40b...`) are different
  files. The archive model is the one sherpa loaded.
- The rhasspy voice uses multi-character phoneme symbols (for example `aɪ`). sherpa's Piper token reader accepts only
  single-codepoint lines, and the archive `tokens.txt` drops those 14 symbols.
- With the archive model, the same sentence ("Guten Morgen.") took 9.3 s to 18 s of audio. The Piper engine takes 0.99 s.
  Those durations are not usable for RTF.
- With the rhasspy model plus sherpa metadata added, sherpa rejects the `aɪ` token line.
- **Next:** decide whether to split the multi-character symbols into a sequence of single codepoints the voice was not trained
  on, or to get a sherpa-compatible export of this voice. The second option is the cleaner path. No RTF or memory figures exist yet.

## Progress (2026-12-07, third pass): the model is fine, the sherpa input path is not

- Direct onnxruntime inference with Piper's own phoneme IDs (BOS, pad between phonemes, EOS, scales from the voice JSON) gives
  1.01 s for "Guten Morgen." with the rhasspy model and 0.71 s with the archive model. Both are plausible durations, so the
  models are not the cause.
- sherpa-onnx 2.0.3 with `GenerationConfig.phoneme_codepoints` gives 9 s (no pads) or 18 s (pads) for the same sentence. The
  input path through sherpa is the fault. The `GenerationConfig.tokens` field does not accept string or integer lists in this
  version.
- Not measured: RTF and peak memory through sherpa. Direct onnxruntime figures would not be the spike's runtime, so they are
  not reported as the spike's result.
- **Next:** the spike needs an answer from sherpa's Piper input handling, or a runtime change that the owner approves.

## Result (2026-12-07, fourth pass): measured through sherpa, not on the reference machine

- **Input path found.** The release CLI (`sherpa-onnx-offline-tts`, v2.0.3) deprecates `--vits-data-dir` since v2.0.0 and points
  to `GenerationConfig.phoneme_codepoints` with an external phonemiser (upstream `python-api-examples/test-offline-tts-piper-phonemize.py`).
  The shape is one inner list of codepoints per sentence string. The earlier one-list-per-symbol shape was the fault.
- **Measured** (`de_DE-thorsten-medium`, sherpa archive model, 4 threads, five sentences, five runs): RTF per run 0.105, 0.106,
  0.103, 0.108, 0.100. **Median RTF 0.105.** Audio per run about 16 s. **Peak RSS 281 MB.**
- **Machine:** Windows, Intel family 6 model 181. This is not the reference machine (`homebox-ref`), so these figures are not
  reference-machine figures. Re-run on `homebox-ref` before the go/no-go is final.
- **Phonemes from piper-tts** (GPL-3.0, scratch environment only, DEC-0046). Nothing GPL is shipped.
- **Not measured:** the product runtime. The app's release CLI takes no phoneme input, so the product path needs a Python or
  C API integration, or a phonemiser that ships. Either is a decision.
- **Listening:** five WAV files (`sentence-1.wav` to `sentence-5.wav`) are for the owner to listen to. Not yet heard.
- **Go/no-go (speed and licence only, per the story):** speed passes on this machine (RTF 0.105). Licence is open: the
  phonemiser is GPL-3.0, so a product path cannot use it without a separate decision. The story remains `backlog`.
- **Known quality limitation.** The Piper phoneme `aɪ` is a multi-character symbol. Through codepoint input it is split into `a`
  and `ɪ`, which may sound wrong. It occurs in sentences 3, 4 and 5. The listening check must listen for it.
- **Input shape confirmed.** Sherpa adds the `^`, `_` and `$` markers itself. Pass only the phoneme codepoints, one inner list
  per sentence, as the measurements did.

## Progress (2026-12-21)

Criterion 2 has a result: the eSpeak-ng data is GPL-3.0-or-later (DEC-0126), so the German Piper path is a no-go. The story stays `backlog`.

Dropped (2026-12-21). DEC-0126: the eSpeak-ng data is GPL-3.0-or-later, so criterion 2 is a no-go for the German Piper path. No German voice file is downloaded through this path.
