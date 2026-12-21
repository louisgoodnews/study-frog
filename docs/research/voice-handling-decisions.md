# Voice handling with local models: decisions on the nine open questions (EPIC-083)

Date: 2026-12-20. Agent: AGT-231 (research). Epic: EPIC-083. Input: `docs/research/voice-handling-local-models.md`
(AGT-217, the open questions, section 6). The owner asked research agents to decide these questions by analysis, so
each one below has a chosen option. Each decision is a recommendation for the coordinator to record as a `DEC-NNNN`;
this note does not create a decision record and does not edit any existing one.

Settled decisions were not reopened: DEC-0009, 0014, 0015, 0019, 0020, 0030 to 0047, 0053, 0087 and 0096 were read and
are treated as binding. Where a question is already settled, the decision says so and only confirms the settled position.

No build, test or check command was run (DEC-0087). Machine identity was read with `lscpu`, and web sources were opened
as noted in each decision.

## Summary

| # | Question | Decision | Status of the choice |
|---|---|---|---|
| 1 | Which machine the speech figures describe | This Linux host (Intel i5-10210U) is the reference machine. Figures measured here are reference figures only when they pass the benchmark gate. | Settled by DEC-0096; the coordinator must correct the wrong label in the 2026-12-03 batch. |
| 2 | Push-to-talk latency budget | No numeric budget now. A budget is set after a key-release-to-transcript measurement on the reference machine, by a rule given below. | Decided here. |
| 3 | Default speech-to-text model | Keep Parakeet TDT v3 int8 as the recommended, pre-selected model (DEC-0035). Do not change until the larger accuracy set exists. | Confirms DEC-0035. |
| 4 | Accept the Thorsten voice licence reading | Allow the German measurement now. Do not ship the voice until its own licence is confirmed, or the owner accepts the unknown-per-file reading for shipping. | Decided here, conservative. |
| 5 | Keep English-only read-aloud for the first release | Yes, keep it. | Settled by DEC-0045; confirmed. |
| 6 | Always-listening in scope? | No. Push-to-talk is the whole first-release scope. | Settled by DEC-0040; confirmed. |
| 7 | Consent wording and GDPR | Add the first-use notice (option B) and the standing rules: no speaker identification, no voiceprint, opt-in before any remote service. Design as if GDPR applies. | Decided here; the GDPR applicability reading stays open. |
| 8 | Windows closed-answer mode and MSIX | No spike now. sherpa-onnx only. | Decided here. |
| 9 | eSpeak-ng data licence and the duplicate DEC-0043 | Treat the eSpeak-ng data as GPL-3.0-or-later for compliance. Keep the accepted DEC-0043 reading as the owner's reading. Coordinator renumbers the blocked record. | Decided here; the coordinator carries out the record changes. |

---

## 1. Which machine the speech figures describe

**Settled by DEC-0096** (2026-12-20): the reference machine is "the owner's local machine, the one this repository is
developed on". The question in the note therefore has an answer in the records. What remains is to apply it.

**Options considered**
- A. Name a machine as the reference, and label every figure with it.
- B. Keep the note's proposal: label figures as a development machine until the owner names one. This is superseded
  by DEC-0096.
- C. Treat every machine the repository is developed on as a reference. Rejected, because a baseline must mean one
  machine (ADR 0014, EPIC-067, `docs/guides/BENCHMARKING.md`).

**Chosen:** the Linux host in this worktree is the reference machine.

**Reasons**
- `lscpu` on this host reports an Intel Core i5-10210U, 8 logical CPUs, 2 threads per core, and the product is
  "HP EliteBook 840 G7". ADR 0014 and EPIC-067 name the same CPU.
- The repository's home folder is `/home/louisgoodnews/...`, the path EPIC-067 gives as the reference machine.
- The 2026-12-01 sherpa-onnx batch and the 2026-12-03 batch ran on this host. The 2026-12-05 Whisper int8 batch ran on a
  Windows host (Intel Core Ultra 7 255U), labelled there as "development machine, not the owner's reference". That label
  is correct only if the Windows host is not the owner's local machine, which the records do not say. Figures from it
  keep their Windows label.

