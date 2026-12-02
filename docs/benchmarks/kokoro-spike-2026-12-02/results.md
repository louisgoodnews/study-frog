# Speech spike: German Kokoro voice (STORY-0270, EPIC-083 follow-up 3)

Date: 2026-12-02. Outcome: **blocked. No German voice exists in the official Kokoro release, so no voice was chosen,
downloaded or run. No real-time factor was measured.** The owner decides how to proceed (see "Owner question").
Folder name: the brief asked for `kokoro-spike-2026-12-02/`; STORY-0270 names `speech-spike-<date>-kokoro/`. This note
keeps the brief's name.

## 1. Official Kokoro release: languages and voices

Source: https://huggingface.co/hexgrad/Kokoro-82M (model card, `README.md`) and its `VOICES.md`
(https://huggingface.co/hexgrad/Kokoro-82M/blob/main/VOICES.md). Copies outside git in
`~/.cache/studyfrog-speech-spike/kokoro/research/`.

- Release v1.0 (published 2025 Jan 27), "Langs & Voices: 8 & 54". The eight languages in `VOICES.md` are American English,
  British English, Japanese, Mandarin Chinese, Spanish, French, Hindi, Italian and Brazilian Portuguese.
  **German is not among them.** `VOICES.md` has no German section, and a case-insensitive search for "german" finds nothing.
- The sherpa-onnx TTS release `tts-models` carries the Kokoro archives `kokoro-en-v0_19`, `kokoro-int8-en-v0_19`,
  `kokoro-multi-lang-v1_0`, `kokoro-int8-multi-lang-v1_0`, `kokoro-multi-lang-v1_1` and `kokoro-int8-multi-lang-v1_1`
  (listed with `gh api repos/k2-fsa/sherpa-onnx/releases/tags/tts-models`). The multi-lang archives follow the upstream
  language list above; no German voice is named in their file names. `kokoro-multi-lang-v1_1.tar.bz2` (364,855,331 bytes)
  was not downloaded, so its contents are not verified here.
- Therefore criterion 1 ("one named Kokoro voice that the official release provides") **cannot be met**. No voice id is recorded.

## 2. Licence of the official model (recorded as found)

- Model card metadata: `license: apache-2.0` (`README.md`, front matter). The model card's "Training Details" states
  training on permissive and non-copyrighted audio only, and "No synthetic audio from open TTS models or custom voice clones".
- Upstream code licence: https://raw.githubusercontent.com/hexgrad/kokoro/main/LICENSE (Apache License, Version 2.0).
  Saved as `LICENSE-github-kokoro.txt`, 11,357 bytes, SHA-256 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`.
- The model repository's `LICENSE` file on Hugging Face returns "Entry not found" (HTTP 404). The licence is therefore taken
  from the model card metadata and the GitHub LICENSE, not from a file in the model repository.
- Model SHA-256 as stated on the model card (release v1.0): `496dba118d1a58f5f3db2efc88dbdc216e0483fc89fe6e47ee1f2c53f18ad1e4`.
  The model file itself was **not downloaded**, so this is a stated value, not one computed here.
- Files fetched and hashed (SHA-256 of the copies on disk):
  - `README.md` `91dcabced89db6f109b8786642f50402d3ee87450e8189589b6f85520e7f4d78` (6,348 bytes)
  - `VOICES.md` `ec7e4941ad7e194af61e3455928528a9ff5360c7c505e412efab27d6a69ea106` (7,625 bytes)
  - `config.json` `5abb01e2403b072bf03d04fde160443e209d7a0dad49a423be15196b9b43c17f` (2,351 bytes)

## 3. Community German fine-tunes (found, not chosen, not downloaded)

These are not part of the official release. They were found by a Hugging Face search for "kokoro german" and are listed
so the owner can see the candidates.

- `kikiri-tts/kikiri-german-martin` (single speaker, "Martin Harbecke (synthetic)", fine-tuned from the base below).
  Model card: https://huggingface.co/kikiri-tts/kikiri-german-martin. Licence field `apache-2.0`; the card's "License"
  section says "Apache 2.0". SHA-256 of the card copy `948056687d8367dd8c1f32e6ce29de8e8aa041b83a95d79f333c0804e85d4b33`.
- `kikiri-tts/kikiri-german-base-51speakers-synthetic` (stage 1 base, 51 synthetic speakers, 24 kHz). Model card:
  https://huggingface.co/kikiri-tts/kikiri-german-base-51speakers-synthetic. Licence field `apache-2.0`; "License: Apache 2.0".
  Card copy SHA-256 `5ee26b707f44108b3a739007dfb233f64da57556379ef73683525a5c45d1527d`.
- Other German Kokoro uploads with an `apache-2.0` tag (not inspected): `cryptomilk/kokoro-german-kerstin`,
  `Godelaune/Kokoro-82M-ONNX-German-Martin`, `crane-local-ai/Kokoro-82M-v1.0-German-ONNX`, `soniqo/Kokoro-82M-German-Victoria-ONNX`.

Open licence points for the owner, recorded as found and not decided here:
- The base model's training data is "synthetic, TTS-generated" (30,800 samples). The official card's data rule excludes
  "synthetic audio from open TTS models or custom voice clones". Which TTS produced the synthetic data is not stated in the card.
- The Martin voice is a named real person's voice, here labelled "synthetic". Whether a voice of that name may be used
  in a product is a question for the owner, not for the spike.
- Each card's licence line is a claim by the uploader, not a checked upstream licence for the training data.

## 4. Real-time factor, peak memory, WAV files, listening check

**Not measured.** Each depends on a German voice, and none has been chosen. No model file was downloaded and no sentence was
synthesised, so there are no runs, no load values, no peak RSS, no WAV files and no listening result. The fixed German
text was not written, because no voice was chosen to speak it.

## 5. Runtime

- sherpa-onnx: the release used for the speech spikes is v2.0.3 (`docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`),
  and the latest release tag reported by GitHub on 2026-12-02 is also v2.0.3.
- The Kokoro run was **not attempted**, so it is not known whether Kokoro runs on v2.0.3. No no-go is recorded on the runtime
  basis; the no-go here rests on criterion 1 (no official German voice).

## 6. Time to first audio

Not measured, and not claimed. The read-aloud budget is left to its feature story (EPIC-083 follow-up 6).

## 7. Owner question (the story's rule for an unclear or blocking licence or voice)

1. Does the owner accept a community German fine-tune (for example `kikiri-tts/kikiri-german-martin`) as the German voice
   instead of an official one? If so, its training-data provenance and the Martin voice's use must be decided first.
2. Or is speech output to stay on the official Kokoro languages (no German), or on another model?

Until the owner answers, EPIC-083 follow-up 3 has no measured speech output and STORY-0271 (the ADR) has no Kokoro figure.

## Go or no-go

**No-go for German read-aloud with Kokoro on the official release** (no German voice exists there). The community
fine-tunes are not decided; they go to the owner with the points in section 3.

## Criteria (STORY-0270)

| # | Criterion | Status |
|---|---|---|
| 1 | Named official voice, ids, hashes, licences with URLs | Not met: no official German voice. Licences of the official model and the community candidates recorded (sections 2, 3). |
| 2 | Licence permits offline local use, or no-go to owner | Not decided: no voice chosen. Owner question raised (section 7). Official model's Apache-2.0 is recorded; the German candidates' training-data provenance is unclear. |
| 3 | Median RTF over 5 quiet-batch runs with load | Not met: not measured. |
| 4 | Peak RSS per run in KiB | Not met: not measured. |
| 5 | WAV outside git, with sample rate, channels, duration | Not met: no WAV generated. |
| 6 | Owner listening check, pass or fail per sentence | Not met: no audio. |
| 7 | Same sherpa-onnx release, or no-go written | Partly: release v2.0.3 identified; Kokoro not run on it. |
| 8 | Time to first audio not claimed, and stated as not measured | Met (section 6). |
