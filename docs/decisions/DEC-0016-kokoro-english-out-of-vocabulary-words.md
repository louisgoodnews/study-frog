# DEC-0016: Out-of-vocabulary words in Kokoro English read-aloud

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0272, STORY-0270, EPIC-083
- **ADR:** none

## Context
STORY-0272 (read cards aloud in English, EPIC-083 follow-up 6) uses the official Kokoro-82M English voices through
the sherpa-onnx runtime (DEC-0014 Option C, DEC-0015 option b). The brief for this record reports that the English
voice skips words that are not in its lexicon, for example "opens", "weekends", "visitors", "minutes" and "degrees".
If that is so, read-aloud of card text would drop words, and the card would be spoken with gaps.

**What is measured (repository evidence):**
- Nothing in the repository measures out-of-vocabulary (OOV) behaviour. A search of `docs/` on this branch for
  "weekends" or "visitors" finds only an unrelated story (STORY-0102). No OOV or lexicon result exists on `main`.
- The path the brief gives, `docs/benchmarks/kokoro-en-spike-2026-12-02/`, does not exist on `main`, nor on
  `research/story-0272-kokoro-en`. The results file on that branch
  (`docs/benchmarks/kokoro-spike-2026-12-02/results.md`) is the German spike (STORY-0270). It has no English synthesis,
  no real-time factor and no OOV list, and it states "no model file was downloaded".
- The OOV words quoted above are therefore **reported, not verified** in this repository. They must be reproduced
  with a recorded input and output before any option is chosen.
- The sherpa-onnx Kokoro page (https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/kokoro.html) [V, fetched
  2026-12-02] lists the archive contents:
  - `kokoro-en-v0_19`: `LICENSE`, `README.md`, `espeak-ng-data/`, `model.onnx`, `tokens.txt`, `voices.bin`. No lexicon
    file. The example passes only `--kokoro-data-dir` for espeak-ng-data.
  - `kokoro-multi-lang-v1_0`: also `dict/`, `lexicon-gb-en.txt`, `lexicon-us-en.txt`, `lexicon-zh.txt`, and two `.fst`
    files. The English examples pass a US lexicon plus espeak-ng data.
  - The page does not say how the lexicon and espeak-ng interact, or whether espeak-ng is a fallback for words the
    lexicon lacks [V, page text]. So the skipping mechanism is **unverified**. It may depend on which archive the app
    loads, which the repository does not yet record.
- Consequence for the options below: if `kokoro-en-v0_19` is the archive in use, the page describes an espeak-ng-only
  path, where a lexicon miss should not be the cause. This contradiction is a question to measure first, not a
  finding.

**What is not measured:**
- The share of OOV words in typical card text (no corpus of card text was counted; the vault content is not sampled here).
- Whether the skipped words are the inflections the brief lists, or a wider set.
- Audible quality of any fix. No audio was produced.

