# Voice handling with local models: what is still open (EPIC-083)

Date: 2026-12-20. Status: draft for the owner. Epic: EPIC-083. Author: AGT-217 (research agent).
Scope: the questions that the earlier report (`docs/research/voice-local-models-report.md`, 2026-11-29, measured 2026-12-01)
left open, and what the decisions of 2026-12-02 to 2026-12-08 changed. This note does not repeat the settled decisions. It
does not decide anything: each open question ends with options and a recommendation, and the owner decides.

## 1. Summary

- **Settled since the report** (do not reopen without cause): sherpa-onnx is the speech runtime (DEC-0030, ADR 0016); Whisper
  small int8 is the first-release Whisper weight (DEC-0034); Parakeet TDT v3 is the recommended speech-to-text model, with the
  user choosing in the GUI (DEC-0035); English read-aloud runs on Kokoro (DEC-0020, DEC-0032); read-aloud is English only
  (DEC-0045); microphone capture uses cpal (DEC-0036); push-to-talk is the only capture mode (DEC-0040).
- **Still open, and only the owner can close them:** the push-to-talk latency budget; the default speech model; the German
  speech output voice; the always-listening question; the consent wording and the legal reading of voice data; whether a
  system speech API is an optional layer; and which machine the figures describe.
- **Two records conflict and need the coordinator's attention** (section 5): the German eSpeak-ng data licence is recorded
  both as unstated (DEC-0031) and as accepted (DEC-0043), and two different files carry the number DEC-0043.

## 2. Sources and method

- **Read in the repository:** EPIC-083; `docs/research/voice-local-models-report.md`; DEC-0009, 0014, 0015, 0019, 0020,
  0030 to 0036, 0037 to 0041, 0043 (both files), 0045 to 0047, 0053, DEC-0087; ADR 0016; `docs/benchmarks/speech-spike-2026-12-06-piper-de/results.md`;
  the summaries in `docs/benchmarks/parakeet-spike-2026-12-03/` and `docs/benchmarks/whisper-int8-spike-2026-12-05/` (their
  `results.md`, not the raw logs); ADR 0014 and the EPIC-067 text (for the reference machine).
