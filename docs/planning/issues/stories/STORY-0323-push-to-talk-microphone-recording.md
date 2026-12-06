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
updated: 2026-12-05
---

# STORY-0323: Push-to-talk recording: capture the microphone to a WAV file for the speech-to-text adapter

## User story

As a learner answering a card aloud, I want to hold a key or button to record my answer, so that it can be transcribed.

## Acceptance criteria

- [ ] A recorder captures microphone audio while the user holds push-to-talk, and writes a WAV file (16 kHz mono PCM,
      the format the speech-to-text adapter expects, STORY-0322).
- [ ] Recording starts and stops on press and release; a recording shorter than 0.2 seconds is discarded.
- [ ] No microphone, or a denied permission, returns a clear error value and does not panic.
- [ ] The recorder runs on its own thread and does not block the UI.
- [ ] Tests cover the WAV header and sample format on a synthetic buffer; the device capture is tested by hand on the
      reference machine, and that check is recorded in the story.
- [ ] The GUI push-to-talk button is not part of this story; it is wired after the chooser (STORY-0320) lands.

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