**Licence facts used below (checked in this session):**
- espeak-ng: the repository states it is "released under the GPL version 3 ... or later license" [V,
  https://github.com/espeak-ng/espeak-ng, fetched; the sidebar label is GPL-3.0]. Whether `espeak-ng-data` carries the
  same licence is **not confirmed** by the page [U].
- misaki (Kokoro's G2P engine, with an espeak fallback for words outside its dictionary): licence Apache-2.0 [V,
  https://github.com/hexgrad/misaki, fetched]. Its README says out-of-dictionary words "are handled by espeak" [V].
- sherpa-onnx: Apache-2.0 (DEC-0014, verified there) [V, as cited in DEC-0014].
- Kokoro-82M model card: Apache-2.0 (DEC-0014, spike section 2) [V].
- Rust G2P crates: none was checked. Their licences are **[U]** until each crate's repository is read.

## Options

### Option A: inflection step in the app before synthesis
The app reduces an inflected word to a stem that is in the lexicon, then adds the suffix sound by rule. For example
"opens" becomes "open" plus the /z/ suffix, "minutes" becomes "minute" plus /s/, and "visitors" becomes "visitor" plus /z/.
- **Cost.** Small, about one module of rules plus a stem lookup. Build cost is low; runtime cost is a hash lookup per word.
- **Correctness risk.** Medium. Suffix sounds depend on the final phoneme (/s/, /z/, /ɪz/), so the rule must know it.
  Irregular forms ("went", "children") and homographs ("read", "lead", "wind") need an exception list. Stems missing from
  the lexicon still fail. Silent errors are possible, because a wrong but plausible sound is not reported as a miss.
- **Licence.** No new dependency. The lexicon used for stem lookup carries its own licence, which is **[U]**: the
  `lexicon-*-en.txt` files in the multi-lang archive were not read for origin or licence.
- **Evidence.** None measured here. Testable on the listed words once the OOV list exists.

### Option B: grapheme-to-phoneme fallback for words outside the lexicon
An espeak-ng call (or a Rust G2P crate) produces phonemes for each missing word before synthesis.
- **Cost.** Medium to high. A subprocess or FFI binding, phoneme-set mapping to the model's token list, and tests per
  language. espeak-ng data must be bundled or located.
- **Correctness risk.** Low to medium for common English words. Names and rare words are less reliable.
- **Licence.** espeak-ng is GPL-3.0-or-later [V]. Linking it into the app, or bundling its data, would impose GPL
  obligations on the app. Calling it as an external executable is a separate question for the owner or a lawyer [U].
  The sherpa-onnx v0_19 archive already ships `espeak-ng-data/` (see Context), so the data question may apply already
  and must be checked against that archive's own LICENSE file, which was not read [U].
  Rust G2P crates: licences **[U]**, not checked. Each candidate must be read at its repository before it is named.
- **Evidence.** misaki (Apache-2.0 [V]) shows the same design (dictionary, then espeak fallback), but it is a Python
  library. Using it would need a Rust port or a Python process, which is not assessed here [U].

### Option C: skip the OOV words and say so
The app drops unknown words, as the current runtime is reported to do, and the card text is read with gaps.
- **Cost.** Zero build cost.
- **Correctness risk.** High. A learner hears a sentence with missing words, and the drop is silent unless the app
  reports it.
- **Licence.** None.
- **Evidence.** The current behaviour, as reported (not verified here).
- Acceptable only as an interim, with a visible notice of dropped words and a test that the notice appears.

### Option D: ship read-aloud only for text with no OOV words
The app checks each card's text against the lexicon before offering read-aloud, and disables the control when a word
is missing.
- **Cost.** Low to medium. A check per card, and a message in the UI.
- **Correctness risk.** Low for what is read, because nothing is read with gaps. The feature covers fewer cards.
- **Licence.** None.
- **Evidence.** Depends on the share of cards with OOV words, which is **not measured** (see Decision, step 1). If the
  share is small, this is a cheap safe default. If it is large, the feature is mostly disabled.

## Decision
**Accepted 2026-12-02 as recommended: measure the out-of-vocabulary share of real card text first; ship read-aloud for OOV-free text if the share is small, or add an inflection step if it is large; hold espeak-ng G2P until its GPL-3.0-or-later status is resolved.

**Recommendation (for the owner to accept or reject):**
1. First, measure before choosing. Reproduce the OOV list on the reference machine with the archive the app actually
   loads, recording the archive name, its SHA-256 and the exact input and output. Then count the OOV share over real
   card text (a fixed sample from the vault or from fixtures, with the sample size written into the results file).
   Record the result under `docs/benchmarks/`, not in this record.
2. Resolve the archive question in step 1: whether the lexicon or espeak-ng does the lookup, and whether a miss
   is silent. If espeak-ng already handles misses, the reported skipping is a runtime setting or a bug, and the fix is
   configuration, not a new component.
3. If the OOV share is small, ship Option D as the default, with Option C's notice for the rest. This adds no licence risk.
4. If the share is large, build Option A first, because it has no new licence and a low build cost. Test it on the
   measured OOV list and on a list of irregular and homograph forms. Keep Option B as a later step, and only after the
   licence of the espeak-ng data and any Rust crate is read at its repository and the owner accepts it.
5. Do not use Option C as a final state.

This record does not change any issue file or the board. The owner decides the option.

## Consequences
- **STORY-0272.** If accepted, its acceptance criteria gain: an OOV count on a fixed sample of card text recorded in
  the results file; a test that no card is read with dropped words without a notice (Option C or D); and, for Option A,
  a test on the measured OOV list. Its Context and seven acceptance criteria do not mention out-of-vocabulary words, so
  the owner would need to add the lexicon question to it. This record does not edit the story.
- **STORY-0270.** Not affected, except that its German path (Piper, espeak-ng data) shares the espeak-ng licence
  question in step 2 of the Decision. That question is already listed in STORY-0270 criterion 2.
- **EPIC-083.** Follow-up 6 (read-aloud) would gain this decision as a prerequisite, and its budget remains the owner's
  decision (DEC-0015).
- **Verification debt.** Items marked [U] must be checked before a decision relies on them: the OOV list and its
  reproduction; the archive actually loaded; the origin and licence of `lexicon-*-en.txt`; the licence of
  `espeak-ng-data/`; the Rust G2P crate candidates and their licences; the OOV share of card text.
