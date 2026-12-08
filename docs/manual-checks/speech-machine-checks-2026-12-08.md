# Speech machine checks, 2026-12-08 (Windows 11, driven through the control protocol)

Scope: the wizard, install and push-to-talk checks for STORY-0322 to STORY-0325, run on this Windows machine instead of
the reference machine. The app was started normally (`studyfrog.exe`), and the checks were driven with
`studyfrog.exe ctl` (the control protocol, `ui find`, `ui click`, `wizard`, `settle`). Computer-use was not available
over Remote Control. No story box was ticked by this run; the owner records the hand checks.

## Results

- **PASS, STORY-0325, wizard offer before the click.** The MiniLM step lists the sherpa-onnx v2.0.3 runtime with its size
  (27.2 MB), source (github.com), extracted size (80,342,310 bytes) and licence (Apache-2.0), before any download.
- **PASS, STORY-0325, install through the wizard.** The wizard's own "Download (27.2 MB, github.com)" button was clicked.
  The offer then shows "Installed in the models folder." The earlier 2026-12-07 check unpacked the runtime into a scratch
  folder and set `STUDYFROG_STT_BIN` by hand; this run used the app's path, which the wizard now fills.
- **Not checked here, STORY-0325.** Parakeet on Windows through the app, and the PATH decision in DEC-0041 (owner).
- **Not run, STORY-0324, disabled push-to-talk button with no model.** Needs a vault with an answer-type card and a second
  instance with no runtime. Not done in this run.
- **Not run, STORY-0322 and STORY-0323, a timed transcription and device capture through the app.** Push-to-talk needs a
  real press and hold on the microphone; the control protocol has no press-and-hold, so a click would record nothing
  usable. The 2026-12-07 direct timings still stand: Parakeet 8.03 to 9.87 s for the 10.11 s clip (RTF 0.226 to 0.331,
  wall clock including model load), and the transcript that failed on that clip is recorded in
  `speech-machine-checks-2026-12-07.md`.

- **Ran, STORY-0322 and STORY-0323, timed record through the protocol.** `rehearse speech record 11` held the button for
  11 s while `sapi-answer-10s-16k-mono.wav` played through the speakers. The reply reported `samples` 181440 (11.3 s),
  `peak` 7 and `rms` 0.20: the microphone captured almost nothing, so the transcript was empty. The empty transcript was
  a silent capture, not a model result. The clip played out loud and the microphone did not pick it up (no loopback).
  The reply's `release_to_settled_ms` was 3356. Run with a clip played into the microphone or a spoken sentence to time
  the model itself.
- **Finding, push-to-talk disabled after a restart.** A freshly started instance reported "the push-to-talk button is
  disabled: no speech model is present" until Settings was visited. The probe runs only on navigating to Settings or
  the wizard (`nav.rs`), so a restart with models present still shows the button disabled. Not fixed in this run.
- **Not run, STORY-0324 second instance.** The disabled check needs an empty `STUDYFROG_HOME` scratch folder and its own
  vault; not done here.

## Left for the owner

- Hold "Hold to speak", say an English sentence and a German one, release, and record the transcript, the model under it,
  and whether the window stayed responsive (STORY-0324).
- Record the microphone capture: hold about 2 s, say a sentence, play the WAV back; release within 0.1 s writes no file;
  microphone privacy off gives a `Device` error (STORY-0323).
- Time a 10-second answer through the app (STORY-0322 item 7).
- Decide the `PATH` question in DEC-0041 (STORY-0325 item 3).

## State left behind

- The sherpa-onnx runtime is now in the app home (models folder). The app home has Parakeet and Whisper already.
- The Kokoro voice and MiniLM downloads were shown but not clicked.

## Run 2, second instance and short press (2026-12-08, later)

- **PASS, STORY-0324, disabled button with no models.** A second instance with an empty `STUDYFROG_HOME` (no models, no
  runtime), a vault with an answer card, and an answer run. `ui find "Hold to speak"` reports `enabled: false`. The screen
  shows the button greyed out with "No speech model is downloaded yet. Download one in the setup, then it is used here."
  `rehearse speech press` is refused with "the push-to-talk button is disabled: no speech model is present".
  The instance's first-run wizard was finished through `wizard step skip` and the wizard's own Finish button.
- **Inconclusive, STORY-0323, release within 0.1 s writes no file.** With the default home (models present), `press` and
  `release` were sent as two protocol calls. No `cache/push-to-talk.wav` was left afterwards. The gap between the two calls
  was not controlled or measured, so this does not show the 0.1 s threshold.
- **Not possible from the protocol, needs the owner's permission:** a microphone capture of the clip (no loopback device is
  set up; Stereo Mix or a virtual cable would change the audio setup), the privacy-off `Device` error (changes Windows
  privacy settings), and a timed transcription of a real spoken answer (STORY-0322 item 7).

## Wizard words, live check (2026-12-08, scratch home, no downloads)

- **PASS:** wizard start, status (lists the four speech items with index and state), step goto minilm, speech choose whisper and back to parakeet (the saved choice changed each time), finish (open becomes false).
- **PASS, minor finding:** wizard speech download 99 answers ok and starts nothing (no item has downloading set). Out of range should probably be refused; not changed in this run.
- **Not run:** the MiniLM, Ollama and speech downloads (no downloads by request).

## Microphone capture and transcription, through the app (2026-12-08, later)

- **Cause of the silent captures:** the app records from the system default input. The default was the Microphone Array, which heard the speakers only faintly. Stereo Mix was enabled but not the default.
- **Speaker enhancements turned off (owner):** no change to the level. The endpoint change was on the right device.
- **Stereo Mix set as the default input (owner's OK), console and multimedia roles.** Record of the 10 s clip, 11 s of recording: peak 29079, RMS 7535, 175840 samples. Parakeet transcript: "A satalite orbit source and send signals to receivers" (the clip says "As it all I orbits so and sends signals to receivers on the ground"). Release to settled text: 7785 ms. This is the first transcription through the app's own path.
- **Restore not done:** the Windows audio policy call crashed the PowerShell session each time, so the default is still Stereo Mix for console and multimedia. The communications role is still the Microphone Array. Restore in the Sound control panel (Aufnahme tab, right-click Microphone Array, Als Standardgerät festlegen).