- **Not re-measured.** No figure in this note is new. Speed and memory figures are the ones the decisions quote.
- **Web, opened:** the Microsoft Learn page "Speech recognition in Windows apps"
  (https://learn.microsoft.com/en-us/windows/apps/develop/input/speech-recognition, updated 2026-09-21).
- **Web, search snippets only (page not opened):** the EDPB Guidelines 02/2021 on virtual voice assistants (v2.0, adopted
  2021-07; https://www.edpb.europa.eu/system/files/2021-07/edpb_guidelines_202102_on_vva_v2.0_adopted_en.pdf). The fetch
  returned a binary PDF that could not be read. The GDPR statements in section 4.5 are therefore unverified against the
  text, and the owner or a lawyer must check paragraphs 31 and 125 to 132 before relying on them.
- **Web, search snippets only:** the speech-dispatcher and espeak-ng voice documentation
  (https://github.com/espeak-ng/espeak-ng/blob/ea365af43ce8307833ddc47f0a6bfb2afaad5286/docs/voices.md;
  https://chromium.googlesource.com/external/github.com/brailcom/speechd/+/HEAD/README.overview.md). Used only for the
  Linux row in section 4.6, which no measurement covers.

## 3. Open questions

### 3.1 Push-to-talk latency budget

- **Status:** open. DEC-0030 accepted the latency estimates and set no budget. DEC-0035 says the GUI must not state one.
- **Figures on the table** (RTF medians, from the decisions; processing time for a 10-second answer, model load excluded):
  - Parakeet TDT v3 int8, sherpa-onnx: RTF 0.098 German, 0.136 English, so about 1.0 to 1.4 s (DEC-0019, ADR 0016).
  - Whisper small int8, sherpa-onnx: RTF 0.485 German, 0.513 English, so about 4.9 to 5.1 s (DEC-0034).
  - Whisper small fp32, sherpa-onnx: about 5.6 to 5.8 s (ADR 0016).
  - Not measured: first answer after start-up including model load, and key release to transcript shown.
- **Options (one line each):**
  - A. A budget of about 2 s after key release. Only Parakeet can meet it, and only if the first answer is not slower.
  - B. A budget of about 6 s. Whisper small int8 and Parakeet both meet it on the medians.
  - C. No budget until a key-release-to-transcript measurement exists.
- **Recommendation:** C now, then B or A once that measurement exists. The median RTF excludes model load and the
  first answer, so a budget set today would rest on a figure the project has not measured.

### 3.2 Default speech-to-text model for the first release

- **Status:** open in substance. DEC-0035 makes Parakeet the recommended model and the user the chooser. DEC-0035 says the
  accuracy test (30 or more clips per language) can change that. It has not been run.
- **Evidence:** German WER on 3 clips (59 words): Whisper small int8 5.1% (3 errors), Parakeet 6.8% (4 errors), candle
  Whisper 1.7%. English on 3 clips (69 words): Parakeet 11.6% (8), Whisper 13.0% (9). The sample cannot separate these
  (one word is 1.7 points).
- **Options:**
  - A. Keep DEC-0035 as it stands: Parakeet recommended, pre-selected, Whisper the fallback.
  - B. Make Whisper small int8 the default. Smaller download (about 375 MB against about 671 MB), slower.
  - C. Run the larger German and English set first (STORY-0203 is the planned home), then choose.
- **Recommendation:** C. Keep A in place until the larger set exists. The Parakeet memory figure is still unmeasured, and
  DEC-0035 says the GUI must not show it until measured (STORY-0320).

### 3.3 German speech output voice

- **Status:** open. The German Piper spike (STORY-0270) was recorded as blocked on 2026-12-06 (`speech-spike-2026-12-06-piper-de`).
  DEC-0043 (2026-12-07) then accepted the eSpeak-ng data licence as Apache-2.0 and allowed the spike to go on to the voice
  file. DEC-0047 accepted the GPL phonemiser for the product path. The voice file's own licence is still unknown per file
  (DEC-0033).
- **Facts:** the candidate is `de_DE-thorsten-medium`, 63,221,984 bytes for the `.onnx` file, with the Thorsten-Voice dataset
  stated as CC0 on the model card. The voice has not been run, and no real-time factor or listening check exists.
- **Options:**
  - A. Piper Thorsten voice through sherpa-onnx, with the DEC-0033 credit notice. The owner accepts the unknown per-file
    voice licence, runs the measurement, and does a listening check.
  - B. A community Kokoro German fine-tune. Its data provenance is an owner question (DEC-0014, option A).
  - C. English only for now, as DEC-0045 already does.
  - D. An OS voice (espeak-ng through speech-dispatcher on Linux, the Windows voices) as an optional German fallback.
    Not measured for German quality; section 3.6 covers the API side.
- **Recommendation:** C until the owner accepts the Thorsten voice's licence reading. If accepted, A, with the measurement
  the 2026-12-06 spike lists (RTF, peak memory, WAV format, listening check). Option B is weaker on provenance; option D is
  a fallback only.

### 3.4 Always-listening or push-to-talk only

- **Status:** open (the epic's last open question). DEC-0040 implements push-to-talk only.
- **Options:**
  - A. Push-to-talk only (the current build). The learner presses and releases, and the recording indicator shows.
  - B. Push-to-talk plus an explicit hands-free toggle with a visible indicator. Needs a voice-activity detector, which this
    research did not evaluate.
  - C. Always listening. Needs a detector, a wake or start rule, continuous microphone use, and its own consent decision.
- **Recommendation:** A for the first release. B and C should be a separate story with a measurement of the detector and
  a consent decision of their own. This note has no evidence on detector quality or false triggers.

### 3.5 Consent and privacy wording

- **Status:** the position is written in the earlier report (section 6) and matches DEC-0040 (push-to-talk, no audio file).
  No decision records it, and the epic asks that the model be decided before capture is built. The capture code exists
  (DEC-0036, DEC-0040), so the decision is now due.
- **What the sources support:**
  - Microsoft's own API states that speech recognition needs microphone permission and, for dictation, online speech
    recognition enabled in the OS privacy settings (see section 3.6). The OS prompt is not app-level consent.
  - The EDPB guidance (2021, snippet only, not opened) reportedly treats voice as biometric data where it is used for unique
    identification, and it says accidental recordings should be deleted and retention kept short. Industry comments dispute
    whether voice is biometric by nature. The final text was not read, so this is unverified.
- **Options:**
  - A. Keep the position as written: local only, push-to-talk, no audio file, no speaker identification, and the OS prompt
    as the only consent.
  - B. A. plus a first-use screen in the app that says audio is processed on the device and is not stored, with a button to
    accept.
  - C. A. or B., plus a rule that a remote speech service is never added without an explicit opt-in (already the position).
- **Recommendation:** B, with C as a standing rule. Add a rule that StudyFrog does no speaker identification and keeps no
  voiceprint, so the biometric reading in Article 9 is not triggered by design. Whether GDPR applies at all to a local-only
  app depends on the distribution model, which the owner should decide with a legal view.

### 3.6 System speech APIs as an optional layer

- **Status:** open. The epic asks for this comparison. The earlier report named the system APIs but did not compare them, and
  the STT decision (DEC-0030) does not cover them.
- **Windows (source opened, Microsoft Learn):** `Windows.Media.SpeechRecognition` needs MSIX package identity; unpackaged apps
  cannot use it. The free-text dictation grammar and the web-search grammar are online and need a network connection.
  Programmatic list and SRGS constraints run locally and suit closed answers. Predefined grammars recognize up to 10 seconds.
  Offline German dictation is not documented on that page, so it is unverified. StudyFrog's packaging (MSIX or not) is not
  in the repository's decisions.
- **Linux (snippets only):** speech-dispatcher is a TTS layer over several engines, with espeak-ng as one backend, and German
  voices depend on the installed engine. No system speech-to-text API was found for Linux in this search.
- **Options:**
  - A. sherpa-onnx only (DEC-0030). One runtime for both directions, offline, measured.
  - B. Windows `SpeechRecognition` as an optional layer for closed answers (list constraints), local. Needs packaging.
  - C. Windows dictation as an option. Online, so it conflicts with the offline position unless the owner accepts a
    network call the user chooses.
  - D. speech-dispatcher or OS voices as an optional TTS layer where present. Quality varies and is not measured for German.
- **Recommendation:** A for the first release. Treat B as a later spike only if the owner wants a closed-answer mode on
  Windows. Reject C as a default: its free dictation is online. D is a fallback that needs its own German measurement.

### 3.7 Which machine the figures describe

- **Status:** open, and it affects every latency figure. The records disagree.
  - ADR 0014 and `docs/research/voice-local-models-report.md` name the i5-10210U (4 cores, 8 logical CPUs) as the reference machine.
  - EPIC-067 says the reference machine is `/home/louisgoodnews` (the machine this worktree runs on).
  - ADR 0016 (2026-12-05) says the 2026-12-03 batch was "measured on the development machine, not the owner's reference machine."
  - The 2026-12-01 quiet batch ran with SMT off and turbo disabled, so it is not the reference-machine hygiene either.
- **Options:** A. Owner names the reference machine for speech figures, and the 2026-12-01 and 2026-12-03 batches are labelled
  with it. B. The speech figures are for a named development machine, and the reference-machine figures wait for STORY-0201
  and STORY-0203.
- **Recommendation:** B until the owner names the machine. Do not quote a speech figure as a reference-machine figure in the GUI
  or the docs.

## 4. Settled, or open only in detail (for completeness, not for decision)

- **4.1 Runtime:** sherpa-onnx, child process (DEC-0030, ADR 0016). The ADR's runtime binary size and licence are still
  unrecorded (ADR 0016 consequences, item 4); the owner's packaging decision needs them.
- **4.2 Whisper weights:** int8 in the first release (DEC-0034). The accuracy confirmation is the larger set in 3.2.
- **4.3 Downloads:** staged as `.part`, renamed after SHA-256, placed under `speech/` (DEC-0037, DEC-0038). Windows only for the
  sherpa-onnx runtime archive (DEC-0041); no Linux runtime archive is chosen.
- **4.4 Push-to-talk states and failure rows:** DEC-0040 and the earlier report's section 8.2. Each row needs a test (STORY-0324).
- **4.5 Model file licences:** Parakeet CC-BY-4.0 (attribution to NVIDIA in each build), Whisper MIT, Kokoro Apache-2.0
  (DEC-0020), Piper voice unknown per file (DEC-0033).
- **4.6 Linux capture and playback:** cpal (DEC-0036) and rodio (DEC-0020). No Linux speech runtime archive is chosen, so the
  Linux speech path is not yet end-to-end.

## 5. Corrections to the earlier report and the decision log

- The earlier report's sections 9 to 11 predate DEC-0030 to DEC-0047. Its "open questions" list (section 11) is superseded by
  section 3 of this note. Its recommendation to use Parakeet "after the int8 measurement" is now DEC-0035.
- **Resolved 2026-12-21:** the owner decided the eSpeak-ng data is GPL-3.0-or-later (DEC-0126). The 7 December record is renumbered DEC-0127 and reversed; the 6 December record keeps DEC-0043.
- **Two records numbered DEC-0043 (superseded by the resolution above).** `DEC-0043-espeak-ng-data-licence-accepted-as-apache.md` and
  `DEC-0043-german-piper-spike-blocked-on-espeak-data-licence.md` share a number. The second (blocked, 2026-12-06) is
  superseded in substance by the first (accepted, 2026-12-07). The coordinator should renumber one of them.
- **The eSpeak-ng data licence is recorded in conflict.** DEC-0031 (2026-12-05) says the data's licence is "not stated upstream".
  DEC-0043 (2026-12-07) accepts it as Apache-2.0 as "the owner's reading", while stating that the project's own statement
  names GPL-3.0 or later for the program. The owner's reading should be recorded once, and DEC-0031's consequence reconciled.
- DEC-0035's memory row gives German Whisper at about 0.96 GB from a Windows working-set figure. Section 3.2 of the earlier
  report gives 1.91 GB for candle, a different runtime. The two should not be compared.

## 6. Questions only the owner can answer

1. Which machine are the speech figures for? (section 3.7)
2. Is there a push-to-talk latency budget, and what is it? Or wait for a first-answer measurement? (section 3.1)
3. Keep Parakeet as the recommended default until the larger accuracy set, or change it now? (section 3.2)
4. Accept the Thorsten voice's licence reading (unknown per file, credit notice), so that the German measurement can run? (section 3.3)
5. Keep English-only read-aloud for the first release? (section 3.3)
6. Is always-listening in scope for any release, or is push-to-talk the whole scope? (section 3.4)
7. Accept the consent position, and add a first-use screen? Does GDPR apply to the distribution model? (section 3.5)
8. Is a Windows closed-answer mode worth a spike, and does the packaging allow MSIX? (section 3.6)
9. Record the eSpeak-ng data licence reading once, and resolve the duplicate DEC-0043 number. (section 5)

## 7. Recommendation summary

| Question | Options | Recommendation |
|---|---|---|
| Latency budget | none, about 2 s, about 6 s | none until a key-release measurement exists |
| Default STT model | keep DEC-0035, Whisper default, larger set first | keep DEC-0035; larger set before any change |
| German output | Piper Thorsten, Kokoro German fine-tune, English only, OS voice | English only until the licence reading is accepted; then Piper with measurement |
| Always-listening | push-to-talk, hands-free toggle, always-on | push-to-talk for the first release |
| Consent | as written, plus first-use screen, plus opt-in rule | first-use screen and the standing opt-in rule; no speaker identification |
| System speech APIs | sherpa only, Windows closed-answer, Windows dictation, OS TTS | sherpa only; Windows closed-answer as a later spike |
| Reference machine | name it, or label as development machine | label as development machine until named |

## 8. Sources

Opened:
- Microsoft Learn, "Speech recognition in Windows apps": https://learn.microsoft.com/en-us/windows/apps/develop/input/speech-recognition

Repository (opened): the files listed in section 2.

Search snippets only (page not opened, not relied on for a fact that is not flagged):
- EDPB Guidelines 02/2021 on virtual voice assistants, v2.0: https://www.edpb.europa.eu/system/files/2021-07/edpb_guidelines_202102_on_vva_v2.0_adopted_en.pdf
- espeak-ng voice documentation: https://github.com/espeak-ng/espeak-ng/blob/ea365af43ce8307833ddc47f0a6bfb2afaad5286/docs/voices.md
- speech-dispatcher overview: https://chromium.googlesource.com/external/github.com/brailcom/speechd/+/HEAD/README.overview.md
