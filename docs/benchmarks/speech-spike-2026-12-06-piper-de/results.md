# German Piper voice spike (STORY-0270, DEC-0043)

Date: 2026-12-06. Result: **blocked, not a go.** The eSpeak-ng data licence is unstated, and the story's gate
(criterion 2) treats an unclear licence as a no-go for the owner to decide. No German voice file was downloaded.
No speed, memory or listening figure exists yet, because none of the voice was run.

## 1. Voice (measured from primary sources, no model file downloaded)

- Voice id: **de_DE-thorsten-medium** (German, one speaker, medium quality, 22,050 Hz). Chosen because DEC-0033 already
  researched it as the German Piper voice; no other de_DE voice was compared in this spike.
- Source: `rhasspy/piper-voices`, path `de/de_DE/thorsten/medium/`, repository revision
  `a6a610ca99eea18a5730d7db5b46ad129b80d5ac` (Hugging Face API, 2026-12-06).
  https://huggingface.co/rhasspy/piper-voices/tree/main/de/de_DE/thorsten/medium

| File | Bytes | SHA-256 | Source of the digest |
|---|---|---|---|
| `de_DE-thorsten-medium.onnx` | 63,221,984 | `fd270eb3d1ebf91d763f8a0f949b1b1bebdfefaea18c3aaf8577dd34536e064f` | Hugging Face LFS record (not downloaded) |
| `de_DE-thorsten-medium.onnx.json` | 6,455 | `e5bb7410dcbbcc0be6f4544f6bc66612b315ab5cb3099ec44bb46d860bc7cca9` | computed from the file; git blob `b1cb33f3c82ff46c225e760037988d4133f3bfda` matches the tree API |
| `MODEL_CARD` | 427 | `c638118fb06eb07d59e60270097c250cf2de81a037320a8a6306fec652ad13b0` | computed from the file |

- Model card (read 2026-12-06): dataset Thorsten-Voice, `License: CC0`; training finetuned from the rdh base model
  (nl_BE, CC0); requires Piper 1.5 or higher.
- Licence of the voice data, as found: the model card states CC0 for the dataset; the repository is MIT; the file itself
  has no stated licence. DEC-0033 records it as **unknown per file**. Permission for offline local use in the product is
  therefore **not established**, which is a no-go under criterion 4 until the owner decides.
  Sources: https://github.com/thorstenMueller/Thorsten-Voice (dataset, CC0-1.0),
  https://huggingface.co/rhasspy/piper-voices (repository, MIT).

## 2. eSpeak-ng data licence (checked before any voice download)

- The eSpeak NG program: **GPL-3.0 or later**, `COPYING` and README "License Information"
  (https://github.com/espeak-ng/espeak-ng/blob/master/COPYING, GitHub licence API `GPL-3.0`).
- The `espeak-ng-data` folder: **no primary statement** in the repository README or licence file. The licence is unknown.
  DEC-0031 records the same. Piper needs this data for phonemes.
- Gate: criterion 2 says an unclear licence is a no-go and goes to the owner. The spike does not decide it.

## 3. Runtime

- sherpa-onnx v2.0.3, the same release as the app's Windows runtime. Release asset
  `sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2`, 27,162,680 bytes, SHA-256
  `dd1eea0b1f88733aefebd8397412b7f17d00fa1d44140f4c69d11f060c0156d5` (GitHub release API digest, 2026-12-06).
- The Piper voice was **not run** on this runtime, so whether it loads is unknown.
- Piper engine: not linked. `cargo tree -p studyfrog-app` shows no Piper crate.

## 4. Code

- `crates/studyfrog-net/src/piper_plan.rs`: the download plan for the two files above, with the DEC-0033 credit notice.
  `german_piper_offers(false)` returns nothing, so the voice is not offered until the notice is shown. It is not in
  `speech_offers()`. Tests: `crates/studyfrog-net/tests/piper_plan.rs` (5 tests, pass).
- The plan does not include `espeak-ng-data`. Running the voice needs it, and DEC-0031 says it is a separate download.

## 5. Measurements not taken

- Real-time factor, median of 5 runs, with the 1-minute load: **not measured.** The German text is fixed below but was
  not run, because the voice was not downloaded.
- Peak resident memory: **not measured.**
- WAV output (sample rate, channels, duration): **not produced.**
- Listening check by the owner: **not done.** No pass or fail is recorded.
- Time to first audio: **not measured and not claimed.** The read-aloud budget belongs to STORY-0272.

## 6. Fixed German text (for the later run)

1. Die Bibliothek liegt am Ende der langen Straße neben dem alten Rathaus. (12 words)
2. Am Morgen trinkt Lena einen Kaffee und liest die Zeitung am Fenster. (12 words)
3. Der Zug nach Hamburg hat wegen einer Baustelle zwanzig Minuten Verspätung. (11 words)
4. Bitte schreiben Sie Ihre Antwort in ganzen Sätzen und prüfen Sie den Text noch einmal. (15 words)
5. Im Winter wird es in den Bergen früh dunkel, und die Straßen sind oft glatt. (15 words)

## 7. What remains (owner decisions and later work)

1. Owner decision on the eSpeak-ng data licence (unknown; DEC-0031). Without it the German path stays a no-go.
2. Owner decision on the voice's offline-use licence (unknown per file; DEC-0033).
3. If both clear: download the voice in the quiet batch, run the five sentences on the sherpa-onnx v2.0.3 runtime with
   `espeak-ng-data` supplied, record RTF, peak RSS and WAV format, and have the owner listen to each sentence.
