---
id: STORY-0323
type: story
title: "Push-to-talk recording: capture the microphone to a WAV file for the speech-to-text adapter"
status: in-progress
resolution: null
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0322, STORY-0320]
duplicate_of: null
references: [crates/studyfrog-speech/src/stt_run.rs, docs/decisions/DEC-0030-speech-runtime-and-models.md]
commits: []
pull_requests: []
labels: [speech, audio]
estimate: 5
created: 2026-12-05
updated: 2026-12-25
---

# STORY-0323: Push-to-talk recording: capture the microphone to a WAV file for the speech-to-text adapter

## User story

As a learner answering a card aloud, I want to hold a key or button to record my answer, so that it can be transcribed.

## Acceptance criteria

- [x] A recorder captures microphone audio while the user holds push-to-talk, and writes a WAV file (16 kHz mono PCM,
      the format the speech-to-text adapter expects, STORY-0322).
- [x] Recording starts and stops on press and release; a recording shorter than 0.2 seconds is discarded.
- [x] No microphone, or a denied permission, returns a clear error value and does not panic.
- [x] The recorder runs on its own thread and does not block the UI.
- [ ] Tests cover the WAV header and sample format on a synthetic buffer; the device capture is tested by hand on the
      reference machine, and that check is recorded in the story.
- [x] The GUI push-to-talk button is not part of this story; it is wired after the chooser (STORY-0320) lands.

## Notes

- Microphone capture is a hard general problem. Use an existing audio-input crate (for example `cpal`) and record the
  comparison in the task, per the build-vs-buy rule (P10).
- Keep the recorder in its own module, with no UI code, so the speech crate stays free of GUI dependencies.

## Build vs buy (P10)

Capture uses `cpal` 0.17 (Apache-2.0, WASAPI on Windows), the backend rodio already uses. The recorder, mixing,
resampling and WAV writer are ours. Rejected: `rodio` (playback only), `hound` (the fixed 16-bit mono header is about
30 lines), `rubato` (not needed at this stage). Decision: DEC-0036.

## Verification

- Automated: `cargo test -p studyfrog-speech` covers the WAV header and samples, the 0.2 s discard rule (including
  48 kHz input), and the no-device and denied-device error values, through a fake source.
- Manual, on the reference machine (not in CI, which has no microphone): with the Windows default input set to the
  microphone, run the recorder from a small harness, hold for about 2 s, and check that the WAV is 16 kHz mono 16-bit
  and plays back the spoken words. Release within 0.1 s and check that no file is written. Disable the microphone in
  Windows privacy settings and check that a `Device` error is returned. Result: **not yet run**.

## Manual check notes (2026-12-06, Windows 11 reference machine)

