# Voice handling with local models: research report and strategy for StudyFrog

Date: 2026-11-29. Status: draft. Epic: EPIC-083. Scope: local speech-to-text (speech comprehension, learner
speech in) and text-to-speech (speech emission, read-aloud) models, and where they could fit StudyFrog's
local-first, offline design. Nothing here is built or benchmarked on the owner's machine yet; every speed
and memory figure below is either sourced or marked as unmeasured.

## 1. Provenance and limits (read first)

- Model licences, sizes, languages and WER figures come from the model cards and project pages listed in section 12.
  Where a figure comes from a community card or a search snippet, it is labelled as such.
- **No latency or memory number has been measured on the reference machine.** EPIC-083 asks for latency on the
  owner's machine, and that needs a prototype (section 10). Speed claims from vendors and community cards are not
  used as evidence.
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
2. **No speech code exists.** A grep of the crates finds no audio, microphone, Whisper or TTS code. Voice would be
   new work with new dependencies.

## 3. Speech comprehension (speech-to-text) candidates

| Model / runtime | Licence | Size (params, disk) | Languages | German evidence | Runtime path | Fit |
|---|---|---|---|---|---|---|
| **Whisper** (OpenAI), multilingual `small` | MIT (code and weights) | 244 M params; `small` about 466 MB on disk (whisper.cpp README, disputed memory figures) | Multilingual; the count is in `tokenizer.py`, not stated on the card | Large-v3 German WER by language is in the paper, not quoted on the card. Community numbers only (section 3.1). | candle `whisper` example (pure Rust); whisper.cpp (C/C++, FFI) | Good. Widest language coverage; MIT |
| **Whisper** `large-v3-turbo` | MIT | 809 M params; about 6 GB VRAM per the card | Multilingual; not trained for translation | Community: Tuda-De WER 8.30 on turbo vs 7.88 on large-v3 (community card). | candle (candle's example lists `large-v3`; turbo support to verify) | Accurate but heavy for CPU; prototype only |
| **Parakeet TDT 0.6B v3** (NVIDIA) | CC-BY-4.0 (commercial use allowed, attribution needed) | 600 M params; "at least 2 GB RAM to load" | 25 European languages, **German included** | Fleurs WER **5.04%**, CoVoST 4.84% (greedy, no LM, punctuation removed) | sherpa-onnx (Apache-2.0, native C API, Rust bindings); no candle port found | Best German accuracy among the candidates; heavy for an 8-thread CPU |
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

### 3.2 Size, memory and latency (what is known, what is not)

- **Disk and weights:** Whisper `small` about 0.5 GB on disk; Vosk small 45 MB; Parakeet 0.6 B weights are
  roughly 2.4 GB at fp32 (computed from 600 M params) and need "at least 2 GB RAM" per the card.
- **Latency on CPU:** **not measured here.** One Phoronix note gives a CPU real-time factor of about 0.3 for
  whisper.cpp 1.8.3 on an Intel Core Ultra 7 155H, with the model unstated. That is a different and newer chip, so
  it is an order-of-magnitude hint only. Expect the i5-10210U to be slower. A real-time factor below 1.0 means
  faster than real time; a learner answer of 10 seconds should transcribe in well under 10 seconds to feel
  responsive.
- The `whisper.cpp` bench tool and `candle` whisper example can produce these numbers on the reference machine
  without new code. That is the first prototype step.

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
packaging a native library on each platform. The prototype (section 10) decides this.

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

Use **local Whisper for speech-to-text** through a single native-or-pure runtime that is decided by prototype: candle
first (one stack, pure Rust), with sherpa-onnx as the alternative that also gives Parakeet for German accuracy and
Kokoro for speech output. For **text-to-speech**, use **Kokoro (Apache-2.0) through the same runtime**, with a
German voice confirmed by listening tests. **Do not adopt Piper as the default** because its engine is GPL-3.0 and
its upstream repository is archived. Voice is **optional and push-to-talk only** in the first release, and every
failure falls back to text.

Confidence is moderate. The licence, size and language facts are sourced. The speed and memory facts are not yet
measured, and they decide between Whisper small, Parakeet and Vosk.

## 10. Follow-up stories (proposed; to be created under docs/issues)

Listed here as proposals. Each needs an issue file, its acceptance criteria and a benchmark plan. The benchmark
plans follow `docs/contributing/BENCHMARKING.md` and must record the reference machine identity with every result.

1. **Spike: local speech-to-text on the reference machine.** Run the candle Whisper example and the whisper.cpp
   bench tool (small and base, quantised and not) on German and English clips.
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
- StudyFrog internal: ADR 0004 (`docs/adr/0004-*.md`), ADR 0014 (reference machine), `docs/contributing/BENCHMARKING.md`, `docs/specs/scoring.md`, `crates/studyfrog-candle`, `crates/studyfrog-slm`, `crates/studyfrog-agent/src/provider.rs`, `crates/studyfrog-agent/src/model_catalog.rs`.
