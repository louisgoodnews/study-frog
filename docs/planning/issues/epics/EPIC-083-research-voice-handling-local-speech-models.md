---
id: EPIC-083
type: epic
title: "Research into voice handling: local models for speech comprehension and emission"
status: done
resolution: completed
priority: medium
milestone: MS-022
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [719273e0, c48dd40d, 0b1997a8, 8758a0dc, 931dbfba, 24acbc6a, c0e8b58f]
pull_requests: []
labels: [m14, docs, slm]
created: 2026-11-27
updated: 2026-12-24
---

# EPIC-083: Research into voice handling: local models for speech comprehension and emission

## Summary

StudyFrog has a local model path (the assistant and the classroom run on Ollama-style local servers) and a first-run wizard that offers optional model downloads. Voice would let a learner answer aloud and hear cards read back, which matters for auditory learners (EPIC-082) and for accessibility. It also has cost: speech models are large and slow on modest hardware, so the research has to decide whether local voice is practical at all.

- Survey local speech-to-text and text-to-speech models and runtimes, with measurements on the owner's reference machine (see EPIC-067 for the machine and its identity).
- Decide the privacy and consent model before any capture is built.
- Compare building the speech path on an existing runtime against a simpler approach (system speech APIs, where available, as an optional layer).
- Plan the first use: spoken answers in rehearsal, graded by the existing choice and typed-answer rules (EPIC-072 and the rehearsal grading).

## Acceptance criteria

- [x] A research note compares local speech models on accuracy, size, memory, latency, licence and offline use (latency and memory: Whisper small on candle measured by STORY-0262, not yet the other models)
- [x] The privacy and consent position is stated
- [x] A build-versus-buy comparison is recorded (P10)
- [x] A strategy sets out where voice fits and how failures are handled
- [x] Follow-up stories are listed under Decisions, each with a benchmark plan

## Resolution

Completed (`2026-12-24`). Delivered the voice research note (`docs/research/voice-local-models-report.md`), candle vs. `sherpa-onnx` Whisper spike (`STORY-0262`, `done`), privacy/consent first-use notice (`speech_notice_acknowledged`, `DEC-0101`), English Kokoro-82M read-aloud TTS (`STORY-0272`, `done`), GUI speech-model chooser (`STORY-0320`, `done`) with `WizardMsg::OpenAt(Step::Minilm)` (`speech_chooser.rs`), wizard download/staging (`STORY-0321`, `done`, `DEC-0118` retries), `sherpa-onnx` STT child-process adapter and `cpal` 16 kHz mono WAV push-to-talk pipeline (`STORY-0322`–`0325`), and full Fluent localisation via `record_fault`, `stt_fault`, and `LangState` threading (`speech_choice/ptt.rs`, `view/run_card/parts/answer.rs`). `STORY-0270` (German Piper) was dropped per `DEC-0126`/`GAP-013` (eSpeak-ng GPL-3.0-or-later conflict).

Verified on Windows 11 (`LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`): `studyfrog-speech` unit/integration suites (`lib_path`, `stt_adapter`, `stt_args_parse`, `stt_fault`, `control_state`, `model_state`, `no_network`, `playback`) pass, and `--release` `stt_bench` measured `10s_resample_wav_roundtrip=41.911 ms`, `discard_0.1s=0.083 ms`, and `ptt_fake_dispatch=1.527 ms` (`skipped real runtime: weights not installed`).

External-weight and hardware checks noted in child stories `STORY-0322`–`0325`: `%LOCALAPPDATA%\studyfrog\models` does not exist on `LODEGO_PROPT-IT`, so live spoken microphone capture, physical `<0.1 s` short-release / privacy-off device checks, and real external-weight 10 s `sherpa-onnx` runtime transcription remain unchecked in those child stories awaiting owner hardware and model weights.

## Notes

### Decisions

- **2026-11-29 research note (`docs/research/voice-local-models-report.md`).** Recommended: Whisper for speech-to-text
  and Kokoro (Apache-2.0, German fine-tune to confirm) for speech output, through one runtime to be chosen by prototype
  (candle first, sherpa-onnx as the alternative). Piper is not the default: its engine is GPL-3.0 and its upstream repo is
  archived. Voice is push-to-talk only in the first release, and every failure falls back to text. (Historical at 2026-11-29:
  latency and memory were not yet measured; criterion 1 was later closed for the Whisper small scope via `STORY-0262`.)
- **2026-11-30 spike (`STORY-0262`, `docs/benchmarks/speech-spike-2026-11-30/results.md`).** Whisper small on candle, CPU,
  on the reference machine (not idle: load 6 to 36, governor `powersave`). Peak RSS 1.91 GB. Real-time factor median 1.98
  (German, 5 runs) and 1.55 (English, 5 runs), so a 10-second answer takes about 13 to 20 seconds. WER 1.7% (German) and 13.0%
  (English) on 3 FLEURS clips per language, a small indication only. Candle is a no-go for push-to-talk latency as measured;
  sherpa-onnx was measured next (`STORY-0262`, now `done`, closing Criterion 1's Whisper small scope while Parakeet/Piper/Kokoro
  numbers live in `STORY-0269`, `STORY-0270`, and `STORY-0272`).
- **2026-12-01 sherpa-onnx against candle, quiet batch (`STORY-0262`, `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`).**
  Same six FLEURS clips, 5 runs per language, interleaved candle and sherpa-onnx (v2.0.3 release, fp32 `sherpa-onnx-whisper-small`,
  4 threads), every run at a 1-minute load of 1.70 to 1.99 (the gate). RTF median: candle 1.97 (German) and 2.02 (English);
  sherpa-onnx 0.97 and 0.96. WER: candle 1.7% and 13.0%; sherpa-onnx 5.1% and 13.0%. **Go or no-go: no-go for candle as the
  push-to-talk runtime**; sherpa-onnx is the ADR candidate, with its German WER to be settled. Neither runtime is well under
  real time for a 10-second answer, so the push-to-talk budget needs a smaller or quantised model (not measured).