**Consequences for figures**
- A speech figure from this host is a reference figure only when it passes the gate in `docs/guides/BENCHMARKING.md`
  (1-minute load under 2.0 at the start of each run, and the machine state recorded). The 2026-12-01 quiet batch meets that
  gate (loads 1.70 to 1.99), with SMT off and turbo disabled. The 2026-12-03 batch ran with SMT on, governor `powersave`
  and 2 to 9 busy processes, so it is a valid comparison within its table but not a reference figure.
- Conditions must be written next to each figure: governor, SMT, turbo, load, and busy processes.

**Corrections the coordinator must make** (no file is edited by this note)
- `docs/benchmarks/parakeet-spike-2026-12-03/results.md` (line 65) and ADR 0016 (line 48) say the batch was "not the owner's
  reference machine". Under DEC-0096 that label is wrong for this host. ADR 0016 is never edited after acceptance, so the
  correction belongs in a new note or a superseding ADR.

**What would change this:** the owner states that the reference machine is a different host, or that the Windows host is
also the owner's local machine. In the second case the figures on that host are reference figures too, and the rule for
labelling must name both.

**Unverified:** that this host is in fact the owner's local machine. The records and the path point to it; the owner
can confirm in one line.

---

## 2. Push-to-talk latency budget

**Status in the records:** open. DEC-0030 accepted the latency estimates, set no budget, and says the owner sets it in a
later decision. DEC-0035 says the GUI must not state a budget.

**Figures on the table** (real-time factor medians, model load excluded, 10-second answer):
- Parakeet TDT v3 int8, sherpa-onnx: RTF 0.098 (German) and 0.136 (English), so 0.98 to 1.36 s of decoding (DEC-0019).
- Whisper small int8, sherpa-onnx: RTF 0.485 (German) and 0.513 (English), so 4.9 to 5.1 s (DEC-0034, Windows host).
  The 2026-12-05 table gives the int8 RTF on the Windows host, so it is not a reference figure (see section 1).
- Not measured anywhere: the first answer after start-up including model load, and key release to transcript shown.

**Options**
- A. About 2 s after key release. Only Parakeet can meet it on the medians, and only if the first answer and the transcript
  display add little.
- B. About 6 s. Parakeet and Whisper small int8 both meet it on the medians.
- C. No budget until a key-release-to-transcript measurement exists on the reference machine.

**Chosen: C now, with a fixed rule for setting the budget.**
- Measure key release to transcript shown, for 10 answers per model, on this host under the gate, with the first answer
  after start-up reported apart from the rest.
- If the 90th percentile for Parakeet is at or under 2 s, set the budget at 2 s (option A).
- Otherwise, if Whisper small int8 is at or under 6 s at the 90th percentile, set 6 s (option B), and keep Parakeet as the
  default only if the owner accepts the slower budget.
- Until then the GUI states no budget (DEC-0035).

**Reasons**
- The median RTF excludes model load and the first answer, so no budget set today would rest on a measured
  end-to-end figure. Setting one now would repeat the gap DEC-0030 already names.
- The rule fixes the numbers in advance, so the owner does not pick a budget that suits a model.

**What would change it:** the measurement itself. A first answer under 2 s with the transcript shown would move the
decision to A at once.

---

## 3. Default speech-to-text model for the first release

**Status:** DEC-0035 makes Parakeet the recommended model, pre-selected, with Whisper small int8 as the fallback and the user
choosing in the GUI. The question is whether that default should change before a larger accuracy set exists.

**Evidence** (three clips per language, from the decisions): German WER Parakeet 6.8% (4 errors of 59 words), Whisper small
int8 5.1% (3 errors), candle 1.7% (1 error). English WER Parakeet 11.6% (8 of 69), Whisper 13.0% (9 of 69). One word is
1.7 to 1.9 percentage points, so the sample cannot separate Parakeet from Whisper.

**Options**
- A. Keep DEC-0035: Parakeet recommended and pre-selected.
- B. Make Whisper small int8 the default. Download about 375 MB against about 671 MB, but roughly five times slower.
- C. Run the larger set (30 or more clips per language, DEC-0035) first, then choose.

**Chosen: A now, with C as the condition for any change.** This confirms DEC-0035 and sets no new default.

**Reasons**
- Parakeet decodes about five times faster than Whisper int8 (RTF 0.098 against 0.485 in German), which is the factor that
  decides push-to-talk latency (section 2).
