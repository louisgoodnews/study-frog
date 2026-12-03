# DEC-0015: Re-scope STORY-0270 after the German speech output decision

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0270, EPIC-083, DEC-0014
- **ADR:** none

## Context
STORY-0270 (spike: German Kokoro voice, EPIC-083 follow-up 3) is `blocked`. Its first acceptance criterion needs one
named Kokoro voice that speaks German, and the official Kokoro v1.0 release has none (DEC-0014, Context).

DEC-0014 is accepted: English-only read-aloud now, and a German Piper spike later, after the eSpeak data licence is
checked. So the German work has a new shape (Piper through sherpa-onnx, not Kokoro), and English read-aloud has
no story of its own yet. The current issue files do not reflect either change.

Facts from the repository on this branch (read, not re-checked against the external sources):
- `STORY-0270` has `status: blocked`. Its Dependencies name `STORY-0262` (`in_progress`), which is not the blocker.
  The README says a blocked item "must name the blocker under Dependencies", so the file is already out of rule.
- `STORY-0270` has its last acceptance criterion ticked (`[x]`, time to first audio not claimed) while the other seven
  are open. A blocked story with one ticked box is not a state the README defines.
- `STORY-0271` (ADR: speech runtime) depends on `STORY-0270`, and its criteria 3 and 4 name the Kokoro spike.
- `EPIC-083` lists follow-up 3 as the Kokoro spike and follow-up 6 (read-aloud) as "spoken within the budget set by
  story 3". Follow-ups 5 to 7 are listed under Decisions but have no issue files yet.
- The highest existing story is `STORY-0271`, so the next free story numbers are `STORY-0272` and `STORY-0273`.
  No other branch in this repository was checked for a `STORY-0272` at the time of writing; the number must be
  rechecked at merge (the same step DEC-0013 needed for its number).

Rules that limit the options (`docs/issues/README.md`, `tools/repo-lint/src/rules.rs`, `tools/repo-lint/src/board.rs`):
- The status enum is `backlog | ready | in_progress | review | done | blocked`. There is no `superseded` or `cancelled`
  status for issues. (Decisions have `superseded`; issues do not.)
- A `done` item with any unchecked acceptance criterion fails `check-issues`.
- An epic or story with children is `done` exactly when all its children are `done`.
- `scripts/board.sh` generates `BOARD.md` from these statuses; WIP counts `in_progress` stories, tasks, subtasks and bugs.

## Options

### Option (a): close STORY-0270 as superseded by DEC-0014; file two new backlog stories
- **What changes.** `STORY-0270` is closed. Two new backlog stories are filed: `STORY-0272` (English read-aloud, the
  feature that DEC-0014 allows now) and `STORY-0273` (the German Piper spike, after the eSpeak data licence check).
  The criteria for both are in Consequences.
- **Board effect.** The enum has no "superseded". To close `STORY-0270` the file must either use `done`, which the
  validator rejects while criteria are unchecked and which would be untrue, or it must add a new status. A new status
  means changing `rules.rs`, `board.rs`, `priority_list.rs` and the README workflow, which is a tooling change and needs
  its own story. Until that lands, option (a) cannot be carried out cleanly. After it lands, the blocked count drops by
  one and two backlog items appear. WIP does not change, because backlog is not `in_progress`.
- **Effect on EPIC-083's done rule.** The rule is that an epic with children is `done` only when all children are
  `done`. A superseded `STORY-0270` would never be `done`, so `EPIC-083` could never be `done` unless the rule is changed
  to count a superseded child as closed. That is a second rule change. Without it, option (a) leaves the epic
  blocked for ever.
- **Cost and risk.** Two tooling edits and two new stories, plus edits to `STORY-0271` and `EPIC-083`. Lowest
  ambiguity about what the German work is, highest process cost.

