---
id: STORY-0203
type: story
title: "Provisional budgets replaced by measured baselines on the owner's machine"
status: in-progress
resolution: null
priority: high
epic: EPIC-067
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [9a24bc0d, 19df1eec, 5624face, 8758a0dc, 7899f46f, 49401cc4, dcfbf2a2, 7779e34b, 96de3ec4]
pull_requests: []
labels: [m14, perf, docs]
estimate: 2
created: 2026-11-22
updated: 2026-12-25
---

# STORY-0203: Provisional budgets replaced by measured baselines on the owner's machine

## User story

Once STORY-0201 has produced runs on the owner's machine, read the medians against each budget, update the
budget or the baseline table in BENCHMARKING.md, and record the machine identity beside each number.

## Acceptance criteria

- [x] Each provisional budget is either supported by the owner's baseline or changed in the document, with the reason (DEC-0006: every budget kept as a UX threshold; baseline verdicts in `docs/guides/BENCHMARKING.md`, "Budgets, baselines and floors"; the SLM semantic budget is not re-measured on the reference machine)
- [x] The baselines are recorded per machine, with the machine identity of each run (runs 2 to 4 on `homebox-ref`, identity table in BENCHMARKING.md)
- [ ] The spread that sets the 5% floor is measured on the owner's machine (EPIC-067 Open Questions) (open: FSRS only, 1.68% in the hygiene regime, floor 5.04%; the other 27 cases are unmeasured and keep the 5% default)

## Resolution

Open.

## Notes

### Context

The budgets in BENCHMARKING.md are marked provisional: they were derived from reasoning, not measured. EPIC-067
requires each one to be replaced by a measured baseline, or changed with the reason.

### Progress (2026-11-24, reference machine per ADR 0014)

- The reference run (STORY-0201) is done. Each budget was read against its median in BENCHMARKING.md, section
  "Reference run on the 1.0.0 reference machine". Within budget: FSRS 100k, cold reindex, graph layout step (close to 8 ms),
  rehearsal per step, reports, analytics except CMRR, PDF, familiarity.
- Over budget here: analytics CMRR, 5,000 cards, 12 targets, 180 days: 84.8 ms against a budget of under 50 ms. No budget
  changed: this is the owner's decision (the number may be the machine or the code).
- Spread: the 5% floor is not met by 12 of 28 cases even after 10 runs. The idle-spread measurement (10 back-to-back runs,
  EPIC-067 Open Questions) is not done.
- Criteria 1 and 3 stay open. Criterion 2 (per-machine baseline with identity) holds for this machine only.

### Design Notes

- This story is left open on purpose. No budget number is changed without the owner's measurement, and this
  container is not a reference machine.
- Only the numbers the owner's runs support may change. The budget table keeps its existing rows and provenance column.

### Dependencies

- Blocked 2026-11-25: the analytics CMRR case runs at 71 to 85 ms against its 50 ms budget. The owner has to decide whether to raise the budget or accept the cost; no budget was changed.
- Decided 2026-11-25 by the owner: the cost is accepted. The analytics CMRR case (71 to 85 ms) stays over its 50 ms budget and the budget is not raised. This clears that blocker only; the reference runs of STORY-0201 still block this story.
Blocked on the owner's machine hygiene and decisions: `STORY-0201` (`TASK-0278`, `TASK-0279`) is now `done`, leaving the controlled-hygiene 10-run idle-spread measurement (`scripts/bench-spread.sh` with root `performance` governor, boost disabled, SMT off, idle load; `EPIC-067` Open Questions) and owner approval before updating provisional budgets. Unblocks when those owner-hygiene runs and decisions exist.

- Decided 2026-11-29 by the owner: a per-case regression floor from each case's measured spread replaces the single 5%
  floor. Still open: the 10-run idle-spread measurement on the owner's machine (root governor, boost off, SMT off), which sets
  each case's floor. The story stays `in_progress` until those runs exist.

### Open Questions

- Whether the owner's machine should be the only reference, or whether a second machine gets its own baseline table.
- Measured 2026-12-01 on an idle machine (SMT off, governor performance, turbo off): `fsrs_schedule_100k` 10 runs, mean 11.0881 ms, cv 0.52%, spread 1.68% (`docs/benchmarks/spread-fsrs-2026-12-01/result.md`). The other cases still need their own spread runs before their floors change. Awaiting the owner's decision on the provisional budgets.
- Measured 2026-12-24/25 on the Windows reference machine `LODEGO_PROPT-IT` (`docs/hardware-profile-windows-ref.md`, Balanced power scheme, `rustc 1.99.1`): recorded full baselines for `studyfrog-srs`, `studyfrog-rehearsal`, `studyfrog-graph`, `studyfrog-i18n`, and `studyfrog-report` in `docs/guides/BENCHMARKING.md` ("Windows reference machine baseline"). Still open: Linux `homebox-ref` 10-run idle-spread runs for the remaining 27 cases under controlled hygiene.
- Measured 2026-12-25 in WSL 2 `Ubuntu` (`6.18.33.2-microsoft-standard-WSL2`, `no-cpufreq`): `fsrs_schedule_100k` (10 runs, mean `6.9729 ms`, cv `8.59%`, spread `29.29%`) and `sm2_schedule_100k` (10 runs, mean `1.7242 ms`, cv `11.72%`, spread `41.39%`). Confirms bare-metal `homebox-ref` hygiene is still required for setting regression floors.

### Proposed resolution for open question (2026-12-25)

- **Per-machine baselines:** Keep separate baseline tables per machine (`homebox-ref` Linux and `LODEGO_PROPT-IT` Windows in `docs/guides/BENCHMARKING.md`); never compare numbers across machines. Keep the 5% default floor for the 27 unmeasured cases until controlled-hygiene `homebox-ref` spread runs are added.
- Measured 2026-12-26 on `LODEGO_PROPT-IT` (Balanced power scheme, `rustc 1.99.1`): `studyfrog-slm --bench compare` (`score a 30-word answer, lexical`) median **`146.03 µs`** (`[124.84, 170.24]` µs, >1,000× under `< 150 ms` budget), completing the Windows reference baseline table in `docs/guides/BENCHMARKING.md`.
