# Handwriting model pin: fhswf/TrOCR_german_handwritten

- **Item:** STORY-0267 (recognition step), under DEC-0090 (accepted 2026-12-20).
- **Agent:** AGT-220, research only. Nothing was built, compiled or tested (DEC-0087).
- **Question:** the concrete pin the owner accepted in principle: model folder, Hugging Face revision, file list and SHA-256 digests.
- **Status:** proposal for owner review. Nothing is pinned in code yet.

## 1. Pin table

| Field | Proposed value | Verified |
|---|---|---|
| Repository | `fhswf/TrOCR_german_handwritten` | yes (API, model card) |
| Revision (commit) | `f43d8831af99105e9dbb718fcfc8373c0010174d` (current `main` head, "Update README.md", 2024-06-18) | yes (commits API, model API `sha`, tree API at this revision) |
| Model folder | `<app_home>/models/handwriting/trocr-german-handwritten/` | convention, see section 2 |
| Licence | `afl-3.0` (card `license` and `cardData.license`) | yes (API and README at the pinned revision) |
| Weights file | `model.safetensors`, 2 232 985 336 bytes | yes (API, two calls) |
| Weights SHA-256 | `de633614afb8b25f625c7c9d8596e33cb6eb71a4854bd5e3d1acd767483f5bae` | yes (LFS `oid` in the tree API at `main` and at the pinned commit, and the blob page) |

### 1.1 Files the runner needs

Every file in the repository at the pinned revision is listed. The runner needs at least `config.json`, `model.safetensors`,
`preprocessor_config.json` and `tokenizer.json`. The minimal set is not confirmed (open point 2), so the proposal takes all nine
model files. `README.md` and `.gitattributes` are not needed.

| File | Bytes | SHA-256 (publisher) | Basis |
|---|---|---|---|
| `config.json` | 4 744 | not published | Git blob only (non-LFS) |
| `generation_config.json` | 185 | not published | Git blob only |
| `merges.txt` | 456 318 | not published | Git blob only |
| `model.safetensors` | 2 232 985 336 | `de633614afb8b25f625c7c9d8596e33cb6eb71a4854bd5e3d1acd767483f5bae` | LFS sha256 |
| `preprocessor_config.json` | 617 | not published | Git blob only |
| `special_tokens_map.json` | 957 | not published | Git blob only |
| `tokenizer.json` | 2 108 642 | not published | Git blob only |
| `tokenizer_config.json` | 1 253 | not published | Git blob only |
| `vocab.json` | 798 293 | not published | Git blob only |

Total of the nine files: 2 236 356 345 bytes (about 2.24 GB decimal, about 2.08 GiB). The research note's "about 2.4 GB" was a
computed estimate; the published weights are 2.23 GB. The dtype was not checked. The owner should use 2.24 GB.

The non-LFS files have no SHA-256 on the hub: the publisher gives only git SHA-1 blob ids, which this agent did not fetch. Their
digests are left blank. The runner should check their size and a SHA-256 that the first download records, or the owner should
choose to accept the git blob ids. Blank is the correct value here, not a guess.

## 2. Folder convention

- The app home is `$STUDYFROG_HOME`, else `$XDG_DATA_HOME/studyfrog`, else `~/.local/share/studyfrog`, with `config/`, `models/`
  and `logs/` (docs/RELEASE_NOTES_0.5.0.md, docs/specs/config-files.md).
- Speech models sit under a family folder: `speech/parakeet-tdt-0.6b-v3-int8`, `speech/whisper-small-int8`, `speech/kokoro-en`
  (crates/studyfrog-speech/src/stt_model.rs `model_folder`, crates/studyfrog-net/src/speech_stt_plan.rs).
- The SLM embedding model sits flat: `models/all-MiniLM-L6-v2/` (crates/studyfrog-slm/src/models.rs).
- The proposal follows the speech family form: `models/handwriting/trocr-german-handwritten/`. The name carries no revision; the
  revision lives in the plan constant, as the MiniLM plan does (crates/studyfrog-net/src/model_plan.rs).

No handwriting code on `main` reads a model folder yet (grep found none in `studyfrog-service` or `studyfrog-ui`). The shape the
code expects is therefore the speech one: a `*_model_folder` function, a `required_files` list, and a plan with URLs and digests.
Plan URL shape, as used by the other plans: `https://huggingface.co/<repo>/resolve/<revision>/<file>`. For this pin that is
`https://huggingface.co/fhswf/TrOCR_german_handwritten/resolve/f43d8831af99105e9dbb718fcfc8373c0010174d/<file>`.
The existing plans use `resolve/main`; the pin must use the commit hash, not `main`, so the digests stay valid.

