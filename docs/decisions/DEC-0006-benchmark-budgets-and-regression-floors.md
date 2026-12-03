# DEC-0006: Benchmark budgets and per-case regression floors (STORY-0203)

- **Status:** accepted
- **Date:** 2026-12-01
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0203, EPIC-067
- **ADR:** ADR 0014

## Context
STORY-0203 is in `review`. Its acceptance criteria need the owner to decide three things, which the models cannot take alone:

1. Each provisional budget in `docs/guides/BENCHMARKING.md` is either supported by the reference baseline or changed in the document, with the reason.
2. The per-case regression floor, which the owner chose on 2026-11-29 to be taken from each case's measured spread instead of the single 5% floor.
3. The baseline table records the machine identity of each run.

Facts the decision rests on:

- **Reference machine.** ADR 0014 names `homebox-ref` (Intel Core i5-10210U, 8 logical CPUs) as the reference machine. Its runs record governor `powersave`, turbo `enabled`, SMT `on`, and a commit with dirty files (`docs/benchmarks/*/machine.txt`).
- **Which runs are the baseline.** ADR 0014 addendum (2026-11-24): run 1 (`docs/benchmarks/reference-1.0.0/`) was taken with 14 busy processes and is recorded as contaminated. Runs 2 to 4 are the reference: `docs/benchmarks/release-1.0.0/` (run 2) and `docs/benchmarks/repeat-1.0.0/run3`, `run4`.
- **The table in BENCHMARKING.md is still on run 1.** Its "Reference run" section quotes run 1 (for example CMRR 84.8 ms, graph layout 7.00 ms). Against runs 2 to 4 two verdicts change: graph layout is over budget and the CMRR miss is about twice the budget, not 70% over it.
- **Spread.** `docs/benchmarks/spread-fsrs-2026-12-01/result.md` (10 runs, `scripts/bench-spread.sh`) is the only per-case idle spread measured so far: `fsrs_schedule_100k`, spread 1.68%, cv 0.52%. It was taken with SMT off and turbo off (hygiene regime), which gives a mean of 11.09 ms. The reference runs give about 6.5 ms for the same case. The two regimes are about 1.7 times apart, so a floor measured in one regime does not describe a baseline recorded in the other.
- **Existing owner decisions.** 2026-11-25: the CMRR miss (71 to 85 ms against 50 ms) is accepted and the budget is not raised. The accepted range is now out of date: runs 2 to 4 give about 103 ms. 2026-11-29: per-case floors from measured spread replace the single 5% floor. The EPIC-067 rule (b) reads max(5%, 3 times the baseline's own run-to-run spread), so the story decision and the EPIC rule differ on the minimum and the multiplier. Both are open for the owner.
- **Format.** `docs/decisions/` does not exist on the `main` branch, and there is no README or earlier DEC file. This is the first DEC. Its front matter follows the issue files.

Measured median per case, from runs 2 to 4 pooled (the reference), in ms unless marked. Budgets are from BENCHMARKING.md. The spread columns are the 5 or 10 invocations of each run; the last column is the range of the three run medians, which is not the 10-run protocol.

| Case | Ref median (runs 2-4) | Budget | Verdict on reference | Own spread (runs 2-4, pooled) | Idle 10-run spread |
|---|---|---|---|---|---|
| `fsrs_schedule_100k` | 6.52 | < 10 | within (35% headroom) | 74% (run 2 outlier, 10 invocations); runs 3-4 about 2% | **1.68%** (hygiene regime, mean 11.09 ms, over budget there) |
| `sm2_schedule_100k` | 1.41 | none | n/a | 4.7 | not measured |
| `vault_scan_parse` | 321 | none | n/a | 7.2 | not measured |
| `vault_cold_reindex` | 1177 | < 3 s | within | 6.9 | not measured |
| `vault_warm_reindex` | 113 | none | n/a | 6.2 | not measured |
| `graph_layout_step` | 8.55 | < 8 | **over by 7%** | 5.0 | not measured |
| `graph_project` | 0.0025 | none | n/a | 11.3 | not measured |
| `rehearsal_run_1000` (2001 steps, about 38 ns per step) | 0.0755 | < 10 us per step | within | 7.4 | not measured |
| `rehearsal_queue_spaced` | 1.05 | none | n/a | 4.4 | not measured |
| `rehearsal_queue_shuffled` | 0.135 | none | n/a | 9.1 | not measured |
| `rehearsal_queue_hardest` | 1.34 | none | n/a | 6.6 | not measured |
| `rehearsal_queue_lowest` | 1.05 | none | n/a | 9.8 | not measured |
| `report_retention` | 0.84 | < 50 | within | 3.6 | not measured |
| `report_latency` | 2.65 | < 50 | within | 6.6 | not measured |
| `report_backtest` | 14.3 | < 50 | within | 9.2 | not measured |
| `report_familiarity` (10k items) | 11.1 | < 20 | within | 2.1 | not measured |
| `analytics_survival` | 15.6 | < 50 | within | 4.8 | not measured |
| `analytics_chronotype` | 7.8 | < 50 | within | 2.4 | not measured |
| `analytics_fatigue` | 8.2 | < 50 | within | 5.4 | not measured |
| `analytics_leeches` | 1.74 | < 50 | within | 3.0 | not measured |
| `analytics_confusion` | 6.75 | < 50 | within | 6.0 | not measured |
| `analytics_forecast_365` (5,000 cards, 16 futures) | 48.35 | < 50 | within (3% headroom) | 3.2 | not measured |
| `analytics_cmrr` (5,000 cards, 12 targets, 180 days) | **103.0** | < 50 | **over by 2.1 times** | 2.7 | not measured |
| `pdf_info` (500 pages) | 10.2 | < 50 | within | 24.9 | not measured |
| `pdf_all_text` | 834 | < 2 s | within | 2.9 | not measured |
| `pdf_page_words` (one page) | 128 | < 100 | **over by 28%** | 4.9 | not measured |
| `pdf_render_1x` (one page) | 31.4 | < 50 | within | 19.5 | not measured |
| `slm_lexical_30` | 0.026 | semantic p95 < 150 ms (not in these runs) | n/a | 6.7 | not measured |

Per case, the 10-run protocol is still missing for 27 of the 28 cases. The EPIC-067 open question (the i9-11900K's own spread) is also still open, and the owner's rule is that a floor comes from the owner's machine.

## Options
**A. Keep the provisional budgets as they are.** No text change, except that the BENCHMARKING table keeps run 1. Cons: the document stays "provisional" and the three misses stay undocumented; criterion 1 of STORY-0203 is not met.

**B. Replace each budget with the measured median plus a margin.** Budget = reference median × (1 + m). Example at m = 10%: CMRR 113 ms, graph layout 9.4 ms, PDF words 141 ms, forecast 53 ms, reports 17 ms, FSRS 7.2 ms. Pros: every number is measured. Cons: it moves the budget onto the machine. A budget raised to fit the current number cannot detect the slowdown it exists to catch, and the budgets stop meaning user-facing thresholds (frame time, perceptible delay). It also tightens some budgets a lot (reports from 50 ms to about 17 ms), which is a separate decision. The margin m is open.

**C. Per-case regression floor from measured spread; budgets stay as UX thresholds.** Split the two uses. (1) Budget = absolute threshold, changed only with a stated reason. (2) Baseline = reference median, recorded per machine and regime. (3) Floor = a per-case value from the 10-run idle spread, using the EPIC-067 rule floor_i = max(5%, k × spread_i). The open parameter is k (EPIC rule: 3). For FSRS, k = 3 gives max(5%, 3 × 1.68%) = 5.04%. Pros: follows the owner's 2026-11-29 decision and sets each floor from data. Cons: only one case is measured; 27 cases need 10 idle runs each, under one regime, before a floor exists.

**D. Option C, but measure the spreads under the reference regime (powersave, turbo on, SMT on, as recorded) instead of the hygiene regime.** Pros: floors and baselines describe the same regime, and the existing runs can stay the baseline. Cons: the hygiene run (turbo off, SMT off) was the owner's chosen protocol in `scripts/bench-spread.sh` and ADR 0014. D departs from it.

**E. Re-record every baseline in the hygiene regime, then apply C.** Pros: the closest to the protocol in ADR 0014. Cons: FSRS measures 11.09 ms there, over its 10 ms budget, so the budget would need a decision too. All 28 cases must be re-run before any floor is valid.

## Decision
**Accepted 2026-12-01 as recommended in this record; see Consequences for what it means for the work items.

**Recommendation (for the owner to accept, change or reject):**

1. Use Option C with D's regime rule. Keep every budget as an absolute threshold. Record the runs 2 to 4 medians as the per-machine baseline (`homebox-ref`, regime stated as powersave, turbo on, SMT on, with each run's `machine.txt`). Update the BENCHMARKING.md "Reference run" table to runs 2 to 4, which is what criterion 1 needs.
2. Budgets with a reference verdict: keep the 19 budgeted cases that have a reference median (FSRS, cold reindex, rehearsal step, three reports, familiarity, five analytics, PDF info, all text, render, plus the three misses below). Sixteen are within; forecast is within but at 97% of its budget. Three are over and are documented as misses, not raised: CMRR (103 ms against 50 ms; the owner's 2026-11-25 acceptance was given on 71 to 85 ms, so it should be re-confirmed), graph layout (8.55 ms against 8 ms; open a perf task), and PDF page words (128 ms against 100 ms; the BENCHMARKING note already names the cause, a re-parse per call).
3. Floors: adopt max(5%, 3 × spread) per case as the EPIC rule states. FSRS gets 5.04% now. Measure the other 27 cases with `scripts/bench-spread.sh` (10 runs each) in the same regime as the baseline. Until a case has its own spread, its floor is the 5% minimum: a run is flagged only when it is above that floor.
4. Owner's measurement still needed: 10 idle runs for each of the 27 cases, plus the SLM semantic p95 (not in these runs; last recorded 24.7 ms in the 0.6.0 release test). Only the owner can decide the regime (D or E) before these runs.
5. Do not change any budget number, and do not change STORY-0203 or the board, until the owner accepts this DEC.

## Consequences
- If accepted: BENCHMARKING.md's table is re-based on runs 2 to 4 with machine identity per run, and three budget rows gain a recorded miss. The 5% floor in the regression rule is replaced per case, and the 27 floors stay at the 5% minimum until measured.
- The 2026-11-25 CMRR acceptance and the 2026-11-29 floor decision are kept, with the CMRR figure updated.
- If the owner picks E, all 28 baselines and the FSRS budget (11.09 ms in the hygiene run) need re-decision before C can apply.
- Run 1 stays as recorded data. Its numbers are not used for any verdict.
- STORY-0203 stays `review` until the owner accepts a DEC and the 27 spreads exist. EPIC-067 criterion 1 stays open until the spreads exist.
- No code changes. No budget is raised by this DEC.

## Related
- `docs/planning/issues/stories/STORY-0203-budgets-replaced-by-measured-baselines.md`
- `docs/planning/issues/epics/EPIC-067-*.md` (rule (b): floor = max(5%, 3 × spread); open question on the owner's spread)
- `docs/guides/BENCHMARKING.md`
- `docs/adr/0014-v1-release-decisions.md` (reference machine; addendum on runs 2 to 4)
- `docs/benchmarks/spread-fsrs-2026-12-01/result.md`, `docs/benchmarks/reference-1.0.0/`, `docs/benchmarks/release-1.0.0/`, `docs/benchmarks/repeat-1.0.0/run3`, `run4`