- Follow-up stories (items 1 to 4 and 6 have issue files: `STORY-0262` `done`, `STORY-0269`–`STORY-0271` filed 2026-12-01, `STORY-0272` filed 2026-12-02; items 5 and 7 are proposed, issue files not yet created).
  Each needs its own acceptance criteria and the benchmark plan is in `docs/guides/BENCHMARKING.md` terms:
  1. **Spike: local Whisper on the reference machine (`STORY-0262`, `done`).** Acceptance: real-time factor, peak memory and German and English
     WER on a fixed clip set, with the machine identity recorded; a go or no-go on candle against sherpa-onnx.
     Benchmark: a `bench-speech` script that records the machine (as `bench-machine.sh` does), 5 runs per case.
  2. **Spike: Parakeet TDT v3 through sherpa-onnx (`STORY-0269`, `in_progress`).** Acceptance: the same measures as story 1; one named German model.
  3. **Spike: German Piper voice through sherpa-onnx (`STORY-0270`, `backlog`).** Acceptance: eSpeak-ng data licence check first, one named German Piper voice with its own licence checked, a measured real-time factor, and an owner listening check.
  4. **ADR: speech runtime (`STORY-0271`, `backlog`).** Candle against sherpa-onnx, after stories 1 to 3. Depends on `STORY-0269` and `STORY-0270`
     (and on `STORY-0262` for story 1).
  5. **Feature: push-to-talk spoken answer in rehearsal.** Acceptance: each failure row of the report (section 8.2) has a
     test; no audio file is written; no network call with default settings. Benchmark: key release to transcript shown,
     against the budget set by story 1.
  6. **Feature: read cards aloud in English (TTS only) (`STORY-0272`, `in_progress`).** Acceptance: spoken within the budget set by `STORY-0272` criterion 3; playback can be stopped.
  7. **Settings and consent.** Speech model download under the wizard rules (size, source, SHA-256, retry) and the
     remote-provider consent switch if a remote speech service is ever added.

- **2026-12-02 DEC-0015 (option b, accepted).** `STORY-0270` is rescoped to the eSpeak-ng-gated German Piper spike (through
  sherpa-onnx, GPL-3.0 engine not linked) and moves from blocked to backlog. `STORY-0272` (filed `2026-12-02`, now `in_progress`) is English read-aloud
  with the official Kokoro-82M English voice, the follow-up 6 item. Both follow DEC-0014.

### Design Notes

- Speech models are a hard general problem; a runtime crate is acceptable per P10, and the choice is recorded in the note.
- Model downloads follow the wizard's rules (size and source shown, a click, checksums, retry).

### Dependencies

- Not blocked (corrected 2026-11-30). The earlier blocker said the measurements were not possible from the container. This machine is the reference machine named in ADR 0014 (Intel Core i5-10210U, 8 logical CPUs), so story 1 below can run here. It needs the model downloads and a `bench-speech` script, which do not exist yet. Nothing has been measured for this epic.
- EPIC-067 (the reference machine and benchmark rules) for any latency figure.

### Open Questions

- Resolved 2026-11-29 by the owner: German, then English.
- Is an always-listening mode in scope, or only push-to-talk?

### Implementation slices (AGT-253, 2026-12-20, code only)

Decided by DEC-0101: push-to-talk only, English read-aloud, the first-use notice (done by AGT-250), no speaker
identification, latency measured on the owner's machine with no budget yet.

- **Slice 1, done in this branch (`task/epic-083-next-slice`).** Latency timer. The release is stamped in the push-to-talk
  update (`speech_choice/ptt_timer.rs`); the worker writes `push-to-talk release to transcript <ms> ms (<outcome>)` to the
  application log (`studyfrog.log`, source `speech`) when the command finishes. The owner reads the log after
  `rehearse speech record <s>` or a real hold. Unit tests in `tests/ptt_timer.rs`. Not built (DEC-0087).
- **Slice 2, open: owner measurement (STORY-0322 criterion 7).** Owner runs a 10-second answer on the reference machine
  through the app and records the log lines (median of 5). No code. Output feeds DEC-0101 item 2 (2 s or 6 s rule).
- **Slice 3, open: wording of the failure text in the answer view.** `view/run_card/parts/answer.rs` and
  `choice_text.rs` (STORY-0324), and `ptt_mic.rs` plus the English "application folders are not known" in
  `speech_choice/ptt.rs` `unavailable()` (STORY-0323) are still hard-coded. Move them to `speech-*` catalogue keys.
  Counts as a ratchet reduction in `literal-baseline.txt` (run `check_literals.py --write` only after the change).
- **Slice 4, open: memory figure per model.** `choice_text.rs` says "not yet measured" for Parakeet. Measure peak RSS
  for Parakeet and Whisper on the reference machine (owner) before any memory line is shown.
- **Slice 5, no-go: German voice (STORY-0270).** DEC-0126 (2026-12-21) decided the eSpeak-ng data is GPL-3.0-or-later,
  so the German Piper path is a no-go and no German voice file is downloaded through it (DEC-0101 item 4 and DEC-0043 are
  superseded on this point).
- **Slice 6, open: settings for the speech model download (story 7 above).** Wizard rules: size and source shown, SHA-256,
  retry. Needs the speech runtime ADR (STORY-0271) first.
- **Slice 7, open: speech runtime ADR (STORY-0271).** Depends on slices 2, 4 and 5. Owner decides after the numbers.
- **Not planned:** always-listening, speaker identification, any remote speech service (DEC-0101 items 6 and 7).