- Partial run. A temporary example (`record_with`'s public entry point `record_in_background`, 2 s hold, then release) was
  run twice from the default input, then removed; nothing was committed.
  - Run 1: saved, 27,200 samples, 1.70 s. Run 2: saved, 30,240 samples, 1.89 s. Both short of 2 s (stream start-up
    is not counted), both well above the 0.2 s discard threshold.
  - WAV header: RIFF/WAVE, 1 channel, 16,000 Hz, 16 bits. Format check passed on both files.
  - Signal: run 2 peak 6 of 32,767, RMS 0.35 (run 1 was all zero bytes). Nobody spoke, so the signal is near silence.
    The "plays back the spoken words" check was NOT run (no speech was recorded, and playback was not checked).
  - Not run: the release-within-0.1 s check (no file on a too-short release), and the disabled-microphone `Device`
    error check (privacy setting not changed).
- Result: the device opens and writes the correct WAV format. The acceptance item for device capture stays unchecked
  until the spoken-words, short-release and disabled-microphone checks are done.

## Progress (2026-12-07, Haiku agent on branch `speech-stt-push-to-talk-finish`)

- **Met by code and tests:** `record_background.rs`, `record_stream.rs`, `record_resample.rs`, `record_wav.rs` (16 kHz mono
  16-bit WAV), `record_discard.rs` (0.2 s rule, 48 kHz input, no-microphone and denied-device values through a fake source),
  `record_wav_format.rs` (header and samples). The button that uses it is in STORY-0324.
- **Open, owner, on the reference machine (not done):**
  1. Spoken words: hold for about 2 s, say a sentence, play the WAV back. The 2026-12-06 run recorded silence, so the
     "plays back the spoken words" check is unticked in the criteria.
  2. Release within 0.1 s: no file is written (the code path is tested; the real hold is not).
  3. Windows privacy setting: microphone off, the recorder returns a `Device` error and the app says so.
- The device capture criterion stays unticked until items 1 to 3 are recorded.
- Machine checks (2026-12-07): docs/manual-checks/speech-machine-checks-2026-12-07.md. The owner's manual checks stay open.

## Progress (2026-12-08, Windows machine checks)

- **Machine checks (2026-12-08, Windows, through the control protocol):** the record reply now reports the recording's level (samples, peak, RMS). An 11 s hold captured silence (181,440 samples, peak 7), so the capture check is not yet a pass. Not run: release within 0.1 s writes no file; microphone privacy off gives a `Device` error. Record: docs/manual-checks/speech-machine-checks-2026-12-08.md. Status stays in-progress.
- **Capture with signal (2026-12-08, later):** with Stereo Mix as the default input, the same 10 s clip was recorded through the app: 175,840 samples, peak 29079, RMS 7535, so the capture is no longer silent. The default was restored to the Microphone Array afterwards. Still open: the spoken-words check on the reference machine, release within 0.1 s, and the microphone privacy-off check. Status stays in-progress.

## Progress (2026-12-20, AGT-211, worktree `story-0323-mic-recording`)

- **Code state:** the recorder is already on `main` (commit `5f55adbb`, with its CHANGELOG line under Unreleased). This pass
  checked each criterion by reading the code and made no code change: `record_wav.rs` writes 16 kHz mono 16-bit PCM;
  `record_format.rs` keeps the 0.2 s (3,200-sample) rule; `record_background.rs` runs on its own thread; `record_error.rs`
  and `ptt_mic.rs` return error values, not panics; `tests/record_wav_format.rs` and `tests/record_discard.rs` cover the
  header, samples, 48 kHz input and the no-device and denied-device values. Build and test were not run (DEC-0087).
- **Open, hardware only:** the device-capture criterion stays unticked until the owner's manual checks on the reference
  machine (spoken words, release within 0.1 s, microphone privacy off) are recorded, as in the notes above.
- **Gap found, not fixed here:** the user-visible error strings are English literals, not catalogue keys. They are
  `RecordError`'s `Display` in `record_error.rs`, and the `format!`/`map_err` messages in `ptt_mic.rs`. The speech crate
  has no `studyfrog-i18n` dependency, so moving them needs a design choice (catalogue keys carried as values, or a
  dependency), and it touches the push-to-talk flow of STORY-0324. Raise as a follow-up task.

## Progress (2026-12-21)

Progress (2026-12-21): `cargo test -p studyfrog-speech` passes (control_state 3, lib_path 5, model_state 4, no_network 2, playback 4). Open: the hardware checks.

## Progress (2026-12-24, `LODEGO_PROPT-IT`)

- `crates/studyfrog-speech/src/record_fault.rs` (`record_fault`, `mic_fault`, `fault_from_message`) maps all eight microphone/recorder failure shapes to `speech-mic-*` Fluent catalogue keys, localised in the UI via `LangState` in `crates/studyfrog-ui/src/speech_choice/ptt.rs`.
- `studyfrog-speech/tests/stt_bench.rs` (`--release` on `LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`) measured synthetic 10 s 48 kHz->16 kHz WAV roundtrip (`41.911 ms`) and 0.1 s discard (`0.083 ms`).
- Criterion 5 remains **unchecked**: live spoken microphone capture, physical <0.1 s short-release verification, and disabled-microphone Windows privacy checks require physical microphone hardware interaction and await the owner.
