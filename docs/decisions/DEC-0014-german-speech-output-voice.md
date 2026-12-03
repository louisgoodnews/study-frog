# DEC-0014: German speech output voice

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0270, EPIC-083
- **ADR:** none

## Context
STORY-0270 (spike: German Kokoro voice, EPIC-083 follow-up 3) is `blocked`. The official Kokoro v1.0 release has no
German voice (`docs/benchmarks/kokoro-spike-2026-12-02/results.md`, sections 1 and 7). Read-aloud (EPIC-083 follow-up 6)
needs a voice for German and for English, the owner's two languages. Community German fine-tunes of Kokoro exist, but their
training-data provenance is an owner question that the spike did not decide.

This proposal sets out the options. It does not choose a voice, download a model or change an issue file.

Verification key used below:
- **[V]** verified in this session by fetching the cited URL.
- **[S]** seen only in a search snippet or a third-party page; not opened.
- **[U]** unverified; stated from memory or from an earlier note, and must be checked before any decision relies on it.

## Options

### Option A: community German fine-tune of Kokoro (`kikiri-tts/kikiri-german-martin`)
- **Licence.** The model card's licence field reads `apache-2.0` and its License section reads "Apache 2.0"
  (https://huggingface.co/kikiri-tts/kikiri-german-martin) [V]. The base model's card says the same
  (https://huggingface.co/kikiri-tts/kikiri-german-base-51speakers-synthetic) [V]. These are uploader claims. No licence
  file was checked in the model repository, and the uploader has no verified rights chain [U].
  The official Kokoro licence is Apache-2.0: the upstream code LICENSE at https://github.com/hexgrad/kokoro/blob/main/LICENSE
  (Apache License, Version 2.0) was opened [V]; the model card field `apache-2.0` at https://huggingface.co/hexgrad/Kokoro-82M
  was opened [V]. The model repository's own LICENSE file returned 404 in the spike [U for this session].
- **Data provenance.** The base model was trained on "~30,800 samples (synthetic, TTS-generated)" and the card says
  "Trained entirely on synthetic (TTS-generated) audio" [V]. The card does not name the TTS system that produced it [V].
  The official Kokoro card excludes "synthetic audio from open TTS models or custom voice clones" from its training data
  (spike results, section 2) [U for this session]. The German voice is labelled "Martin Harbecke (synthetic)" and the
  card says it was "fine-tuned on the Martin Harbecke voice" [V]. The card does not say whether the training audio is a
  real recording of that person [V]. Using a named real person's voice in a product is an owner question [U as a legal point].
- **Offline use.** Local ONNX weights are plausible for an offline app [U]. The runtime path is not verified: the sherpa-onnx
  Kokoro archives on the 2026-12 `tts-models` release are English and Chinese (`kokoro-multi-lang-v1_0`, `kokoro-multi-lang-v1_1`,
  `kokoro-en-v0_19`) [V, sherpa TTS model page], so loading a German Kokoro fine-tune would need a custom model path [U].
  Phonemisation for German in the fine-tune is misaki (per its card) [V], not espeak-ng [V].
- **Cost.** Model size, real-time factor and peak memory: not measured [U]. No file was downloaded. Several other German
  Kokoro uploads exist (`cryptomilk/kokoro-german-kerstin`, `Godelaune/Kokoro-82M-ONNX-German-Martin`,
  `crane-local-ai/Kokoro-82M-v1.0-German-ONNX`, `soniqo/Kokoro-82M-German-Victoria-ONNX`) and were not inspected [U].

### Option B: a different open TTS model with German: Piper voices through sherpa-onnx
- **Voices.** The rhasspy/piper-voices repository has de_DE voices `eva_k`, `karlsson`, `kerstin`, `mls`, `pavoque`,
  `ramona`, `thorsten`, `thorsten_emotional` [V, https://huggingface.co/rhasspy/piper-voices/tree/main/de/de_DE].
  Quality levels per voice were not read [U].
- **Licence of the voice data.** The Thorsten model card's dataset licence reads `CC0`, with the source
  https://github.com/thorstenMueller/Thorsten-Voice [V, https://huggingface.co/rhasspy/piper-voices/blob/main/de/de_DE/thorsten/medium/MODEL_CARD].
  Licences of the other German voices were not checked [U]. The repository's declared licence is `mit`
  (https://huggingface.co/rhasspy/piper-voices) [V]; that label covers the repository, not each voice's data.
- **Licence of the engine.** The Piper engine is GPL-3.0: https://github.com/OHF-Voice/piper1-gpl reads "GPL-3.0 license" [V].
  The page says the project is looking for maintainers [V]. The older rhasspy/piper repository was not readable in this
  session (HTTP 503), so its archived status is taken from the STORY-0270 note [U]. Linking the GPL engine into the app
  would be a GPL obligation; running the Piper ONNX voices through sherpa-onnx avoids linking the engine, but this needs
  an owner or lawyer review [U].
- **Runtime licence.** sherpa-onnx is Apache-2.0: https://github.com/k2-fsa/sherpa-onnx (LICENSE text is Apache License,
  Version 2.0) [V]. The sherpa-onnx Piper page lists the English example `en_US-amy-low` [V]. A German Piper archive exists:
  `vits-piper-de_DE-kerstin-low` at https://k2-fsa.github.io/sherpa/onnx/tts/all/German/vits-piper-de_DE-kerstin-low.html
  [S, search snippet only]. Other German Piper archives appear as packaged builds (thorsten medium and high, karlsson low,
  mls medium, pavoque low, ramona low) [S]. The archive names follow the pattern `vits-piper-de_DE-<voice>-<quality>` [S, inferred].
- **espeak-ng.** Piper phonemises with espeak-ng, which carries GPL-3.0 data [U, from memory, not opened]. A sherpa-onnx Piper
  archive would ship `espeak-ng-data` [U]. This must be checked, because it may make the German path GPL-encumbered even when
  the engine is not linked.
- **Offline use.** Local VITS ONNX files and a local espeak-ng data folder [U]. The sherpa Piper page shows offline C and
  Python examples [S].
- **Cost.** Thorsten medium is described as about 63 MB ONNX and 15M parameters by a third-party re-host [S, unverified].
  Real-time factor and peak memory: not measured [U].

### Option C: ship English-only read-aloud now and add German later
- **Licence.** English read-aloud uses the official Kokoro v1.0 model, Apache-2.0 [V for the model card field and the
  upstream code LICENSE; the model-repository LICENSE file itself was not verified this session]. The English voices are
  listed in https://huggingface.co/hexgrad/Kokoro-82M/blob/main/VOICES.md [V in the spike, section 1].
- **Data provenance.** The official card states "permissive and non-copyrighted audio only" [V, spike section 2].
- **Offline use.** Same runtime as the spike (sherpa-onnx v2.0.3 release) [V, spike section 5]; the English Kokoro run was
  not measured on the reference machine [U].
- **Cost.** No German work. Smallest scope. German read-aloud waits for Option A or B to be decided.

### Option D: no speech output for German
- **Licence.** Not applicable.
- **Data provenance.** Not applicable.
- **Offline use.** Not applicable.
- **Cost.** Lowest build cost. Leaves a gap for a German-speaking learner. Does not meet the owner's German requirement
  for read-aloud.

## Decision
**Accepted 2026-12-02 as recommended in this record: English-only read-aloud now; a German Piper spike later, after the eSpeak data licence is checked.

**Recommendation (for the owner to accept or reject): Option C now, with Option B as the German follow-up spike.**
Reasons:
1. The official Kokoro English path is the one licence chain with a verified upstream code licence and a verified model card
   field (Apache-2.0). It meets the English half of read-aloud without an open provenance question [V].
2. Option A's licence is only an uploader's claim, its base data is synthetic from an unnamed TTS system, and the voice
   is tied to a named person. These are open questions the owner must answer before any use [V]. Until they are answered,
   Option A should not be adopted, even though its licence field reads Apache-2.0.
3. Option B has the cleaner data chain on the one voice checked (Thorsten data CC0) and an Apache-2.0 runtime [V]. It is not
   yet cleared: the GPL engine must not be linked, and the espeak-ng data licence is unverified [U]. A short spike, with the
   espeak-ng licence checked first, can settle it. This spike does not download models now.
4. Option D is the fallback if the owner rejects both German candidates.

This proposal does not choose a product voice. Choosing a product voice is an owner decision (STORY-0270 description).

## Consequences
- **STORY-0270.** Stays `blocked` until the owner decides. Its first acceptance criterion needs one named Kokoro voice,
  which the official release cannot provide. If the owner picks Option C plus B, the story's scope changes and its
  criteria need rewriting by the owner. This document does not edit the story.
- **EPIC-083 follow-up 3.** Its German speech output goes to a new spike for a Piper German voice through sherpa-onnx
  (Option B), if the owner accepts it. The new spike needs a story; none exists yet.
- **EPIC-083 follow-up 6 (read-aloud).** Can start English-only if the owner accepts Option C. Its budget still waits for a
  measured English Kokoro figure.
- **STORY-0271 (ADR: speech runtime).** Would gain a speech-output candidate. The ADR currently names only the speech-to-text
  runtime (DEC-0009) and waits for STORY-0270; it would need the Kokoro figure or an explicit no-measure note.
- **Licence records.** The GPL-3.0 engine and the espeak-ng data question must be written into the ADR if Option B is taken.
- **Numbering.** DEC-0013 exists on the branch `research/dec-0013-speech-clips` but is not on `main`. Check the number
  against the decisions log at merge time.
- **Verification debt.** Items marked [U] or [S] must be verified before the decision is accepted: the model-repository
  LICENSE of Kokoro, the German Piper voice licences beyond Thorsten, the espeak-ng licence, the archive names on the
  sherpa-onnx release, and the rhasspy/piper archived status.
