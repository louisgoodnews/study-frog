---
id: EPIC-079
type: epic
title: "More game modes for learning: make studying and active recall feel like a game"
status: backlog
parents: []
labels: [m14, rehearsal, service, ui]
acceptance_criteria:
  - 'StudyFrog offers multiple distinct vault-sourced learning game modes beyond Match and Memory (e.g. Time Attack / Speed Blitz, Survival / Streak Run, Category Grid / Quiz Show, Sequence / Ordering, or Concept Chain)'
  - 'Every game mode pulls real items from the active vault (Cards, Questions, Cloze/Notes) with stack/due/familiarity filtering and honest empty states when eligible items are insufficient'
  - 'Game mechanics (combos, lives, timers, progressive rounds) are intrinsically tied to accurate recall and immediate corrective feedback rather than distracting from learning'
  - 'Users can choose whether a game round updates their FSRS review schedule and see clear round summaries (score, accuracy, best streak, weak items to review)'
---

## Context
StudyFrog currently has Match mode (`EPIC-075`, `match_mode.rs`) and Memory deck (`memory.rs`), which proved that lightweight, vault-sourced mini-games make repetition engaging. Expanding the repertoire of game modes lets learners pick mechanics suited to different material types (definitions, ordered steps, multi-choice, fill-in-the-blank) while keeping every round grounded in their own vault.

## Description
Design and implement additional vault-sourced learning game modes in `studyfrog-rehearsal`, `studyfrog-service`, and `studyfrog-ui`:
1. **Candidate Game Modes**:
   - **Blitz / Time Attack**: Rapid-fire active recall against a short countdown with streak multipliers and instant correction on misses.
   - **Survival / Boss Run**: Limited lives (e.g. 3 hearts) over escalating difficulty (easiest → hardest / leeches), rewarding mastery and surfacing missed items for focused follow-up.
   - **Category Grid (Quiz Show)**: Multi-stack / multi-topic board with point tiers (100–500) mapped to item difficulty/familiarity.
   - **Sequence / Ordering & Concept Chain**: Reorder process steps, historical timelines, or cause-and-effect chains extracted from structured notes/cards.
2. **Shared Game Loop & Vault Sourcing (`studyfrog-rehearsal`, `studyfrog-service`)**:
   - Unified round setup (scope: entire vault or stack; filter: all, due first, least familiar; item limit), FSRS opt-in toggle, and consistent post-round summary + weak-item list.
3. **Calm, Accessible Game UI (`studyfrog-ui`)**:
   - Keyboard-first controls, crisp immediate feedback, and theme-consistent visuals (`palette_of(ui)`) without noisy clutter.

## Acceptance Criteria
- [ ] StudyFrog offers multiple distinct vault-sourced learning game modes beyond Match and Memory (e.g. Time Attack / Speed Blitz, Survival / Streak Run, Category Grid / Quiz Show, Sequence / Ordering, or Concept Chain)
- [ ] Every game mode pulls real items from the active vault (Cards, Questions, Cloze/Notes) with stack/due/familiarity filtering and honest empty states when eligible items are insufficient
- [ ] Game mechanics (combos, lives, timers, progressive rounds) are intrinsically tied to accurate recall and immediate corrective feedback rather than distracting from learning
- [ ] Users can choose whether a game round updates their FSRS review schedule and see clear round summaries (score, accuracy, best streak, weak items to review)

## Design Notes
- Reuse `studyfrog-service::match_pairs` / item sampling patterns and `studyfrog-rehearsal` pure state-machine design (Invariant P1, $\le 250$ LOC per file).
- Respect `EPIC-080` serious-games principles: avoid "chocolate-covered broccoli" extrinsic rewards; keep game challenges coupled to genuine retrieval.

## Dependencies
- Existing `Match` & `Memory` infrastructure (`studyfrog-rehearsal/src/match_mode.rs`, `memory.rs`, `studyfrog-service/src/match_pairs.rs`)

## Open Questions
- Which 2–3 game modes should be prioritized first (e.g. Blitz/Time Attack + Survival + Category Grid)?
- Should high scores and personal bests per stack/mode be persisted in SQLite and surfaced in Achievements (`studyfrog-achieve`)?