### Option (b): keep STORY-0270 open and rewrite its German criteria as the Piper spike
- **What changes.** The title becomes "Spike: German Piper voice through sherpa-onnx". The German criteria are rewritten
  (text in Consequences). The eSpeak-ng data licence check comes first, before any model download. `STORY-0270`
  moves from `blocked` to `backlog` when the owner accepts this record. Its Dependencies name `STORY-0262` and
  `DEC-0014` and say that the eSpeak-ng check is a precondition. The ticked criterion goes back to `[ ]`, because it
  holds only as a claim that the work is not yet done. Only one new story is filed: `STORY-0272` (English read-aloud).
- **Board effect.** No new status, no tooling change. `STORY-0270` goes from `blocked` to `backlog`, and the blocked
  count drops by one. One new backlog item appears (`STORY-0272`). WIP does not change.
- **Effect on EPIC-083's done rule.** Unchanged. `STORY-0270` stays a child that must be `done` before the epic can be,
  and it is `done` only when its rewritten criteria hold. The epic's follow-up 3 line is reworded to the Piper spike,
  and follow-up 6 is reworded to the English read-aloud story (`STORY-0272`).
- **Cost and risk.** Smallest change. Risk: a story keeps an ID whose history mentions Kokoro. The title, criteria and
  the change note in the file must say that the Kokoro criteria were withdrawn by DEC-0014 and DEC-0015. This is
  recorded in the file, so nothing is hidden.

### Option (c): leave STORY-0270 blocked
- **What changes.** Nothing in the criteria. `STORY-0270` stays `blocked`, and its Dependencies must be corrected to name
  the real blocker: "no German Kokoro voice in the official release (DEC-0014)". Nothing is filed for the German or
  English work until the owner rewrites the story.
- **Board effect.** The blocked count stays. The board shows a German spike that cannot move, and the English read-aloud
  feature has no backlog entry, so it is invisible on the board.
- **Effect on EPIC-083's done rule.** The epic cannot be `done` while `STORY-0270` is blocked, and `STORY-0271` (blocked
  on it too) is stuck with it. The epic is stuck until the owner acts, and that wait is not bounded by any step in the
  workflow.
- **Cost and risk.** No edit now, but the workflow rule that a blocked item names its blocker is still broken until the
  file is corrected. The German work stays undefined.

## Decision
**Accepted 2026-12-02 as recommended: option (b). STORY-0270 is rewritten as the eSpeak-gated German Piper spike and moves from blocked to backlog; English read-aloud becomes STORY-0272 (backlog).

**Recommendation: option (b).** Keep `STORY-0270`, rewrite its German criteria as the eSpeak-gated German Piper spike,
move it to `backlog` on acceptance, and file `STORY-0272` for English read-aloud.

Reasons:
1. It needs no change to the validator, the board script or the README status enum. Option (a) needs a tooling change
   first, and the owner has not asked for one.
2. It keeps the `EPIC-083` done rule as written. Option (a) would break it, and option (c) would stop the epic for an
   unbounded time.
3. It matches DEC-0014 Option B: the German path is the Piper spike, with the eSpeak-ng data licence checked first.
   The Kokoro German fine-tune is not used, because its data provenance is an owner question (DEC-0014, Option A).
4. The English read-aloud stays a feature story with its own measurement, so its budget does not wait for a German figure.

Acceptance by the owner moves this record to `accepted`, and then the issue edits in Consequences are made in one commit,
with `scripts/board.sh` run in the same commit. This proposal changes no issue file and does not touch the board.

## Consequences
Under the recommended option (b), these are the edits the owner's acceptance would authorise. None is made by this record.