- The accuracy gap is within the noise of a three-clip sample, so the records give no reason to override the recommendation.
- Parakeet's peak memory was measured at the lower figure in the 2026-12-03 batch (DEC-0019, lowest of the three), so B is
  not clearly better on memory either. The note says the Parakeet memory figure is still unmeasured for the GUI
  (STORY-0320); that stays so.

**What would change it:** the larger set (C) showing a German or English WER gap larger than the sampling noise in favour
of Whisper, or a measured Parakeet peak memory that breaks the owner's limit. Either triggers a new decision, not an edit
to DEC-0035.

---

## 4. Accept the Thorsten voice licence reading

**Status:** open for shipping. DEC-0033 (accepted) already records the voice file's licence as "unknown per file", with a
credit notice before download, and says the download may proceed on that basis. The 2026-12-06 spike then stopped at its
licence criterion 4, which needs permission for offline use in the product.

**What I checked**
- Hugging Face model card for `de_DE-thorsten-medium` (`rhasspy/piper-voices`), opened: "License: CC0" for the dataset,
  finetuned from the `rdh` base model (nl_BE, CC0). The page gives no licence for the `.onnx` file itself. The repository
  tag reads "mit" at repository level only.
- GitHub `thorstenMueller/Thorsten-Voice`, opened: the README states CC0 for the full 44 kHz set ("Obviously again in CC0
  license!"). The other dataset sections state no licence in the text read. A `LICENSE` file is present, linked as CC0-1.0,
  but its wording was not readable.

**Options**
- A. Accept the reading and ship the voice with the DEC-0033 credit notice.
- B. Measurement only now. Shipping waits for the voice file's own licence, or for the owner to accept the unknown-per-file
  reading for shipping.
- C. Drop the Thorsten voice and use the Kokoro German fine-tune (DEC-0014, option B) or no German voice.

**Chosen: B.** The German measurement may run, because it distributes nothing and DEC-0033 already allows the download with
the notice. The product shipment is not decided here.

**Reasons**
- The dataset is CC0, which is the strongest licence in the chain, but the licence of the trained model file is not stated
  by its publisher. Shipping a file with no stated licence is the case criterion 4 excludes.
- DEC-0033 and DEC-0046 already accept measurement-only work on an unresolved licence, so B is the conservative route that
  the records support.
- Option C would discard the one German candidate with a measured spike, and the Kokoro fine-tune has an open provenance
  question (DEC-0014).

**What would change it:** the publisher states a licence for the `.onnx` file, or the owner accepts the unknown-per-file
reading for shipping. Either allows A, with the DEC-0033 notice unchanged. The measurement itself (RTF, peak memory, WAV
format, listening check) is still required before any shipping decision.

**Unverified:** the wording of the CC0-1.0 `LICENSE` file, and the licence of the `.onnx` file. The publisher may state it
elsewhere, for example in the release notes.

---

## 5. English-only read-aloud for the first release

**Status:** settled by DEC-0045 (2026-12-07): read-aloud is enabled only for items whose `language` names English, and German
or unset items are disabled with the message "Read aloud is English only for now". DEC-0045's status is
"accepted-by-default", and it says the owner may revisit it.

**Chosen: keep English only** for the first release. This confirms DEC-0045 and DEC-0014 option C.

**Reasons**
- The German path is blocked on the licence in section 4 and on the eSpeak-ng data in section 9. Read-aloud for German
  cannot ship on this release's evidence.
- Enabling German now would need a German measurement that does not exist.

**What would change it:** a German measurement that passes (section 4), a licence decision for the voice, and an owner
revisit of DEC-0045. Then German read-aloud is a new decision, not an edit to DEC-0045.

---

## 6. Always-listening or push-to-talk only

**Status:** settled in substance by DEC-0040 (push-to-talk state flow, the recording indicator, no audio file) and by the
note's summary, which records push-to-talk as the only capture mode.

**Chosen: option A, push-to-talk only, for the whole first release.** Always-listening (C) and a hands-free toggle (B) are
out of scope.

**Reasons**
- The detector that always-listening needs has not been evaluated (note section 3.4). No evidence on false triggers
  exists.
- Continuous microphone use would need its own consent decision (section 7), which does not exist.
- The push-to-talk flow is implemented and tested in the repository (DEC-0040), so the first release has one capture path.

**What would change it:** a voice-activity detector measured on the reference machine for false triggers and latency, and a
consent decision for continuous capture. Both are a separate story and a new decision.

---

## 7. Consent wording and the GDPR reading

**Status:** the position as written (local only, push-to-talk, no audio file, no speaker identification, OS prompt as the only
consent) matches DEC-0040 and the earlier report. No decision records the consent wording, and the capture code exists.

**What I checked**
- EDPB Guidelines 02/2021 on virtual voice assistants, v2.0 (adopted 7 July 2021). The PDF was not opened: a fetch returned a
  binary that could not be read. Search results and secondary summaries (not the text) state three points:
  - voice-based identification and authentication is biometric processing, subject to Article 9 protection, and the
    summaries link it to explicit consent;
  - keeping voice recordings until a user asks for deletion does not match the storage limitation principle, and
    recordings made by mistake should be erased once detected;
  - anonymisation is a method of deletion, but only if the voice can no longer be identified.
- The paragraph numbers in the note (31, 125 to 132) and the summary's "127 to 132, example 11" were not verified against the text.
- Microsoft Learn (section 8 of this note) states that the OS prompt is not app-level consent.

**Options**
- A. Keep the position as written.
- B. A plus a first-use screen in the app that says audio is processed on the device and is not stored, with an accept
  button.
- C. A or B, plus a standing rule that no remote speech service is added without an explicit opt-in.

**Chosen: B, and C as a standing rule, plus a rule the note proposes: no speaker identification and no voiceprint.**
Design as if GDPR applies to the app's processing, whatever the distribution model.

**Reasons**
- The design already keeps no audio file (DEC-0040), which meets the storage-limitation point the snippets give. It also
  does no identification, so the Article 9 biometric reading is not triggered by design. The rule keeps it that way.
- A first-use screen costs little and shows the learner what happens. It is a notice, not a GDPR lawful basis, and it
  should not be described in the app as the legal basis.
- A conservative design avoids a later rebuild if the owner decides GDPR applies.

**What would change it:** an identification or speaker feature (then Article 9 explicit consent and a data protection
impact assessment, and a new decision), or a legal view that GDPR does not apply to a local-only app. The second would
keep the screen, because it is a plain disclosure.

**Unverified:** whether GDPR applies to the distribution model, the paragraph numbers, and the exact text of the EDPB
guidance. A lawyer or the owner should check the PDF, paragraphs 31 and 125 to 132.

---

## 8. System speech APIs as an optional layer

**Status:** open in the records. DEC-0030 covers the runtime only, and no decision covers system APIs.

**What I checked**
- Microsoft Learn, "Speech recognition in Windows apps" (updated 2026-09-21), opened: `Windows.Media.SpeechRecognition`
  needs MSIX package identity, so unpackaged apps cannot use it. Free dictation and web-search grammars need a network
  connection. List and SRGS constraints run locally. Predefined grammars recognise up to 10 seconds. Offline German
  dictation is not documented on that page.
- Linux: search snippets only. speech-dispatcher is a TTS layer over engines such as espeak-ng. No system STT API was found.

**Options**
- A. sherpa-onnx only (DEC-0030).
- B. Windows closed-answer mode with list constraints, as an optional local layer. Needs MSIX packaging.
- C. Windows dictation as an option. Online.
- D. speech-dispatcher or OS voices as an optional TTS layer.

**Chosen: A.** No spike for B now. C is rejected as a default and is not offered. D is not pursued until a German measurement
exists (section 4 applies to its German voices).

**Reasons**
- The repository's packaging places the sherpa-onnx runtime in a folder under the app home or the models folder
  (DEC-0040, DEC-0041). That suggests an unpackaged app. The records contain no MSIX decision, so B needs a packaging change
  that the owner has not made. This inference is from the folder layout, not from a packaging file.
- C conflicts with the offline position (the note's section 3.6) and with the push-to-talk privacy statement.
- One runtime for both directions is measured (DEC-0030), and a second speech stack would add a dependency and a test
  surface (P10: build versus buy).

**What would change it:** the owner decides on MSIX packaging and asks for a closed-answer mode on Windows. Then B becomes
a spike with its own benchmark on the Windows host. Nothing here changes the Linux path, which has no system STT API found.

**Unverified:** whether offline German dictation exists on Windows, and StudyFrog's packaging state, which is not in the
repository's decisions.

---

## 9. eSpeak-ng data licence and the duplicate DEC-0043

**Resolved 2026-12-21:** the owner decided the eSpeak-ng data is GPL-3.0-or-later (DEC-0126), so the German Piper path is a no-go. The 7 December record is renumbered DEC-0127 and reversed. The 6 December record keeps DEC-0043. The research note's proposal to renumber the 6 December record to DEC-0100 was not taken.

**Status:** two records share the number DEC-0043, both with status `accepted`:
- `DEC-0043-espeak-ng-data-licence-accepted-as-apache.md` (2026-12-07): accepts the data as Apache-2.0, as "the owner's
  reading", and notes that the project's statement names GPL-3.0 or later for the program.
- `DEC-0043-german-piper-spike-blocked-on-espeak-data-licence.md` (2026-12-06): records the spike as blocked on the same
  licence. It is superseded in substance by the 2026-12-07 record.
- DEC-0031 (2026-12-05) says the data's licence is "not stated upstream".

**What I checked:** the 2026-12-06 spike opened the espeak-ng repository. The program is GPL-3.0 or later (COPYING, GitHub
licence API). The `espeak-ng-data` folder has no statement in the README or licence file. The Apache-2.0 and BSD-2-Clause
licences found belong to components, not to the data. I did not re-check the data folder in this session.

**Options**
- A. Record the owner's Apache-2.0 reading as the licence of the data.
- B. Treat the data as GPL-3.0-or-later for compliance, and keep the Apache-2.0 reading as the owner's recorded view.
- C. Keep the data unresolved, and exclude the German path.

**Chosen: B.** The product path's data is treated as GPL-3.0-or-later for licence compliance, and the accepted 2026-12-07
DEC-0043 stays the owner's recorded reading of the data.

**Reasons**
- The stricter licence is the safe one. DEC-0047 already accepts a GPL-3.0 phonemiser on the product German path, so B adds
  no new cost to the product path.
- The owner's reading is already recorded in an accepted decision. Overwriting it would reopen a settled record. A is
  acceptable only as a later reading, if the owner records it that way.
- C would stop the German path that DEC-0015 and DEC-0014 kept open.

**Changes for the coordinator** (not carried out here, because the decisions folder is not edited by research agents):
- Renumber `DEC-0043-german-piper-spike-blocked-on-espeak-data-licence.md` to the next free number. The folder ends at
  DEC-0099, so the next free number is DEC-0100, and that record should name the accepted DEC-0043 as superseding it.
  Renumbering is a coordinator decision because it changes an existing file name.
- Add a note to DEC-0031 that the data's licence reading is now recorded in the accepted DEC-0043 record, and that the
  compliance treatment is GPL-3.0-or-later.

**What would change it:** an upstream statement for `espeak-ng-data` (a licence file in the data folder), which would
replace the reading. The owner's reading then needs its own record.

**Unverified:** the data folder's licence (not re-read here), and the owner's reading itself, which is recorded but was not
checked against the data.

---

## Sources

Opened in this session:
- Hugging Face model card, `rhasspy/piper-voices`, `de/de_DE/thorsten/medium/MODEL_CARD`:
  https://huggingface.co/rhasspy/piper-voices/blob/main/de/de_DE/thorsten/medium/MODEL_CARD
- GitHub, `thorstenMueller/Thorsten-Voice`: https://github.com/thorstenMueller/Thorsten-Voice
- Microsoft Learn, "Speech recognition in Windows apps" (opened in the earlier note; not re-read here):
  https://learn.microsoft.com/en-us/windows/apps/develop/input/speech-recognition

Search results only (not opened, not relied on for any fact not flagged as unverified):
- EDPB Guidelines 02/2021 on virtual voice assistants, v2.0:
  https://www.edpb.europa.eu/system/files/2021-07/edpb_guidelines_202102_on_vva_v2.0_adopted_en.pdf

Repository and machine (read in this session): `docs/decisions/` (DEC-0009 to DEC-0099 as listed), `docs/adr/0014`,
`docs/adr/0016`, `docs/benchmarks/*/results.md`, `docs/guides/BENCHMARKING.md`, `docs/planning/issues/epics/EPIC-083*.md`,
`docs/agents/FORUM.md` (AGT-217 entry), `lscpu` output on this host.
