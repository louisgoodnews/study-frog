# Voice handling with local models: research report and strategy for StudyFrog

Date: 2026-11-29; measurements added 2026-12-01. Status: draft. Epic: EPIC-083. Scope: local speech-to-text (speech comprehension, learner
speech in) and text-to-speech (speech emission, read-aloud) models, and where they could fit StudyFrog's
local-first, offline design. Measured on the reference machine: Whisper small on two runtimes (STORY-0262, section 3.2).
Every other speed, memory and accuracy figure below is either sourced or marked as unmeasured.

## 1. Provenance and limits (read first)

- Model licences, sizes, languages and WER figures come from the model cards and project pages listed in section 12.
  Where a figure comes from a community card or a search snippet, it is labelled as such.
- **Measured on the reference machine, for Whisper small only:** real-time factor (RTF), peak RSS and WER on candle and
  on sherpa-onnx (STORY-0262, section 3.2). Each figure carries its load and its machine state. **Not measured:** every other
  model in section 3 and 4 (Whisper turbo, Parakeet, Vosk, Moonshine, Kokoro, Piper), any quantised weights, and any
  first-token or streaming latency. Their speed and memory claims stay unmeasured, and vendor and community speed claims are
  not used as evidence.
- **Machine state of the measurements.** The 2026-11-30 candle runs were on the reference machine with 8 logical CPUs,
  SMT on, governor `powersave`, turbo on, and load 6 to 36. The 2026-12-01 quiet batch was on the same CPU with **SMT off
  (4 logical CPUs), governor `performance`, turbo disabled**, and a 1-minute load of 1.70 to 1.99 before each run. That
  differs from the reference-machine hygiene in `docs/contributing/BENCHMARKING.md`, so the figures are for this
  machine in that state, not for an idle, owner-tuned one.
- The **reference machine** is named in ADR 0014 and `docs/benchmarks/reference-1.0.0/machine.txt`: Intel Core
  i5-10210U at 1.60 GHz, 4 cores with SMT, 8 logical CPUs, Linux. It is a laptop-class part, which is the
  "8-core laptop-class" target of the brief. Its benchmark hygiene is documented as not met
  (`docs/contributing/BENCHMARKING.md`), so any future figure needs that caveat too.
- **Target languages are not settled.** EPIC-083 lists this as an open question. This report assumes German first
  and English second. The assumption rests on the project's own content: the learning vaults and test fixtures are
  largely German. Treat it as a working assumption until the owner confirms it.

## 2. What StudyFrog already runs locally

| Area | What exists | Where |
|---|---|---|
| Semantic answer comparison | MiniLM-class BERT sentence embedder run by **candle** on the CPU, loaded from a user-provided directory; nothing bundled (ADR 0004). Pivot 0.7. | `crates/studyfrog-candle/src/minilm.rs`, `crates/studyfrog-slm` |
| Offline lexical comparison | Pure Rust, about 20 µs per comparison, deterministic. | `crates/studyfrog-slm/src/lexical.rs`, `docs/specs/scoring.md` |
| Local chat models | Ollama protocol for local servers; OpenAI-compatible, Anthropic, Gemini, DeepSeek protocols for remote ones. | `crates/studyfrog-agent/src/provider.rs` |
| Local model downloads | Catalogue of GGUF models with size, SHA-256 and licence metadata. | `crates/studyfrog-agent/src/model_catalog.rs` |
| Sidecar processes | Out-of-process helpers supervised by the agent crate. | `crates/studyfrog-agent/src/sidecar_*.rs` |

Two facts shape the recommendation:

1. **candle is already a dependency** (`candle-core`, `candle-nn`, `candle-transformers` 0.11 in the workspace).
   Speech models in candle would add to a stack that is already linked, not add a second tensor runtime.
2. **No speech code exists in the product crates.** A grep of the crates finds no audio, microphone, Whisper or TTS code.
   The only speech code is the standalone spike tool `tools/speech-spike/` (not a workspace member, no product dependency).
   Voice would be new work with new dependencies.

## 3. Speech comprehension (speech-to-text) candidates