- **STORY-0270.** Title becomes "Spike: German Piper voice through sherpa-onnx". Status `blocked` becomes `backlog`.
  Dependencies become `STORY-0262` (`in_progress`), `DEC-0014`, `DEC-0015`, and the eSpeak-ng data licence check.
  Its ticked criterion is unticked. The rewritten acceptance criteria are:
  1. "One German Piper voice is recorded with its voice id, model version, source URL and SHA-256 of each file, and the licence of its voice data is recorded as found with the URL of the licence text"
  2. "The licence of the eSpeak-ng data that the German path loads is recorded as found with the URL of its licence text, before any German voice file is downloaded; if that data is GPL-3.0 or the licence is unclear, the result is a no-go and the question goes to the owner, not decided by the spike"
  3. "The Piper engine (GPL-3.0) is not linked into the product: the results file records that only the ONNX voice files run through sherpa-onnx (Apache-2.0), and `cargo tree` shows no Piper engine crate in the dependency graph"
  4. "The recorded voice-data licence permits offline local use in the product; if it does not, or is unclear, the result is a no-go and the question goes to the owner, not decided by the spike"
  5. "Real-time factor is recorded as a median over 5 runs for a fixed German text (five sentences of 10 to 15 words, written into the results file), with the range and the 1-minute load before each run, measured in the quiet batch (every run started at a 1-minute load of 2.0 or less)"
  6. "Peak resident memory of each run is recorded in KiB from the child process"
  7. "The generated WAV files are written outside git, and their sample rate, channel count and duration are recorded"
  8. "A listening check by the owner is recorded as pass or fail for each of the five sentences; no automatic quality score is reported as a result"
  9. "The runtime is the same sherpa-onnx release as STORY-0262 and STORY-0269, or the results file records why it is not, and a no-go is written if the Piper voice does not run on it"
  10. "The time to first audio for a card is not claimed: the results file states it is not measured, and the read-aloud budget is left to STORY-0272"

- **STORY-0272 (new, backlog, estimate 5, epic EPIC-083, labels [m14, slm]).** Title: "Feature: read cards aloud in English (TTS only)".
  Acceptance criteria:
  1. "The English voice is one named model from the official hexgrad/Kokoro-82M release, with its voice id, model version, source URL and SHA-256 of each file recorded, and the URL of the model repository's licence file recorded as read"
  2. "A card's English text is read aloud through the sherpa-onnx release of STORY-0269, or the results file records why not"
  3. "Real-time factor is recorded as a median over 5 runs for a fixed English text (five sentences of 10 to 15 words, written into the results file), with the range and the 1-minute load before each run, every run started at a 1-minute load of 2.0 or less; the read-aloud budget is proposed from that median and set only by the owner"
  4. "Playback can be stopped: a test shows that the stop control ends the output and that no further audio is queued for the card"
  5. "With default settings, no network call is made while a card is read aloud: a test with network access disabled passes"
  6. "When the voice model is not installed, the card shows its text, the read-aloud control is disabled with a message, and a test shows that no error dialog is raised"
  7. "No audio file is written to the vault or to git: a test shows that the output directory is empty after a read"

- **STORY-0271 (ADR: speech runtime).** Criteria 3 and 4 and the Context name "the Kokoro spike (STORY-0270)". They change to
  "the German speech output spike (STORY-0270, Piper)". This is a wording change only.
- **EPIC-083.** Follow-up 3 is reworded to the Piper spike (`STORY-0270`). Follow-up 6 is reworded to `STORY-0272`, and its
  budget wording changes from "the budget set by story 3" to the budget set by `STORY-0272` criterion 3.
  Follow-ups 5 and 7 still have no issue files; the epic's done rule is unchanged by this record.
- **Numbering.** `STORY-0272` and `STORY-0273` are the next free numbers after `STORY-0271` on `main`. Under option (a),
  `STORY-0273` would be the German Piper spike. Recheck both at merge.
- **Verification debt carried over from DEC-0014.** The eSpeak-ng licence, the German Piper voice licences beyond
  Thorsten, the Kokoro model-repository LICENSE file and the rhasspy/piper archived status are unverified. Criteria 2
  and 4 of `STORY-0270` and criterion 1 of `STORY-0272` put these checks in the first step of each story.
- **Workflow defect to fix either way.** The blocked `STORY-0270` does not name its blocker under Dependencies, and its
  ticked criterion has no basis in the README. Under option (b) both are corrected by the same edit.
