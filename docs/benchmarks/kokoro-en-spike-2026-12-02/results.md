# Read-aloud spike: Kokoro v1.0 English voice through sherpa-onnx (STORY-0272, EPIC-083)

Date: 2026-12-02. Scope: the English voice, the runtime, the real-time factor and the peak memory. The app
read-aloud feature is not built in this story; criteria 2 and 4 to 7 stay open (see Criteria).

## 1. Voice, model and runtime

- Voice: **af_heart** (American English), speaker id **3** in the sherpa-onnx v1.0 speaker table (`--sid=3`).
- Model: **Kokoro-82M v1.0** (official `hexgrad/Kokoro-82M`, model card field `license: apache-2.0`,
  https://huggingface.co/hexgrad/Kokoro-82M). The files used are the sherpa-onnx export of that model, not the official
  `kokoro-v1_0.pth` bytes; the official file's Hugging Face LFS SHA-256 is recorded for reference:
  `496dba118d1a58f5f3db2efc88dbdc216e0483fc89fe6e47ee1f2c53f18ad1e4` (`kokoro-v1_0.pth`, 327,212,226 bytes, not downloaded here).
- Runtime: **sherpa-onnx v2.0.3**, `sherpa-onnx-offline-tts` from the official release
  (`sherpa-onnx-v2.0.3-linux-x64-shared.tar.bz2`, the same release as the Whisper spike). Kokoro archive:
  https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_0.tar.bz2 (349,886,476 bytes).
- Files, outside git in `~/.cache/studyfrog-speech-spike/kokoro-en/archive/kokoro-multi-lang-v1_0/`:
  - `kokoro-multi-lang-v1_0.tar.bz2` SHA-256 `60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4`
  - `model.onnx` SHA-256 `b40f62b166ac8164b0627ef48a0b358eda0985e272fb03ef5252e7206305da11` (325,560,556 bytes)
  - `voices.bin` SHA-256 `1c5a5b983d3d50d8586d437a51f3faa2da7919ce76a013c081e65671a3447c29` (28,200,960 bytes)
  - `tokens.txt` SHA-256 `6ebb6bb288f20f3ae8d004d3c2ca27697da27c037d75e81a60e2a6a663f95425` (114 lines)
  - `lexicon-us-en.txt` SHA-256 `7daaab53a181be9885b853a8582bf1838186317e5dadacbcef9c426d6fa0da14`
  - `LICENSE` (archive copy) SHA-256 `cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30`, Apache License 2.0 text.
- Licence, as read:
  - Model repository `hexgrad/Kokoro-82M`: `LICENSE` file URL https://huggingface.co/hexgrad/Kokoro-82M/resolve/main/LICENSE
    returns **HTTP 404**, and the repository file tree has no LICENSE file. The licence is taken from the model card
    metadata field `apache-2.0`.
  - Upstream code, https://github.com/hexgrad/kokoro/blob/main/LICENSE: Apache License 2.0 (read in the 2026-12-02 Kokoro
    spike, `LICENSE-github-kokoro.txt`, SHA-256 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4`).
- Phonemes: the v2.0.x tokenizer uses the lexicon files. The CLI ignores `--kokoro-lang` and espeak-ng is not used.
- Output: 24,000 Hz, mono, 16-bit WAV per run, written to `~/.cache/studyfrog-speech-spike/kokoro-en/wav/` (outside git).

## 2. Fixed English text (5 sentences, 12 to 15 words each)

Stored in `sentences.txt` in this folder. Each word is in `lexicon-us-en.txt`; the run's OOV count is 0 on every run.

1. The museum is open early each day so guests can see the main hall first. (15 words)
2. Please remember to bring your reading glasses to the meeting on Thursday. (12 words)
3. A short walk along the river leads from the old bridge to the park. (14 words)
4. Our team finished the quarterly report early, and the numbers look very promising. (13 words)
5. Water boils at one hundred Celsius at sea level under normal pressure. (12 words)

## 3. Real-time factor and peak memory (5 runs, each a fresh process, 5 sentences, 19.36 s of audio)

Method: `kokoro_en_bench.py` (`tools/speech-spike/`). Before each run the 1-minute load and the busy-process count are read;
above 2.0 the driver waits in 10 s steps (`quiet_batch.wait_quiet`). RTF = CLI processing seconds / audio seconds.
Peak RSS = `ru_maxrss` of the child (`wait4`). Per-run files: `runs/run<i>.txt`; the log is `runs/log.txt`.

| Run | 1-min load before | Busy >10% before | Quiet wait | RTF | Peak RSS (KiB) | OOV skipped |
|---|---|---|---|---|---|---|
| 1 | 1.98 | 5 | 0 s | 0.6610 | 610,604 | 0 |
| 2 | 1.98 | 4 | 70 s | 0.7990 | 610,780 | 0 |
| 3 | 1.95 | 3 | 40 s | 0.5250 | 611,860 | 0 |
| 4 | 1.95 | 3 | 20 s | 0.5180 | 611,808 | 0 |
| 5 | 1.99 | 4 | 10 s | 0.8250 | 611,628 | 0 |

- **RTF median 0.661, range 0.518 to 0.825** (5 runs). Every run started at a 1-minute load of 2.0 or less (1.95 to 1.99).
- **Peak RSS** 610,604 to 611,860 KiB (about 611 MB) across the runs.
- **Read-aloud budget (proposal only, set by the owner):** a 10-second card answer at the median RTF takes about 6.6 seconds
  of processing; at the slowest run (0.825) about 8.3 seconds. The budget is not set here.

## 4. Machine state (as found, not changed)

Intel Core i5-10210U, kernel 7.3.5-arch1-1. **8 logical CPUs, SMT on**, governor `powersave`, turbo enabled
(`intel_pstate/no_turbo` = 0). This differs from the 2026-12-01 Whisper spike (4 logical CPUs, SMT off, governor
`performance`, turbo disabled). The owner's settings were left as they were. Load at the start of this session was about 2.8.

## 5. OOV finding (for the feature)

`lexicon-us-en.txt` has base forms only. Inflected words are skipped with `OOV word skipped` and are not spoken. In a trial
sentence, `opens`, `weekends` and `visitors` were skipped. In the candidate sentences, `weekends`, `minutes`, `results` and
`degrees` were also missing. The benchmark sentences were chosen so that no word is missing. Card text in the app will drop
words unless its inflections are handled before synthesis; this is an open question for the feature story.

## 6. Listening check

No listening check has been made. The WAV files exist (outside git), but the owner has not listened to them. Recorded as open.

## Criteria (STORY-0272)

| # | Criterion | Status |
|---|---|---|
| 1 | Named voice, model version, source URL, SHA-256 of each file, licence URL read | Open: the files are the sherpa-onnx export; the official `.pth` hash is recorded but not verified against a downloaded file; the model repository has no LICENSE file (404), and the licence is taken from the model card field. |
| 2 | Card text read aloud through sherpa-onnx | Open: the in-app read-aloud is not built. Synthesis through the sherpa-onnx CLI is shown in section 3. |
| 3 | RTF median over 5 runs, five 10 to 15 word sentences in the file, range, loads, loads at most 2.0 | **Met**: median 0.661, range 0.518 to 0.825, loads 1.95 to 1.99 (section 3). The budget is proposed in section 3 and set only by the owner. |
| 4 | Stop control ends output; no further audio queued | Open: no app code. |
| 5 | No network call during read-aloud with default settings | Open: no app code. |
| 6 | No-model state: text shown, control disabled, no error dialog | Open: no app code. |
| 7 | No audio file written to vault or git; output directory empty after a read | Open: no app code. |