| Model / runtime | Licence | Size (params, disk) | Languages | German evidence | Runtime path | Fit |
|---|---|---|---|---|---|---|
| **Whisper** (OpenAI), multilingual `small` | MIT (code and weights) | 244 M params; `model.safetensors` 966,995,080 bytes (Hub, f32); sherpa-onnx fp32 encoder plus decoder 968.7 MB; the whisper.cpp README's 466 MB is a different (ggml) file, not compared | Multilingual; the count is in `tokenizer.py`, not stated on the card | **Measured here:** WER 1.7% (German) and 13.0% (English) on candle, 5.1% and 13.0% on sherpa-onnx, 3 FLEURS clips per language (section 3.2). | candle `whisper` (pure Rust, measured); sherpa-onnx v2.0.3 (measured) | Good. Widest language coverage; MIT |
| **Whisper** `large-v3-turbo` | MIT | 809 M params; about 6 GB VRAM per the card | Multilingual; not trained for translation | Community: Tuda-De WER 8.30 on turbo vs 7.88 on large-v3 (community card). | candle (candle's example lists `large-v3`; turbo support to verify) | Accurate but heavy for CPU; prototype only |
| **Parakeet TDT 0.6B v3** (NVIDIA) | CC-BY-4.0 (commercial use allowed, attribution needed; `cardData` licence on the Hub) | 600 M params; `model.safetensors` 2,508,311,120 bytes (Hub listing, read 2026-12-01); "at least 2 GB RAM to load" per the card | 25 European languages, **German included** | Fleurs WER **5.04%**, CoVoST 4.84% (greedy, no LM, punctuation removed) | sherpa-onnx (Apache-2.0, native C API, Rust bindings); no candle port found | Best German accuracy among the candidates; heavy for an 8-thread CPU |
| **Vosk** small German `small-de-0.15` | Apache-2.0 | 45 MB | German among 20+ languages | Tuda-de WER 13.75, podcast 30.67 (per the Vosk model page) | Vosk C library, language bindings | Very small and fast; weakest accuracy |
| Vosk `de-tuda-0.6-900k` | Apache-2.0 | 4.4 GB | German | Tuda-de WER 9.48 | Vosk | Too large for the value |
| **Moonshine** tiny / base | MIT | 27 M / 61 M params | **English only** | Not applicable | sherpa-onnx; ONNX | Strong English candidate; no German |
| SenseVoice, Qwen3-ASR (via sherpa-onnx) | Check per model | Not checked | Chinese, English, Japanese, Korean focus; German not listed on the sherpa-onnx page | Not applicable | sherpa-onnx | Not for German |

### 3.1 Accuracy reading

- The honest headline is that **Parakeet TDT v3 has the best published German WER** of the small-footprint
  options here, and Whisper has the broadest language set. The two numbers are not from one test set, so they
  cannot be ranked against each other on a single scale.
- Whisper's German accuracy is reported as community card numbers on Tuda-De and similar sets. No official
  German figure for `turbo` was found. A German test set run by us (section 10) is the only reliable comparison.
- Vosk's accuracy is clearly lower than Parakeet's on the German sets quoted, but it runs in tens of MB.
- **Measured WER (STORY-0262, Whisper small only).** Strict normalisation (lower case, punctuation removed, no number
  conversion) against the FLEURS reference, 3 clips per language: German 59 words, English 69 words. Candle: 1 error
  (1.7%) and 9 errors (13.0%). sherpa-onnx fp32: 3 errors (5.1%) and 9 errors (13.0%); its German errors are on one clip.
  **Limits:** 3 clips and about 60 to 70 words per language, one run of each clip set for WER (the RTF runs are 5 per language),
  so one word is 1.7 points of German WER and 1.4 of English. The figure is an indication, not a benchmark. The English WER is dominated
  by one clip with proper nouns and spelling variants. Parakeet's 5.04% Fleurs figure is on the full set with the card's
  own protocol, so it is not comparable with these numbers.

### 3.2 Size, memory and latency: measured for Whisper small only

**Method (STORY-0262, `tools/speech-spike/`).** RTF is processing time (mel, encoder, greedy decoding; model load
excluded) divided by audio duration, summed over the 3 clips of a language. Peak RSS is the kernel high-water mark of
the process. Clips: FLEURS validation, 3 German (33.30 s) and 3 English (30.84 s). A real-time factor (RTF) below 1.0
is faster than real time. A 10-second answer needs about 10 seconds at RTF 1.0 and about 20 seconds at RTF 2.0.

**Quiet batch (decisive), 2026-12-01** (`docs/benchmarks/speech-spike-2026-12-01-sherpa/quiet/`). Five runs per language,
candle and sherpa-onnx interleaved on the same clips. Every run started at a 1-minute load of 1.70 to 1.99. Machine: i5-10210U,
4 logical CPUs (SMT off), governor `performance`, turbo disabled.

| Runtime | Language | RTF median (range) | Peak RSS |
|---|---|---|---|
| candle 0.11.1, Whisper small f32, 4 threads | German | **1.97** (1.96 to 1.99) | 1.91 GB |
| candle 0.11.1, Whisper small f32, 4 threads | English | **2.02** (1.96 to 2.10) | 1.91 GB |
| sherpa-onnx v2.0.3, Whisper small fp32, 4 threads | German | **0.97** (0.93 to 1.05) | 1.75 to 1.77 GB |
| sherpa-onnx v2.0.3, Whisper small fp32, 4 threads | English | **0.96** (0.90 to 1.03) | 1.82 to 1.86 GB |

**Contended records (kept, not used for the decision).** 2026-11-30 candle runs on 8 logical CPUs, `powersave`, turbo on,
load 6 to 36: RTF median 1.98 (German, range 1.88 to 9.67; the two highest runs were at load 23 and 36) and 1.55 (English,
range 1.26 to 1.77); peak RSS 1.91 GB in every run. The 2026-12-01 contended batch (load 9 to 36) put candle at a median
of 7.92 (German) and 3.00 (English), and sherpa-onnx at 4.1 to 6.5. In that batch the ranking flips between languages,
so it cannot decide the runtime. Its loads differed between rows.

**What the figures say.**
- **Latency:** neither runtime is faster than real time with margin on the quiet batch. sherpa-onnx at 0.96 to 0.97 would take
  about 10 seconds for a 10-second answer, which meets the "well under 10 seconds" aim only at the edge. candle at about 2.0 would
  take about 20 seconds. The push-to-talk budget is not met by either runtime as measured. int8 weights (in the same sherpa
  archive) and smaller models are **not measured**. First-token latency and streaming are **not measured** (the CLI reports only a run total).
- **Memory:** 1.91 GB for candle (weights read into memory, not memory-mapped, so peak is about twice the file size) against
  1.75 to 1.86 GB for sherpa-onnx. The sherpa figure is the lower of the two in every quiet run.
- **Go or no-go (STORY-0262 criterion 2):** **no-go for candle as the push-to-talk runtime.** On the same clips and load,
  candle takes about twice sherpa-onnx's processing time and uses 0.05 to 0.16 GB more peak RSS. sherpa-onnx is the candidate
  for the ADR (STORY-0271), with its German WER (5.1% against candle's 1.7%) as the open point.
- **Size and load:** candle's `model.safetensors` is 966,995,080 bytes. sherpa-onnx's fp32 encoder is 409,528,992 bytes and its
  decoder is 559,127,829 bytes (968.7 MB together). Candle model load took 1.1 to 15.8 s in the 2026-11-30 batch, mostly under
  contention; load is excluded from RTF.
- A community hint (Phoronix, whisper.cpp 1.8.3, a different and newer CPU, model unstated) gives an RTF of about 0.3. It is
  not used: the measured figures above are for this machine, and the hint is for another chip and model.

**Not measured:** every other model in section 3 and 4 (Whisper turbo, Parakeet, Vosk, Moonshine, Kokoro, Piper); their
sizes are listed below from the sources, with no RAM or RTF figure.

Sizes from sources (not measured here): Vosk small German 45 MB (Vosk page); Parakeet TDT v3 `model.safetensors`
2,508,311,120 bytes and a `.nemo` file of 2,509,332,480 bytes (Hub listing, read 2026-12-01; the card says "at least 2 GB
RAM to load"); Kokoro ONNX full-precision about 310 MB (community card); Piper voices about 15 to 60 MB (not checked on the card).

### 3.3 Comparison matrix (accuracy, size, memory, latency, licence, offline use)

"Not measured" means the figure is absent from this work, not that it is zero. The accuracy column states its sample.

| Model and runtime | Accuracy (figure, sample, limit) | Size | Peak memory | Latency (RTF) | Licence | Offline use |
|---|---|---|---|---|---|---|
| Whisper small, candle, f32 | WER 1.7% German (1 error in 59 words), 13.0% English (9 in 69); 3 clips each, one run | 966,995,080 bytes safetensors | 1.91 GB (measured) | 1.97 German, 2.02 English (measured, quiet batch) | MIT | Local weights; a network-off run not tested |
| Whisper small, sherpa-onnx v2.0.3, fp32 | WER 5.1% German (3 in 59), 13.0% English (9 in 69); same clips | 968.7 MB encoder and decoder | 1.75 to 1.86 GB (measured) | 0.97 German, 0.96 English (measured, quiet batch) | MIT (model); Apache-2.0 runtime | Local files; a network-off run not tested |
| Whisper large-v3-turbo | Community Tuda-De WER 8.30 (community card; not our set) | 809 M params; file size not checked | Not measured | Not measured | MIT | Local weights; not tested |
| Parakeet TDT 0.6B v3 (sherpa-onnx path) | Fleurs WER 5.04% (card, full set, greedy); not measured here | 2,508,311,120 bytes safetensors (Hub) | Not measured (card: at least 2 GB RAM to load) | Not measured | CC-BY-4.0 | Local runtime; not tested |
| Vosk small German 0.15 | Tuda-de WER 13.75 (Vosk page); not measured here | 45 MB | Not measured | Not measured | Apache-2.0 | Local; not tested |
| Moonshine tiny or base | English only; not measured | 27 M or 61 M params | Not measured | Not measured | MIT | Local; not tested |
| Kokoro-82M (TTS) | No listening test or WER yet; German fine-tunes unchecked | About 310 MB ONNX, CPU (community card) | Not measured | Not measured; community claims only | Apache-2.0 | Local; not tested |
| Piper (TTS) | Not measured | Voices about 15 to 60 MB (not checked) | Not measured | Not measured | Engine GPL-3.0 (successor repo) | Local; not tested |

The measured rows are the only rows with a figure for latency or memory. Every accuracy figure in the table comes from a
different test set (ours for Whisper small, the cards for the rest), so the rows are not ranked against each other on one scale.

## 4. Speech emission (text-to-speech) candidates

| Model / runtime | Licence | Size | Languages | Notes | Fit |
|---|---|---|---|---|---|
| **Kokoro-82M** | Apache-2.0 (weights, per the card) | 82 M params; ONNX full-precision CPU build about 310 MB (community German card) | Base model lists English only on the card; 54 voices in v1.0 (VOICES.md, not read in full) | German: community fine-tunes "Martin" (ONNX, German text normalisation) and "Thorsten-Voice/Kokoro", both Apache-2.0 per their listings. Quality not checked. Speed claims are community, unmeasured. | Good if a German fine-tune holds up. Runs through ONNX Runtime or sherpa-onnx. |
| **Piper** (`rhasspy/piper`) | Engine: **GPL-3.0** in the successor repo `OHF-Voice/piper1-gpl`; the archived original repo lists MIT | Voices are small (about 15–60 MB each, not checked on the card) | Many, including German (Thorsten, Kerstin, MLS voices) | The original repo was **archived on 2025-10-06 and is read-only**; development moved to a GPL-3.0 repo that is looking for maintainers. Each voice has its own licence. Embeds espeak-ng for phonemes (GPL). | Mature and light, but the **GPL-3.0 engine** conflicts with a licence posture unless the owner accepts copyleft in the binary. Also a maintenance risk. |
| **sherpa-onnx** TTS (Kokoro, Piper/VITS, Matcha, Kitten, Supertonic) | Apache-2.0 | Depends on model | Depends on model | One native library covers TTS and STT with a Rust API. Kokoro and Piper are named as supported engines. | Strong candidate runtime for both directions |
| Coqui XTTS and similar cloning models | Not checked here | Large | Many | Voice cloning raises consent issues for a learning tool | Out of scope for v1 |

Recommended TTS target for German: **Kokoro with a German fine-tune under Apache-2.0**, confirmed by listening
tests. The fallback is a Piper German voice, but only if the owner accepts the GPL-3.0 engine.

## 5. Runtime: pure Rust or native?

| Option | Pure Rust? | What it covers | Concern |
|---|---|---|---|
| **candle** (already in tree) | Yes | Whisper (example in the candle repo), Bert and quantised LLaMA | Whisper's quantised path is not clear from the official example, whose listed flags have no quantise option. Kokoro and Parakeet are not ported in candle as far as found. |
| **whisper.cpp** | No (C/C++ via FFI) | Whisper, quantised (q4_0, q5_0, q8_0) | A second native build chain; the binary and its licence (MIT) are simple |
| **ONNX Runtime** (`ort`) | No (native library) | Kokoro, Parakeet, Moonshine, Piper exports | Prebuilt native library to ship on each platform |
| **sherpa-onnx** (C API, Apache-2.0, Rust API) | No (native library) | Whisper, Parakeet, Moonshine, SenseVoice, Kokoro, Piper, Matcha | One dependency for both directions; Rust API and the German models are a good fit. Native packaging is the cost. |
| **Vosk** | No (C library) | Small ASR models in 20+ languages | Old, but tiny models and offline |
| System speech APIs (speech-dispatcher, espeak-ng, macOS, Windows SAPI) | Platform APIs | TTS in the OS | Quality varies by OS and voice; no German guarantee; suits an optional layer, not the core |

## 6. Privacy and consent position

- **Audio never leaves the machine unless the user opts in.** Speech models run in-process or in a local sidecar.
  No code path in this design uploads captured audio.
- **Opt-in for any remote speech service.** A remote speech-to-text or text-to-speech provider would follow the
  same rules as the assistant: an explicit provider choice in settings, a visible notice that audio is sent, and
  an off switch. The provider list in `studyfrog-agent/src/provider.rs` is the model: local protocols need no
  consent; remote protocols need it.
- **Capture is explicit.** Recording starts only from a visible control (push-to-talk), shows a recording
  indicator, and is never always-on in v1. Always-listening stays out of scope until the owner decides (EPIC-083
  open question).
- **Retention.** Audio is held in memory for the transcription and discarded. Transcripts are stored only as the
  learner's typed-equivalent answer, under the same vault rules as typed answers. No audio file is written unless
  the learner asks for one.
- **Downloads.** Speech model files follow the wizard's rules: size and source shown, a click to start, SHA-256
  checked, and retry on failure, as in `model_catalog.rs`.

## 7. Build versus buy (P10)

| Part | Decision | Reason |
|---|---|---|
| Speech recognition model and inference | **Buy** (an existing runtime: candle Whisper or sherpa-onnx) | Hard general problem (P10 keeps crates for ML runtimes). Building an ASR model is out of reach. |
| Speech synthesis model and inference | **Buy** (sherpa-onnx or ONNX Runtime with Kokoro) | Same reason |
| Audio capture from the microphone | **Buy** (a general crate such as `cpal`, not yet checked against the licence policy) | Platform device access is not worth building |
| Audio decoding of WAV and other formats | **Buy** (`symphonia`, already named by the candle example) | General codec problem |
| Model download, checksum and retry | **Build**, reusing `model_catalog.rs` and the wizard's rules | It is the project's own policy surface and mostly exists |
| Grading of spoken answers | **Build**, reusing the existing choice and typed-answer rules (EPIC-072, rehearsal grading) and the answer-comparison scoring in `studyfrog-slm` | The rules are StudyFrog's; the transcript becomes ordinary text |
| Voice control state machine (idle, recording, transcribing, failed) | **Build** | Small, product-specific |
| Mel spectrogram and the Whisper decoder loop | **Buy** through the runtime; do not hand-write | Correctness risk |

The main build-or-buy question is candle against sherpa-onnx. Candle keeps one Rust tensor stack and needs no
new native library, but its Whisper path is unproven for quantised models, and it has no ported Parakeet or
Kokoro. sherpa-onnx covers every candidate with one Apache-2.0 native dependency and a Rust API, at the cost of
packaging a native library on each platform. The first prototype (STORY-0262, section 3.2) is a no-go on candle as measured: about twice sherpa-onnx's RTF on the same
clips and load, and higher peak RSS. The runtime is recorded in the ADR (STORY-0271) after the Parakeet and Kokoro spikes.

## 8. Strategy: where voice fits

### 8.1 Use cases, in order

1. **Spoken answers in rehearsal.** The learner answers aloud; the transcript is graded by the existing
   typed-answer and choice rules (EPIC-072, rehearsal grading). The learner sees the transcript and can correct it
   before the grade is recorded. This is the first use because it reuses the grading and needs no new scoring.
2. **Reading cards aloud.** The learner hears a card's front or back. TTS only, no capture, lowest risk, and useful
   for auditory learners (EPIC-082).
3. **Dictating notes.** Speech to text into a note. Useful but later; it needs a text editor integration.

### 8.2 Failure behaviour

| Situation | Behaviour |
|---|---|
| No speech model installed | Voice controls are hidden or greyed, with one line saying what to download, its size and source. Text answers and reading as now work unchanged. |
| Model installed but fails to load | The same message, plus the error in the log. No crash; the session continues in text. |
| No microphone or permission denied | The record control is disabled with the reason. The learner can type the answer. |
| Transcription fails or returns nothing | The learner sees "No speech heard", can retry, or type the answer. The item is not graded from an empty transcript. |
| Transcript is low confidence | Show the transcript for confirmation before grading. |
| Remote speech provider chosen but not allowed | Refused as the assistant refuses an unconsented remote provider; falls back to local or text. |

## 9. Recommendation

Use **local Whisper for speech-to-text** through one runtime. The prototype favours **sherpa-onnx** over candle: on the
same clips and quiet load it runs at about half candle's processing time (RTF 0.96 to 0.97 against 1.97 to 2.02) and uses
less peak memory. Neither runtime is under real time with margin for a 10-second answer, so the push-to-talk budget is not
met as measured. sherpa-onnx also gives Parakeet for German accuracy and Kokoro for speech output, which are not yet measured. For **text-to-speech**, use **Kokoro (Apache-2.0) through the same runtime**, with a
German voice confirmed by listening tests. **Do not adopt Piper as the default** because its engine is GPL-3.0 and
its upstream repository is archived. Voice is **optional and push-to-talk only** in the first release, and every
failure falls back to text.

Confidence is moderate. The licence, size and language facts are sourced. Whisper small's speed, memory and WER are
measured on two runtimes, on a small clip set and under a quiet load of 1.70 to 1.99 with SMT off. The speed and memory
of Parakeet, Vosk, Moonshine and the quantised weights are not measured, so they cannot yet be ranked against Whisper small.

## 10. Follow-up stories (proposed; to be created under docs/issues)

Listed here as proposals. Each needs an issue file, its acceptance criteria and a benchmark plan. The benchmark
plans follow `docs/contributing/BENCHMARKING.md` and must record the reference machine identity with every result.

1. **Spike: local speech-to-text on the reference machine (STORY-0262, measured for Whisper small on candle and sherpa-onnx;
   section 3.2).** Not yet run: the whisper.cpp bench tool, Whisper base, and quantised weights (int8 sherpa-onnx, not measured).
   The original plan follows: run the candle Whisper example and the whisper.cpp bench tool (small and base, quantised and not)
   on German and English clips.
   - Acceptance: real-time factor, peak memory and WER on a fixed German and English clip set, recorded for the
     reference machine; a go or no-go on candle against sherpa-onnx.
   - Benchmark plan: a new `bench-speech` script that records the machine identity (as `bench-machine.sh` does),
     five runs per case, spread reported as `bench-reference.sh` does.
2. **Spike: Parakeet TDT v3 through sherpa-onnx.** Same clips and measures, to test whether the German accuracy gain
   is worth the 600 M model on a CPU.
   - Acceptance: the same measures as story 1; a recommendation that names one model for German.
3. **Spike: German Kokoro voice.** Compare the Apache-2.0 German fine-tunes against one another on listening tests
   and real-time factor.
   - Acceptance: one named voice, with its licence checked on its own card, and a measured real-time factor.
4. **Decision record: speech runtime.** Candle against sherpa-onnx, recorded as an ADR after stories 1 to 3.
5. **Feature: push-to-talk spoken answer in rehearsal.** Capture, transcribe, show, confirm, grade.
   - Acceptance: the failure rows of section 8.2 each have a test; no audio file is written; no network call is made
     with the default settings.
   - Benchmark plan: time from key release to transcript shown, against a budget set by story 1's measurements.
6. **Feature: read cards aloud.** TTS only.
   - Acceptance: a card's text is spoken within a budget set by story 3; the learner can stop playback at any time.
7. **Settings and consent.** Speech model download through the wizard rules (size, source, SHA-256, retry), and
   the remote-provider consent switch if a remote speech service is ever added.

## 11. Open questions for the owner

- Which languages must be supported first? (This report assumes German, then English.)
- Is always-listening in scope, or push-to-talk only? (This report assumes push-to-talk only.)
- Does the owner accept a GPL-3.0 engine in the binary? (This report assumes no.)
- Is a native library (sherpa-onnx or ONNX Runtime) acceptable in the packaged app, given the AppImage build?

## 12. Sources

- Whisper, model card and licence (MIT, model table, English-only variants): https://github.com/openai/whisper
- whisper.cpp README (model disk and memory sizes; MIT): https://github.com/ggml-org/whisper.cpp
- candle Whisper example (README and flags: `--input`, `--language`, `--task`, `--timestamps`, `--model`): https://github.com/huggingface/candle/tree/main/candle-examples/examples/whisper
- Kokoro-82M model card (Apache-2.0, 82 M params, 54 voices in v1.0): https://huggingface.co/hexgrad/Kokoro-82M
- Kokoro German "Martin" ONNX (community, 310 MB full-precision CPU build): https://huggingface.co/prinzsimo/Kokoro-82M-German-Martin
- Kokoro German fine-tune, Thorsten-Voice (Apache-2.0 per listing): https://huggingface.co/Thorsten-Voice/Kokoro
- Parakeet TDT 0.6B v3 (CC-BY-4.0, 25 languages including German, German Fleurs 5.04%, "at least 2GB RAM"): https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3
- Piper engine, successor repo (GPL-3.0; development moved): https://github.com/OHF-Voice/piper1-gpl
- Piper original repo (archived 2025-10-06, read-only): https://github.com/rhasspy/piper
- Piper voices (per-voice licences): https://huggingface.co/rhasspy/piper-voices
- Vosk model list (sizes, licences, German WER): https://alphacephei.com/vosk/models
- Moonshine (MIT, English only, 27 M and 61 M): https://huggingface.co/UsefulSensors/moonshine
- sherpa-onnx (Apache-2.0, ASR and TTS families, Rust API): https://github.com/k2-fsa/sherpa-onnx
- Whisper large-v3 turbo German community cards (Tuda-De comparison; community numbers, not official): https://huggingface.co/primeline/whisper-large-v3-turbo-german
- Phoronix whisper.cpp 1.8.3 (CPU real-time factor about 0.3, Core Ultra 7 155H, model unstated): https://phoronix.com/news/whisper-cpp-1.8.3-12x-perf
- Parakeet TDT 0.6B v3 file listing and `cardData` licence (CC-BY-4.0), read via the Hub model API on 2026-12-01:
  https://huggingface.co/api/models/nvidia/parakeet-tdt-0.6b-v3?blobs=true
- Measurements (this machine, STORY-0262): `docs/benchmarks/speech-spike-2026-11-30/results.md` (candle, contended batch,
  `wer.txt`) and `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md` (quiet batch in `quiet/`, contended batch and
  candle re-run in the same folder). Model file hashes are in those results files.
- StudyFrog internal: ADR 0004 (`docs/adr/0004-*.md`), ADR 0014 (reference machine), `docs/contributing/BENCHMARKING.md`, `docs/specs/scoring.md`, `crates/studyfrog-candle`, `crates/studyfrog-slm`, `crates/studyfrog-agent/src/provider.rs`, `crates/studyfrog-agent/src/model_catalog.rs`.
