# Attributions and third-party components

StudyFrog ships or links the components below. Each entry names the licence and any notice or attribution duty.
Entries marked **unknown** are not yet verified from a primary source and must be resolved before a release that ships
the component.

## Speech

| Component | Used for | Licence | Attribution or notice duty | Source |
|---|---|---|---|---|
| sherpa-onnx (runtime, v2.0.3 Windows x64 `MD-Release` archive, about 25.9 MB download as shown by GitHub, rounded; 27,162,680 bytes, extracted 80,342,310 bytes measured on Windows 2026-12-06) | speech-to-text, English and German speech output | Apache License 2.0 | Apache notice | https://github.com/k2-fsa/sherpa-onnx/blob/master/LICENSE |
| NVIDIA Parakeet TDT 0.6B v3 (int8, sherpa export) | speech-to-text | CC-BY-4.0 | Attribute NVIDIA | https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3 |
| OpenAI Whisper small (sherpa export) | speech-to-text | Code: MIT. Weights: Apache-2.0 on the model card (OpenAI's own statement is **unknown**) | MIT notice for the code | https://github.com/openai/whisper/blob/main/LICENSE |
| Kokoro-82M v1.0 (voice af_heart) | English read-aloud | Apache License 2.0 | Apache notice | https://huggingface.co/hexgrad/Kokoro-82M |
| Piper voice de_DE-thorsten-medium | German read-aloud | Per-file licence **unknown**. Repository published under MIT; training data (Thorsten-Voice) is CC0-1.0 (DEC-0033) | Not shipped. Downloaded at first-start setup from upstream. Before the download the app shows a credit to Thorsten Müller (Thorsten-Voice, CC0-1.0) and to Piper (rhasspy, MIT) (DEC-0030, DEC-0032, DEC-0033) | https://huggingface.co/rhasspy/piper-voices |
| eSpeak-ng (program) | phonemes for Kokoro and Piper | GPL-3.0 or later | GPL source-offer duty if distributed | https://github.com/espeak-ng/espeak-ng/blob/master/COPYING |
| eSpeak-ng data (espeak-ng-data) | phonemes for Kokoro and Piper | **unknown** (no primary statement found; the program is GPL-3.0 or later) | Not shipped. Downloaded on first use from upstream, with its licence shown to the user (DEC-0031) | https://github.com/espeak-ng/espeak-ng |

## Language, search and other components

| Component | Used for | Licence | Source |
|---|---|---|---|
| candle | semantic answer comparison | see the candle crate licence (not yet recorded here) | https://github.com/huggingface/candle |
| MiniLM (all-MiniLM-L6-v2) | semantic answer comparison model | see the model card (not yet recorded here) | https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2 |
| Rust crates | the rest of the application | see each crate's licence in Cargo.lock | https://crates.io |

## Not shipped

- The FLEURS clips used in the speech benchmarks (CC-BY-4.0) are test data and are not part of the application.

## Open items

- eSpeak-ng data licence (the download and licence screen must show it until a primary statement exists).
- OpenAI statement on the Whisper weights licence.
- Piper voice per-file licence: unknown from primary sources (DEC-0033). Only the upstream maintainer can settle it.
- Licences for candle and MiniLM.

## Fonts

| Component | Used for | Licence | Attribution or notice duty | Source |
|---|---|---|---|---|
| Noto Sans Regular, unhinted (NotoSans-v2.015, `assets/fonts/NotoSans-Regular.ttf`, 431,364 bytes) | fallback font for the letters egui's own fonts lack, such as Vietnamese (DEC-0082) | SIL Open Font License 1.1 (Copyright 2022 The Noto Project Authors; licence text in `assets/fonts/OFL-NotoSans.txt`) | Keep the copyright and licence notice with the font | https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSans-v2.015 |
