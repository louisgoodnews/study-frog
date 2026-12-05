# DEC-0036: Microphone capture uses cpal 0.17, with a small recorder of our own

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the implementing agent for STORY-0323, within the build-vs-buy rule (P10)
- **Research:** the cpal 0.17.3 source already in the lockfile through rodio 0.22.2 (Apache-2.0)
- **Items affected:** STORY-0323, STORY-0322
- **ADR:** none

## Decision

1. **Capture uses `cpal = "0.17"`** (0.17.3 in the lockfile, the same version rodio already pulls in, so no second
   audio stack is added). It is Apache-2.0, and its Windows backend is WASAPI.
2. **The recorder is ours:** the thread, the stop signal, mono mixing, resampling to 16 kHz, the 0.2 s duration rule,
   and the WAV writer are small modules in `studyfrog-speech` (`record_*.rs`). None is a hard general problem that a
   crate would solve better for this use.
3. **Resampling is simple:** averaging when the device runs above 16 kHz, linear interpolation below it. A polyphase
   filter may be better; measure the recognizer's word error before paying for one.

## Comparison

| Option | Verdict |
|---|---|
| `cpal` 0.17 directly | Chosen. Low-level, the backend rodio itself uses; no new system library on Linux beyond the ALSA build rodio already needs. |
| `rodio` | Playback only. It has no input stream, so it cannot record. |
| `hound` for WAV | Not needed: the writer is about 30 lines and the format is fixed (16-bit PCM mono). |
| `rubato` for resampling | Not needed for speech at this stage; revisit if measurements show a loss. |