## 3. Verification steps

1. `GET https://huggingface.co/api/models/fhswf/TrOCR_german_handwritten/tree/main?recursive=true` (direct `curl`, JSON saved to
   the agent's scratchpad). Read each entry's `size`; read `lfs.oid` and `lfs.size` where present. Only `model.safetensors` is LFS:
   `oid` `de633614...5bae`, `size` 2232985336, equal to the `size` field.
2. The same call at the pinned commit `.../tree/f43d8831af99105e9dbb718fcfc8373c0010174d?recursive=true`. Identical sizes and
   `oid` for every entry.
3. `GET https://huggingface.co/api/models/fhswf/TrOCR_german_handwritten`: `sha` is `f43d8831af99105e9dbb718fcfc8373c0010174d`;
   `cardData.license` and tags show `afl-3.0`, dataset `fhswf/german_handwriting`, `gated` false, `private` false.
4. `GET https://huggingface.co/api/models/fhswf/TrOCR_german_handwritten/commits/main`: the first entry is
   `f43d8831af99105e9dbb718fcfc8373c0010174d`, "Update README.md", 2024-06-18. The last commit that changed the weights is
   `9e9ba0f2b31146876619252c295b875e3d2f4062` ("Upload model", 2024-06-07). That commit is an earlier revision that is also a
   valid pin; the head was chosen because the tree at the head has the same weight digest.
5. The blob page `https://huggingface.co/fhswf/TrOCR_german_handwritten/blob/main/model.safetensors`, read through the web
   fetch tool, showed the same SHA-256 and the commit 9e9ba0f. This is an agreeing second view, read through a summariser, so it
   is weaker than step 1.
6. The model card at the pinned revision (`.../raw/f43d88.../README.md`) states licence `afl-3.0`, base model
   `microsoft/trocr-large-handwritten`, dataset `fhswf/german_handwriting`, and CER 4.1 %, WER 17.5 %, Levenshtein 1.85, self-reported
   on an unnamed split.
7. Not done: no file was downloaded, so the digest of the weights is checked against the publisher's metadata only, not against
   bytes this agent received. The `size` of the weights matches the LFS `size`, so the metadata is internally consistent.

## 4. Licence note (afl-3.0)

- The model card declares `afl-3.0` (Academic Free License 3.0). The owner has accepted the model in principle (DEC-0090), and the
  licence question stays open for the owner (`docs/research/handwriting-options.md` section 6, question 1).
- The training dataset `fhswf/german_handwriting` has no licence stated in the card, and the card's "Developed by" field reads
  "[More Information Needed]". The dataset is not downloaded here.
- The card says the model is fine-tuned from `microsoft/trocr-large-handwritten`. That base model's licence was not checked in this
  pass. Its terms must be checked before the model is shipped or downloaded on a user's behalf.
- This note is not legal advice. The owner decides whether `afl-3.0` and the unstated dataset licence are acceptable.

## 5. Open points for the owner

1. **Licence:** accept `afl-3.0` on the weights, given the unstated dataset licence and the unchecked base-model licence.
2. **Minimal file set:** whether the runner needs all nine files or fewer. The loader is not read (the candle example maps only
   Microsoft repositories, per the research note), so the list is the full set and is not minimised.
3. **Non-LFS digests:** the SHA-256 of the eight small files is not published. Choose: record the git blob SHA-1 ids (not a SHA-256),
   or have the first download compute and record SHA-256 values after a check by the owner.
4. **Revision choice:** pin `f43d8831af99105e9dbb718fcfc8373c0010174d` (head) or `9e9ba0f2b31146876619252c295b875e3d2f4062` (the
   commit that uploaded the weights). Both share the same weight digest. This proposal picks the head.
5. **Download size:** 2.24 GB, not 2.4 GB. The owner should confirm the cost on the reference machine.
6. **Accuracy:** the published CER (4.1 %) is on an unnamed split. It is a reason to measure, not a result (DEC-0018, DEC-0090).
7. **Folder name:** `handwriting/trocr-german-handwritten` is a proposal. The owner may choose another name.
