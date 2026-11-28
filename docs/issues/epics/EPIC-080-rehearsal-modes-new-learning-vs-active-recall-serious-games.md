---
id: EPIC-080
type: epic
title: "Rehearsal modes: initial learning (encoding) vs. active recall grounded in serious-games science"
status: backlog
parents: []
labels: [m14, rehearsal, srs, service, ui]
acceptance_criteria:
  - 'Rehearsal explicitly distinguishes Initial Learning (encoding/scaffolding for unseen or low-familiarity items) from Active Recall (effortful retrieval practice for consolidating items)'
  - 'Initial Learning mode provides structured encoding scaffolds (worked examples, elaborative prompts, chunked concept preview, guided self-explanation) and transitions into micro-retrievals to prevent the illusion of competence'
  - 'Active Recall mode enforces effortful generation without passive cues (free recall, typed/cloze/hypothesis checks) with immediate formative corrective feedback and spaced retrieval intervals'
  - 'Rehearsal setup and adaptive queue selection can target Initial Learning only, Active Recall only, or a two-phase Serious-Game progression (encode -> unlock/pass retrieval gate)'
---

## Context
Cognitive psychology and serious-games research (e.g., Roediger & Karpicke on the testing effect; desirable difficulties; serious-game learning loops) distinguish two fundamentally different cognitive phases:
1. **Initial Learning (Encoding)**: Encountering new material in working memory. Passive reading or clicking through tutorials creates an **illusion of competence**—the material feels clear while visible, yet fades rapidly without effortful processing.
2. **Active Recall (Retrieval Practice)**: Pulling knowledge *out* of memory rather than putting it *in*. Effortful retrieval paired with immediate formative feedback strengthens memory traces far more durably than rereading, while serious games succeed when they embed retrieval as a **progression gate** rather than "chocolate-covered broccoli" rewards.

Currently, StudyFrog's rehearsal treats unseen (`New`) and reviewed (`Consolidating`) items through largely the same flip/type loop. Separating **New Learning** vs. **Active Recall** rehearsal modes—and designing their transition around serious-games science—will make first-time learning more effective and recall sessions sharper.

## Description
Introduce distinct, science-grounded rehearsal modes for **Initial Learning** vs. **Active Recall**:
1. **Research-Grounded Mode Taxonomy (`studyfrog-rehearsal`)**:
   - **Initial Learning (Encoding) Mode**:
     - Targets `New` / unreviewed or very low-familiarity items.
     - Scaffolds encoding via progressive reveal, worked-example / context hints, elaborative "why/how" prompts, or concept chunking—followed immediately by a low-stakes **retrieval check** (unlock gate) so encoding does not stop at passive recognition.
   - **Active Recall (Retrieval Practice) Mode**:
     - Targets items past initial encoding (`Learning` / `Review` / `Relearning`).
     - Minimizes passive cues; prioritizes effortful generation (typed recall, cloze, free-recall self-check, or hypothesis/application prompts) and delivers **immediate corrective formative feedback** on mental-model mismatches.
   - **Serious-Game Progression Bridge**:
     - Optional two-stage run ("Learn then Prove"): introduce a small batch of new items with scaffolds, then lock round completion behind an active-recall boss/quest check across that batch.
2. **Setup & Queue Integration (`studyfrog-ui`, `studyfrog-service`)**:
   - Surface **New Learning** vs. **Active Recall** (plus **Combined**) clearly in Rehearsal Step 1/2 alongside existing presets (`Flip cards`, `Type answers`, `Exam`, `Match`).
   - Show clear rationale tooltips explaining *when* to pick Initial Learning vs. Active Recall.

## Acceptance Criteria
- [ ] Rehearsal explicitly distinguishes Initial Learning (encoding/scaffolding for unseen or low-familiarity items) from Active Recall (effortful retrieval practice for consolidating items)
- [ ] Initial Learning mode provides structured encoding scaffolds (worked examples, elaborative prompts, chunked concept preview, guided self-explanation) and transitions into micro-retrievals to prevent the illusion of competence
- [ ] Active Recall mode enforces effortful generation without passive cues (free recall, typed/cloze/hypothesis checks) with immediate formative corrective feedback and spaced retrieval intervals
- [ ] Rehearsal setup and adaptive queue selection can target Initial Learning only, Active Recall only, or a two-phase Serious-Game progression (`encode -> retrieval gate`)

## Design Notes
- Grounded in serious-games & cognitive science principles:
  - Avoid passive "e-textbook" loops (guard against the illusion of competence).
  - Use interactive retrieval quests / gates and immediate corrective feedback as core mechanics.
  - Pair with `EPIC-079` so game modes can run in either Initial Learning (scaffolded) or Active Recall (unguided retrieval) difficulty tiers.
- Pure state-machine logic in `studyfrog-rehearsal` (Invariant P1, $\le 250$ LOC per file).

## Dependencies
- Existing rehearsal setup & queue (`studyfrog-rehearsal/src/session.rs`, `queue/`, `typed_sample.rs`, `studyfrog-srs`)

## Open Questions
- How should completing an Initial Learning batch affect FSRS initial scheduling (e.g. graduating from `New` into `Learning` only after passing the micro-retrieval gate)?
- Which encoding scaffolds work best for non-card items (`Note` vs `Card` vs `Question`) without requiring extra authoring work?
