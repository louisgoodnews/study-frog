---
id: TASK-0316
type: task
title: "Match Mode serious-game loop: stealth mismatch logging, mastery-first debrief, due-first vault pool and missed-item drill"
status: done
epic: EPIC-053
parents: ['STORY-0158']
estimate: 3
labels: [m14, rehearsal, service, ui]
acceptance_criteria:
  - 'Every flip in Match mode records a mismatch or confusion attempt, pair by pair, without a visible penalty (stealth logging)'
  - 'The post-round debrief leads with mastery: first-try accuracy, the pairs confused most, and a normalized confusion summary, not raw time or score alone'
  - 'Vault-sourced Match sessions default to the due-first filter; a round of only mastered items shows a nudge against farming'
  - 'One click on "Drill missed items (N)" starts a practice-only active-recall flip drill over the pairs that were missed'
  - 'Pure logic lives in studyfrog-rehearsal (match_debrief) and studyfrog-service (match_entries); the UI only renders it; no inherent impl blocks and no file over 250 lines'
  - 'scripts/check.sh passes with the debrief tests (rehearsal, service and headless UI) included'
---

## Context
`TASK-0263` to `TASK-0304` (EPIC-075 and STORY-0158) made Match mode a working tile-pairing drill
sourced from the vault. This task is the serious-game loop on top of it: the round records what the
learner got wrong and why, the debrief teaches from that, and the learner can drill the misses
straight away. The design rationale is in `docs/research/serious-games.md` and
`docs/roadmap/serious-games-strategy.md`.

## Description
- `studyfrog-rehearsal::match_debrief`: attempt log (`MatchAttemptLog`, `new_attempt_log`), the
  debrief (`MatchDebrief`, `first_try_accuracy_pct`), the normalized `ConfusionSummary` and
  `mastery_nudge`.
- `studyfrog-service::match_entries`: loads `MatchPairEntry` values with a `Uid`, due date and
  familiarity (`load_match_entries`, `sample_match_entry_round`), and `match_text` strips Markdown
  for tile text.
- `studyfrog-ui::match_ui` replaces the single `match_ui.rs`: the load, debrief and state modules.
  `view/match_victory.rs` renders the calm debrief layout and the "Drill missed items (N)" button,
  which opens a `PracticeOnly` `RunMode::Flip` run.
- `MatchFilter::DueFirst` is the default for vault sessions.

## Acceptance Criteria
- [x] Every flip in Match mode records a mismatch or confusion attempt, pair by pair, without a visible penalty (stealth logging)
- [x] The post-round debrief leads with mastery: first-try accuracy, the pairs confused most, and a normalized confusion summary, not raw time or score alone
- [x] Vault-sourced Match sessions default to the due-first filter; a round of only mastered items shows a nudge against farming
- [x] One click on "Drill missed items (N)" starts a practice-only active-recall flip drill over the pairs that were missed
- [x] Pure logic lives in studyfrog-rehearsal (match_debrief) and studyfrog-service (match_entries); the UI only renders it; no inherent impl blocks and no file over 250 lines
- [x] scripts/check.sh passes with the debrief tests (rehearsal, service and headless UI) included

## Design Notes
- Verified by the headless and service tests in the gate; the flow has not been played by the owner in a running window.
- `Refs: TASK-0316` in the commit that introduces this work.

## Dependencies
- `STORY-0158` (done), `TASK-0303`, `TASK-0304` (done)

## Open Questions
- Whether the anti-farming nudge threshold should be configurable (currently fixed).
