# ADR 0015 — Serious-Games Delayed-Retention Gate for `ScheduleEffect::UpdateSchedule`

- **Status:** Accepted
- **Date:** 2026-11-29
- **Context:** [Serious Games Strategy](../planning/history/roadmap/serious-games-strategy.md) Phase 4 (`SG-RISK-04`), [Learn Mode Proposal](../research/learn-mode-proposal.md), `Sitzmann (2011)`, `All et al. (2014, 2016)`.

## Decision

All serious-game and scaffolded encoding modes introduced in Phases 1–3 (`Match`, `EncodeGate`, `Survival`, `Sequence`, `Quiz Grid`) **remain `ScheduleEffect::PracticeOnly`** by default and never write directly to FSRS `review` or `mem_state` tables.

Any future opt-in to `ScheduleEffect::UpdateSchedule` for a serious-game mode must pass the automated Phase 4 validation gate (`studyfrog_report::retention_gate::evaluate_delayed_retention_gate` and `studyfrog_service::retention_gate::evaluate_mode_readiness`), which enforces:

1. **Active-Control Baseline (`Sitzmann 2011`):** Held-out delayed recall (`>= 7` days, with `>= 21` day long-horizon tracking when available) is compared against standard active recall (`RunMode::Flip` / `Answer`).
2. **Non-Inferiority (`SG-RISK-04`):** Standardized effect size `cohens_d >= 0.0` with at least `DEFAULT_MIN_SAMPLES_PER_ARM` (`10`) held-out delayed samples per arm.
3. **FSRS Calibration Integrity:** `|calibration_bias_game| <= 0.15` (`observed - predicted_retrievability`) so stability is never inflated.
4. **Anti-Farming (`SG-RISK-03`):** `time_on_due_ratio >= 0.50` across serious-game exposures.
5. **Zero Leakage (`BUILTIN_RUNS`):** Custom/game runs recorded in `V31` `learn_run` / `learn_step` remain isolated from built-in `run` queries via `studyfrog_store::learn::BUILTIN_RUNS`.

## `All et al. (2016)` Reporting Checklist

Before flipping a mode from `PracticeOnly` to `UpdateSchedule` in a future release, record:
- Exact target construct & scope (declarative vs. procedural vs. conceptual transfer).
- Active-control baseline (`Flip` / `Answer`) and washout/delay window (`>= 7d` / `21d`).
- Sample sizes (`n_game`, `n_control`), `cohens_d`, `calibration_bias_game`, and `time_on_due_ratio` from `evaluate_mode_readiness`.

## Current Mode Eligibility

| Mode | Current Schedule Policy | Status |
|---|---|---|
| `Flip`, `Answer`, `Exam` | `UpdateSchedule` (built-in) | Baseline control |
| `Match` (Phase 1) | `PracticeOnly` | Debrief + `DrillMissed` (`Flip`) |
| `EncodeGate` (`EPIC-080`) | `PracticeOnly` | Scaffolded encoding + retrieval gate |
| `Survival`, `Sequence`, `Quiz Grid` (`EPIC-079`) | `PracticeOnly` | Debrief + `DrillMissed` (`Flip`) |
