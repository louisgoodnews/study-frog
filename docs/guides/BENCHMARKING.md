# Benchmarking

Tool: `criterion`, in each crate's `benches/`. Profile before optimising (`perf`, `cargo flamegraph`).

Budgets are **UX thresholds** (DEC-0006, accepted 2026-12-01; the rules are in "Budgets, baselines and floors" below).
The numbers were first derived from interaction-time reasoning; the measured medians on the reference machine are
recorded beside them in that section, and no budget was changed by DEC-0006.

| Hot path | Crate | Budget (UX threshold) | Why this number | Measured in |
|---|---|---|---|---|
| Rehearsal loop step | rehearsal | < 10 us per transition (measured 23 ns) | negligible next to a 16.6 ms frame; keeps run logic off the critical path | TASK-0035 (done) |
| FSRS scheduling | srs | 100k cards < 10 ms (was 50 ms) | a full-vault reschedule should not be perceptible; tightened after measuring | TASK-0019 (done) |
| Markdown parse + index | md/store | 10k notes cold index < 3 s (measured 0.57 s) | startup on a large vault stays under a few seconds | TASK-0028 (done) |
| SLM comparison | slm | p95 < 150 ms for 30 words (CPU) | interactive feedback threshold (about 100-200 ms feels immediate to a user) | TASK-0050 |
| Graph layout + projection | graph | 5k nodes, 10k edges: < 8 ms per frame, zero allocation (measured 4.0 ms, 0 allocs) | half of the 16.6 ms frame budget, leaving the rest for painting | TASK-0043 (done) |
| Analytics (EPIC-034): survival, chronotype, fatigue, leeches | report | < 50 ms each on 100k reviews | the reports screen computes them all on open (docs/specs/reports.md) | STORY-0107, 0102-0104 |
| Simulated forecast (EPIC-034) | report | 5,000 cards, 365 days, 16 futures < 50 ms | computed with the reports on open | STORY-0105 |
| Workload against retention (CMRR) | report | 5,000 cards, 12 targets, 180 days < 50 ms | computed with the reports on open | STORY-0106 |
| PDF: structure / all text / one page's words / draw one page, 500 pages | pdf | < 50 ms / < 2 s / < 100 ms / < 50 ms | opening must feel instant, a first scan of a big PDF is a background pass, turning a page and drawing it stay under a tenth of a second | TASK-0122 (done) |

Rules: commit baselines with `--save-baseline`; PRs touching a hot path report the diff;
introduce `smallvec`/`ahash`/`bumpalo` only with a before/after number in the commit message.
Allocation counting is not automated: a counting global allocator needs `unsafe`, which is forbidden workspace-wide. Use `dhat` (heap profiling) when a profile points at the allocator.

## Budgets, baselines and floors (DEC-0006, STORY-0203)
Three uses are kept apart (`docs/decisions/DEC-0006-benchmark-budgets-and-regression-floors.md`):

1. **Budget = UX threshold.** Each budget above is an absolute limit on what the user perceives. It changes only by a
   recorded decision with its reason. A budget is not raised to fit a measured number.
2. **Baseline = the median of runs 2 to 4 on the reference machine,** recorded with the identity of each run (below).
   Run 1 (`docs/benchmarks/reference-1.0.0/`, 14 busy processes) is kept as recorded data and is not used for any verdict.
3. **Regression floor = per case: max(5%, 3 x spread),** where the spread is that case's 10-run idle spread. A case with
   no measured spread keeps the default 5% floor, and that floor is unmeasured.

**Machine identity.** All three runs: `homebox-ref` (ADR 0014 reference), Intel Core i5-10210U @ 1.60 GHz, 8 logical
CPUs, kernel 7.3.5-arch1-1, rustc 1.99.1, governor `powersave`, turbo `enabled`, SMT `on`. Per run, from each folder's
`machine.txt`:

| Run | Folder | Commit | Dirty files | Load (1 min) | Busy processes over 10% | Taken (UTC) |
|---|---|---|---|---|---|---|
| 2 | `docs/benchmarks/release-1.0.0/` | 76461b6 | 3 | 1.15 | 1 | 2026-11-24 19:55 |
| 3 | `docs/benchmarks/repeat-1.0.0/run3/` | 5b8d8d8 | 2 | 1.98 | 1 | 2026-11-24 21:31 |
| 4 | `docs/benchmarks/repeat-1.0.0/run4/` | 5b8d8d8 | 3 | 1.77 | 1 | 2026-11-24 22:06 |

**Budget verdicts on the baseline (medians of runs 2 to 4, pooled per case as in DEC-0006).** Every budget is kept.

| Case | Budget (UX threshold) | Baseline median | Verdict | Floor |
|---|---|---|---|---|
| `fsrs_schedule_100k` | < 10 ms | 6.52 ms | within (35% headroom) | **5.04%** (measured, see below) |
| `vault_cold_reindex` (10k notes) | < 3 s | 1177 ms | within | 5% (unmeasured) |
| `graph_layout_step` (5k nodes) | < 8 ms | 8.55 ms | **over by 7%**; perf task to be opened | 5% (unmeasured) |
| `rehearsal_run_1000` (2001 steps) | < 10 us per step | 75.5 us (about 38 ns per step) | within | 5% (unmeasured) |
| `report_retention` | < 50 ms | 0.84 ms | within | 5% (unmeasured) |
| `report_latency` | < 50 ms | 2.65 ms | within | 5% (unmeasured) |
| `report_backtest` | < 50 ms | 14.3 ms | within | 5% (unmeasured) |
| `report_familiarity` (10k items) | < 20 ms | 11.1 ms | within | 5% (unmeasured) |
| `analytics_survival` | < 50 ms | 15.6 ms | within | 5% (unmeasured) |
| `analytics_chronotype` | < 50 ms | 7.8 ms | within | 5% (unmeasured) |
| `analytics_fatigue` | < 50 ms | 8.2 ms | within | 5% (unmeasured) |
| `analytics_leeches` | < 50 ms | 1.74 ms | within | 5% (unmeasured) |
| `analytics_confusion` | < 50 ms | 6.75 ms | within | 5% (unmeasured) |
| `analytics_forecast_365` (5,000 cards, 16 futures) | < 50 ms | 48.35 ms | within (97% of budget) | 5% (unmeasured) |
| `analytics_cmrr` (5,000 cards, 12 targets, 180 days) | < 50 ms | **103.0 ms** | **over by 2.1 times**; the 2026-11-25 owner acceptance was given on 71 to 85 ms and must be re-confirmed | 5% (unmeasured) |
| `pdf_info` (500 pages) | < 50 ms | 10.2 ms | within | 5% (unmeasured) |
| `pdf_all_text` (500 pages) | < 2 s | 834 ms | within | 5% (unmeasured) |
| `pdf_page_words` (one page) | < 100 ms | 128 ms | **over by 28%**; the cause is a re-parse of the document on each call (see PDF support) | 5% (unmeasured) |
| `pdf_render_1x` (one page) | < 50 ms | 31.4 ms | within | 5% (unmeasured) |
| `slm_lexical_30` (semantic p95 budget) | p95 < 150 ms | not run on the reference in these runs; last recorded 24.7 ms (0.6.0 release test, another machine) | kept, not re-measured on the reference | n/a (no spread) |

The 19 budgeted cases with a reference median: 16 within, 3 over (graph layout, CMRR, PDF page words). The three misses
are recorded here and the budgets are not raised.

**Floor rule.** `floor = max(5%, 3 x spread)` per case. `fsrs_schedule_100k` has a 10-run idle spread of 1.68%
(`docs/benchmarks/spread-fsrs-2026-12-01/result.md`), which gives max(5%, 5.04%) = **5.04%**. That run used the hygiene
regime (SMT off, turbo off, governor `performance`), whose mean is 11.09 ms, not the 6.52 ms of the baseline regime, so
the 5.04% is provisional until the case is re-measured in the baseline regime. The other 27 cases have no measured spread:
their floor is the 5% default and is **unmeasured**. Their 10-run spreads, in the baseline regime, are still open
(STORY-0203, criterion 3).

## Windows reference machine baseline (`LODEGO_PROPT-IT`, 2026-12-24/25)

Machine identity: `LODEGO_PROPT-IT` ([hardware-profile-windows-ref.md](../hardware-profile-windows-ref.md)), Intel Core Ultra 7 255U (12 cores / 14 logical), 15.51 GiB RAM, Windows 11 Pro Build 26300, Balanced power scheme, `rustc 1.99.1`. Criterion medians recorded beside the UX thresholds (not pooled with Linux `homebox-ref`):

| Case | Budget (UX threshold) | `LODEGO_PROPT-IT` median | 95% CI | Verdict |
|---|---|---|---|---|
| `fsrs_schedule_100k` | < 10 ms | **17.03 ms** | `[16.56, 17.54]` ms | over (Balanced) |
| `sm2_schedule_100k` | n/a | **2.48 ms** | `[2.41, 2.55]` ms | — |
| `rehearsal/run_through_1000_items_2001_steps` | < 10 us/step | **192.15 µs** (~96 ns/step) | `[183.61, 200.14]` µs | within |
| `rehearsal/build_queue_10k_spaced` | n/a | **1.21 ms** | `[1.12, 1.29]` ms | — |
| `rehearsal/build_queue_10k_shuffled` | n/a | **201.22 µs** | `[168.76, 233.38]` µs | — |
| `rehearsal/build_queue_10k_hardest_first` | n/a | **2.46 ms** | `[2.43, 2.49]` ms | — |
| `rehearsal/build_queue_10k_lowest_retrievability` | n/a | **2.22 ms** | `[2.19, 2.25]` ms | — |
| `graph_5k/layout_step` | < 8 ms | **15.28 ms** | `[14.34, 16.26]` ms | over (Balanced) |
| `graph_5k/project` | n/a | **4.10 µs** | `[3.93, 4.31]` µs | — |
| `i18n/lookup_per_frame/1_keys` | n/a | **42.24 ns** | `[39.43, 44.93]` ns | — |
| `i18n/lookup_per_frame/100_keys` | n/a | **6.41 µs** | `[6.07, 6.75]` µs | — |
| `i18n/lookup_per_frame/450_keys` | n/a | **26.43 µs** | `[25.19, 27.83]` µs | — |
| `analytics_survival` (103,596 reviews) | < 50 ms | **7.51 ms** | `[7.46, 7.56]` ms | within |
| `analytics_chronotype` | < 50 ms | **6.98 ms** | `[6.27, 7.71]` ms | within |
| `analytics_fatigue` | < 50 ms | **5.71 ms** | `[5.16, 6.30]` ms | within |
| `analytics_leeches` (16,000 items) | < 50 ms | **842.04 µs** | `[828.82, 858.35]` µs | within |
| `analytics_confusion` (400 lapsing items) | < 50 ms | **3.19 ms** | `[3.17, 3.20]` ms | within |
| `analytics_forecast_90` (5k, 90d, 16 futures) | n/a | **9.40 ms** | `[9.35, 9.45]` ms | — |
| `analytics_forecast_365` (5k, 365d, 16 futures) | < 50 ms | **25.01 ms** | `[24.93, 25.10]` ms | within |
| `analytics_cmrr` (5k, 12 targets, 180d, 4 futures) | < 50 ms | **54.94 ms** | `[54.71, 55.17]` ms | over (~10%) |
| `report_retention` (103,596 reviews) | < 50 ms | **390.17 µs** | `[387.87, 392.59]` µs | within |
| `report_latency` | < 50 ms | **1.28 ms** | `[1.28, 1.29]` ms | within |
| `report_backtest` | < 50 ms | **6.47 ms** | `[6.43, 6.50]` ms | within |
| `report_familiarity` (10k items × 25 events) | < 20 ms | **5.19 ms** | `[5.17, 5.22]` ms | within |
| `vault_10k/scan_parse_only` (NTFS) | n/a | **34.04 s** | `[4.51, 76.75]` s | high variance |
| `vault_10k/cold_reindex` (10k notes, NTFS) | < 3 s | **6.17 s** | `[5.88, 6.54]` s | over (NTFS) |
| `vault_10k/warm_reindex_no_changes` (NTFS) | n/a | **319.82 ms** | `[306.76, 335.18]` ms | — |
| `pdf_500_pages/info` | < 50 ms | **12.14 ms** | `[11.51, 12.79]` ms | within |
| `pdf_500_pages/all_text` | < 2 s | **1.40 s** | `[1.28, 1.53]` s | within |
| `pdf_500_pages/page_text_with_words` | < 100 ms | **301.95 ms** | `[251.73, 341.00]` ms | over (re-parse) |
| `pdf_500_pages/render_one_page_at_1x` | < 50 ms | **31.73 ms** | `[29.42, 34.66]` ms | within |
| `pdf_500_pages/render_one_page_at_2x` | n/a | **48.63 ms** | `[43.20, 53.82]` ms | — |
| `pdf_500_pages/render_one_thumbnail` | n/a | **15.94 ms** | `[15.28, 17.01]` ms | — |
| `pdf_500_pages/parse_document_only` | n/a | **3.90 ms** | `[3.59, 4.16]` ms | — |
| `pdf_500_pages/reverse_all_pages` | n/a | **178.49 ms** | `[161.69, 214.99]` ms | — |
| `slm/score a 30-word answer, lexical` | p95 < 150 ms | **146.03 µs** | `[124.84, 170.24]` µs | within (>1,000× headroom) |
| `render_20_pages/fresh_cache_per_page` | n/a | **523.95 ms** | `[505.82, 546.05]` ms | — |
| `render_20_pages/shared_cache` | n/a | **519.20 ms** | `[488.80, 552.97]` ms | — |

### WSL 2 `Ubuntu` spread check (`6.18.33.2-microsoft-standard-WSL2`, 2026-12-25)

Measured with `scripts/bench-spread.sh` (`no-cpufreq` — virtualized kernel without bare-metal governor/boost/SMT control, so recorded for reference and **not** used to replace bare-metal `homebox-ref` regression floors):

| Case | Runs | Mean | CV | Spread |
|---|---:|---:|---:|---:|
| `fsrs_schedule_100k` | 10 | **6.9729 ms** | 8.59% | 29.29% |
| `sm2_schedule_100k` | 10 | **1.7242 ms** | 11.72% | 41.39% |

## Reference run on the 1.0.0 reference machine, run 1 (2026-11-24, TASK-0278, STORY-0201, STORY-0203)
Run 1 only, superseded for verdicts by the baseline above (runs 2 to 4). Kept as recorded.
Machine (ADR 0014 names it the reference machine; identity in `docs/benchmarks/reference-1.0.0/machine.txt`): Intel Core
i5-10210U @ 1.60 GHz, 8 logical CPUs, Linux 7.3.5, rustc 1.99.1, commit `ec88f3e`. Hygiene not met: governor `powersave`,
turbo enabled, SMT on, 14 processes above 10% CPU, two uncommitted files. Run: `scripts/bench-reference.sh homebox-ref <out> 5`
(each case 5 invocations, 10 when the spread of the 5 exceeds 5%). The 28 medians are in `docs/benchmarks/reference-1.0.0/*.ns`.

| Bench | Median | Spread (runs) | Budget | Status |
|---|---|---|---|---|
| `fsrs_schedule_100k` | 4.86 ms | 2.1% (5) | < 10 ms | within |
| `sm2_schedule_100k` | 1.07 ms | 2.3% (5) | n/a | |
| `vault_10k` scan + parse | 235 ms | 4.9% (5) | n/a | |
| `vault_10k` cold reindex | 847 ms | 1.5% (5) | < 3 s | within |
| `vault_10k` warm reindex | 77.2 ms | 29.6% (10) | n/a | noisy |
| `graph_5k` layout step | 7.00 ms | 2.6% (5) | < 8 ms | within, close to the limit |
| `graph_5k` projection | 2.0 us | 13.3% (10) | n/a | |
| rehearsal, 1000 items (2001 steps) | 72.9 us (about 36 ns per step) | 60.3% (10) | < 10 us per step | within |
| rehearsal queue 10k spaced / shuffled / hardest / lowest | 0.89 / 0.11 / 1.10 / 0.86 ms | 3.4 / 10.0 / 9.1 / 18.5% | n/a | |
| reports: retention / latency / backtest (103k reviews) | 0.70 / 2.13 / 11.0 ms | 3.1 / 3.6 / 16.2% | < 50 ms | within |
| reports: familiarity (10k items) | 8.65 ms | 1.9% (5) | < 20 ms | within |
| analytics: survival / chronotype / fatigue / leeches / confusion | 12.2 / 6.0 / 6.3 / 1.4 / 5.6 ms | 2.4 / 4.4 / 27.9 / 45.4 / 39.8% | < 50 ms | within |
| analytics: forecast, 5,000 cards, 365 days, 16 futures | 39.6 ms | 3.5% (5) | < 50 ms | within |
| analytics: CMRR, 5,000 cards, 12 targets, 180 days | **84.8 ms** | 1.8% (5) | < 50 ms | **over budget on this machine** |
| `pdf_500_pages` info / all text / one page's words / render 1x | 3.3 ms / 653 ms / 92 ms / 9.4 ms | 3.9 / 41.8 / 3.4 / 9.4% | < 50 ms / < 2 s / < 100 ms / < 50 ms | within (words close to limit) |
| `slm_lexical_30` | 21.6 us | 4.7% (5) | semantic p95 < 150 ms (not run here) | n/a |

Spread rule (EPIC-067): 12 of 28 cases are still above 5% after the run (the 12 were extended to 10 invocations): `analytics_leeches` 45.4%,
`rehearsal_run_1000` 60.3%, `pdf_all_text` 41.8%, `analytics_confusion` 39.8%, `vault_warm_reindex` 29.6%, `analytics_fatigue` 27.9%,
`report_backtest` 16.2%, `rehearsal_queue_lowest` 18.5%, `graph_project` 13.3%, `rehearsal_queue_shuffled` 10.0%, `rehearsal_queue_hardest`
9.1%, `pdf_render_1x` 9.4%. The rule does not hold on this machine yet. The budgets are not changed here: the CMRR miss and the noise
are recorded for the owner's decision (STORY-0203). Interleaved paired runs (TASK-0279) are still open.

## Release 1.0.0 check (2026-11-24, TASK-0282, STORY-0202)
Steps (RELEASING step 3, and the regression check before a tag): (1) `cargo bench --workspace` on the reference machine, idle;
(2) `scripts/bench-reference.sh <label> <out> 5` on the release commit; (3) `scripts/bench-compare.sh <baseline.ns> <new.ns>` for each
case; a `regression` verdict blocks the tag unless the owner accepts it in writing.

- `cargo bench --workspace` (commit 76461b6, one busy process): the figures agree with the reference run of the same code
  (`docs/benchmarks/reference-1.0.0/`): FSRS 100k 4.46 ms, SM-2 1.03 ms, graph layout step 6.14 ms, PDF info 3.2 ms, cold reindex 822 ms,
  warm reindex 67 ms, rehearsal run-through 52 us, reports retention 0.60 ms, latency 1.85 ms, familiarity 7.9 ms, CMRR 71 ms (over the
  50 ms budget, as before). No baseline table row changed.
- Release reference run (`docs/benchmarks/release-1.0.0/`, same code, machine state changed after a container restart: 1 busy process,
  load 1.1, against 14 busy processes in the first run): `bench-compare` gives `regression` for 16 of 28 cases with effect sizes of 17%
  to 238% (for example `pdf_info` 3.1x, `pdf_render_1x` 3.4x), and `no-change` for 12. The code under test did not change between the two
  runs, so the verdict is not a code regression, but it is not explained either. Verdict: **regression, not accepted**. The tag is held
  until the owner accepts it in writing or a repeat run clears it.

### Repeat runs (owner decision, 2026-11-24)
Two more full reference runs were taken on the same commit (5b8d8d8 code, `docs/benchmarks/repeat-1.0.0/`):
- Run 3 and run 4 agree with each other: `bench-compare` gives `no-change` for all 28 cases, including every case against run 2.
  Runs 2 to 4 were taken after the container restart, and the machine is now steady at that level.
- Against run 1 (taken before the restart, 14 busy processes) run 4 gives `regression` for 17 of 28 cases (effect +16% to +35%
  typically, `pdf_info` +209%, `pdf_render_1x` +227%) and `no-change` for 11. The `cargo bench --workspace` figures also match
  runs 2 to 4, not run 1. Cause is not established: the machine state changed, and the code under test did not.
- Spread rule after 10 runs (run 4): 5 cases still above 5% (`pdf_render_1x` 13.2%, `pdf_info` 9.2%, `rehearsal_queue_lowest` 9.9%,
  `rehearsal_queue_shuffled` 7.4%, `graph_project` 6.9%). Run 3 had 6 such cases. The rule does not hold yet.
- Verdict: the regressions against run 1 persist after repeated runs. The tag is not made (owner instruction).

## Release 0.1.0 check (2026-10-31)
Run on the same machine (i9-11900K), release profile, each crate's benchmark on its own at low priority (running
`cargo bench --workspace` at once overloaded the machine). Every hot path is within its budget:

| Bench | Result | Budget |
|---|---|---|
| `fsrs_schedule_100k` | 2.86 ms | < 10 ms |
| `sm2_schedule_100k` | 0.69 ms | n/a |
| `vault_10k` scan + parse | 120 ms | n/a |
| `vault_10k` cold reindex | 247 ms | < 3 s |
| `vault_10k` warm reindex | 18.6 ms | n/a |
| `graph_5k` layout step | 4.0 ms | < 8 ms |
| `graph_5k` projection | 1.7 us | n/a |
| comparison latency (language model, release test) | p50 30.2 ms, p95 33.9 ms | p95 < 150 ms |

**0.3.0 release run (2026-11-03, a slower machine than the baselines above):** every bench ran about 2x slower than the
table, including ones whose code did not change (`sm2_schedule_100k` 1.53 ms, was 0.69 ms). Measured: `fsrs_schedule_100k`
6.6 ms (budget < 10 ms), `vault_10k` cold reindex 1.04 s (< 3 s), warm 122 ms, `graph_5k` layout step **8.9 ms (budget
< 8 ms)** and projection 2.7 us, rehearsal queues of 10k items 0.16 to 1.3 ms. The graph budget is missed on this machine
only; `studyfrog-graph` has not changed since M4, so no regression is claimed, but it was not re-measured on the
baseline machine. The language-model latency test was not run (model not installed).

The rehearsal and report benchmarks ran to completion (rehearsal steps 33 us to 570 us per case, reports 0.36 ms to
6.2 ms); their cases are named in the crates' `benches/`.

## Recorded baselines
Machine: Intel i9-11900K @ 3.5 GHz, 16 threads, Linux, rustc 1.99.1, release profile (criterion `--save-baseline m1`).

| Date | Bench | Result | Per item |
|---|---|---|---|
| 2026-10-30 | `fsrs_schedule_100k` (`next_state` + `interval_days`) | 2.93 ms | about 29 ns |
| 2026-10-30 | `sm2_schedule_100k` (`sm2_next`) | 0.72 ms | about 7 ns |

Re-run with `cargo bench -p studyfrog-srs --bench scheduling -- --baseline m1`.

10k-note vault (about 1.5 KB per note, 100 stacks, in-memory DB; `cargo bench -p studyfrog-store --bench vault -- --baseline m2`). Noisy at 10 samples (about +/-10%):

| Date | Bench | Result |
|---|---|---|
| 2026-10-30 | `scan_parse_only` | 282 ms (about 28 us per note) |
| 2026-10-30 | `cold_reindex` (scan + parse + SQL) | 571 ms |
| 2026-10-30 | `warm_reindex_no_changes` (stat 10k files + read index) | 43 ms |

Rehearsal (`cargo bench -p studyfrog-rehearsal --bench rehearsal -- --baseline m3`):

| Date | Bench | Result |
|---|---|---|
| 2026-10-30 | 1000 items flipped and rated (2001 steps) | 46.4 us (about 23 ns per step) |
| 2026-10-30 | `build_queue` 10k candidates, spaced | 337 us |
| 2026-10-30 | `build_queue` 10k candidates, shuffled | 82 us |
| 2026-10-30 | `build_queue` 10k candidates, hardest first | 1.08 ms |
| 2026-10-30 | `build_queue` 10k candidates, lowest retrievability | 3.9 ms |

Graph (`cargo bench -p studyfrog-graph --bench layout -- --baseline m4`; 5,000 nodes, 10,000 edges):

| Date | Bench | Result |
|---|---|---|
| 2026-10-30 | `layout_step` | 3.98 ms |
| 2026-10-30 | `project` | 1.8 us |

Reports (`cargo bench -p studyfrog-report`; a simulated history of 103,596 reviews; budget: each under 50 ms):

| Date | Bench | Result |
|---|---|---|
| 2026-10-30 | retention curve over all reviews | 0.38 ms |
| 2026-10-30 | latency percentiles and histogram, one sample per review | 1.3 ms |
| 2026-10-30 | backtest: replay 103k reviews, estimate the model, forecast, compare | 6.6 ms |

Answer comparison (`cargo bench -p studyfrog-slm`): 21 us per comparison with the lexical runtime; the semantic
runtime is measured by `cargo test --release -p studyfrog-candle -- --nocapture` (p95 about 75 ms, budget 150 ms).

### Profiling pass (M8, 2026-10-30)
Every benchmark of the workspace, run alone on the reference machine (`cargo bench --workspace`):

| Bench | Result | Budget |
|---|---|---|
| rehearsal: 1000 items flipped and rated (2001 steps) | 39 us (about 20 ns per step) | under 10 us per step |
| rehearsal: `build_queue` 10k spaced / shuffled / hardest first | 0.29 ms / 0.08 ms / 0.69 ms | none set |
| rehearsal: `build_queue` 10k lowest recall | 3.39 ms before, **0.47 ms after** | none set |
| srs: FSRS 100k cards / SM-2 100k cards | 3.4 ms / 0.85 ms | under 10 ms |
| store: scan+parse / cold index / warm re-index, 10k notes | 205 ms / 437 ms / 36 ms | cold index under 3 s |
| graph: layout step / projection, 5k nodes | 4.9 ms / 2 us | under 8 ms |
| slm: lexical comparison of 30 words | 15 us | semantic p95 under 150 ms (measured 75 ms) |
| report: retention / latency / backtest, 103k reviews | 0.44 / 1.5 / 8.2 ms | under 50 ms |

All inside their budgets. The one hot spot was the lowest-recall order, whose comparator computed a `powf` twice
per comparison; computing the recall once per item made it 7 times faster. Numbers wobble by 10 to 25 % between
runs on this shared machine (the graph step read 4.0 ms in M4 and 4.9 ms now). `perf` is not installed here, so
the pass used the benchmarks and the structure of the code, not a sampling profile.

Allocation: `crates/studyfrog-graph/tests/allocs.rs` uses `dhat` as the test binary's global allocator and asserts
0 allocations over 50 frames. This is the safe way to count allocations (no `unsafe` in our code).


## PDF support (2026-10-31, TASK-0122)
`cargo bench -p studyfrog-pdf --bench pdf` generates a 500-page file (40 lines of text per page) and measures:

| Bench | Result | Budget |
|---|---|---|
| `info` (page sizes, outline, properties) | 2.1 ms | under 50 ms |
| `all_text` (text of 500 pages, for the index) | 374 ms (0.75 ms per page) | under 2 s |
| `page_text_with_words` (one page with word boxes) | 51.7 ms | under 100 ms |
| `render_one_page_at_1x` | 6.0 ms | under 50 ms |
| `reverse_all_pages` (rewrite all 500 pages in reverse) | 25.5 ms | none set |

`page_text_with_words` is dominated by parsing the whole document again for each call; if turning pages ever feels slow
on very large files, keep the parsed document in the worker. Drawing was measured with the 8 ms median per page found in
the library spike (`docs/research/pdf-library-spike.md`) on real documents.

Familiarity (`cargo bench -p studyfrog-report --bench reports -- familiarity`; 10 000 items with 20 ratings and 5 views each; budget: 20 ms): 7.3 ms (2026-11-02).

## Release 0.5.0 check (2026-11-08)
Each crate's benchmark on its own at low priority, release profile, on the development machine (not otherwise idle: a
build and the gate had just run). Every hot path is within its budget:

| Bench | Result | Budget |
|---|---|---|
| `fsrs_schedule_100k` | 3.19 ms | < 10 ms |
| `sm2_schedule_100k` | 0.80 ms | n/a |
| `vault_10k` scan + parse | 181 ms | n/a |
| `vault_10k` cold reindex | 564 ms | < 3 s |
| `vault_10k` warm reindex | 53 ms | n/a |
| `graph_5k` layout step | 4.13 ms | < 8 ms |
| `graph_5k` projection | 1.8 us | n/a |
| rehearsal queues of 10k items | 0.08 to 0.62 ms | n/a |
| PDF, 500 pages: structure / all text / one page's words / draw one page | 1.9 ms / 360 ms / 52 ms / 5.8 ms | < 50 ms / < 2 s / < 100 ms / < 50 ms |
| PDF: draw one page at 2x / one thumbnail / parse the document only | 8.3 ms / 3.1 ms / 0.59 ms | n/a |
| comparison latency (language model, release test) | p50 28.9 ms, p95 31.0 ms | p95 < 150 ms |

The last three PDF rows were added for STORY-0085: re-parsing the document on every render costs about a tenth of a
render, so keeping a parsed document between renders was not built.


## Analytics (EPIC-034)
`cargo bench -p studyfrog-report --bench analytics` (simulated history of 103,596 reviews: 400 days, 40 new items a day,
seed 1; release profile, this machine, criterion with 3 s measurement):

| Date | Bench | Result | Budget |
|---|---|---|---|
| 2026-11-08 | survival report (replay, tiers, fit) | 5.2 ms | < 50 ms |
| 2026-11-08 | chronotype of every review and answer time | 3.3 ms | < 50 ms |
| 2026-11-08 | fatigue report of one sample per review | 2.8 ms | < 50 ms |
| 2026-11-08 | leeches of every item (16,000 items) | 0.7 ms | < 50 ms |
| 2026-11-08 | confusion pairs of 400 lapsing items | 3.0 ms | < 50 ms |
| 2026-11-08 | forecast of 5,000 cards, 90 days, 16 futures | 7.9 ms | < 50 ms |
| 2026-11-08 | forecast of 5,000 cards, 365 days, 16 futures | 21.0 ms | < 50 ms |
| 2026-11-08 | cmrr of 5,000 cards, 12 targets, 180 days, 4 futures | 45.4 ms | < 50 ms |

## Release 0.6.0 check (2026-11-09)
Each crate's benchmark on its own at low priority, release profile, on the development machine. The first pass ran while
the machine was busy (load average about 9, another project compiling); the one number that missed its budget there was run
again alone (see below). Every hot path is within its budget:

| Bench | Result | Budget |
|---|---|---|
| `fsrs_schedule_100k` | 2.71 ms | < 10 ms |
| `sm2_schedule_100k` | 0.70 ms | n/a |
| `vault_10k` scan + parse / cold reindex / warm reindex | 118 ms / 384 ms / 35 ms | cold < 3 s |
| `graph_5k` layout step / projection | 3.63 ms / 1.6 us | < 8 ms |
| rehearsal queues of 10k items | 0.06 to 0.56 ms | n/a |
| PDF, 500 pages: structure / all text / one page's words / draw one page | 5.9 ms / 300 ms / 45 ms / 8.1 ms | < 50 ms / < 2 s / < 100 ms / < 50 ms |
| PDF: draw at 2x / one thumbnail / parse the document only | 9.5 ms / 7.8 ms / 0.52 ms | n/a |
| survival report (true retention, tier curves, fit) | 6.7 ms | see the analytics budgets above |
| chronotype / fatigue report | 3.3 ms / 2.7 ms | see the analytics budgets above |
| leeches of every item / confusion pairs of 400 lapsing items | 0.69 ms / 3.0 ms | see the analytics budgets above |
| forecast of 5,000 cards: 90 days / 365 days, 16 futures | 8.0 ms / 21.0 ms | see the analytics budgets above |
| workload against retention (CMRR), 5,000 cards, 12 targets, 180 days | 45.2 to 45.5 ms alone (57.7 ms in the busy first pass) | < 50 ms |
| comparison latency (language model, release test) | p50 24.4 ms, p95 24.7 ms | p95 < 150 ms |

The CMRR simulation is the closest to its budget (about 10 % under it on a quiet machine, over it on a loaded one); it
runs once when the Reports screen is built, so a loaded machine makes the report slower to appear, not the app slower.


## Paired runs and screen timing (EPIC-067, TASK-0279, TASK-0284)
- `scripts/bench-paired.sh` runs one case of two builds alternately (A, B, A, B, ...) so machine drift hits both equally. Its header gives the arguments and the result folder. Its `<slug>-A.ns` and `<slug>-B.ns` files feed `scripts/bench-compare.sh`. Note: when `/tmp` is on a separate filesystem (`tmpfs`) from the repository, set `TMPDIR` on the repository's filesystem when passing git refs (for `git clone --local` hardlinks), or pass pre-built executable paths directly.
- Frame-budget tests of the PDF viewer (`crates/studyfrog-ui/tests/pdf_frame_time.rs`, the two tests marked `#[ignore]`) assert 60 fps budgets, so they run only on an idle machine: `cargo test -p studyfrog-ui --test pdf_frame_time -- --ignored` with the load (`uptime`) under 2. The gate runs the rest of the file.
- Other wall-clock budget tests (`review_plan` 10k planning, `query_speed`, `highlight`, `replay`, `library_table`, `stack_roadmap`) are `#[ignore]`d the same way: run `cargo test --workspace -- --ignored` on an idle machine (load under 2). Hang guards (timeouts that stop a runaway script or PDF parse) stay in the gate.
- `scripts/gen-vault-10k.sh` writes a seeded 10,000-note scratch vault, and `scripts/bench-screens.sh` / `scripts/bench-frame-time.sh` time a scripted visit of the rehearsal card, the reports screen and the console through `studyfrog ctl`. Both screen steps need a running window; the header of each script says what the numbers do and do not include.

### Scripted visit with the first-run wizard (TASK-0376)
- `scripts/bench-frame-time.sh` visits four screens in each pass: the first-run wizard, the rehearsal card, the reports screen and the console. The wizard visit opens it (`wizard start`), moves through its steps (`wizard step goto local_model|remote_provider|minilm|summary`, then back one step), and closes it (`wizard finish`). It only moves between steps: no download starts from it (DEC-0053), so the visit never touches the network.
- The capture files every frame drawn while the wizard covers the screen under the screen name `wizard`, so `summary.txt` and `summary.csv` have a `wizard` row with median, p95 and worst. A binary built before that label existed files the wizard's frames under the screen beneath, so it has no `wizard` row.
- Each pass closes its own window with `ctl ui click "Exit StudyFrog"` after the last visit, and the capture is written on that normal exit. No person is needed at the window.
- What a counting run needs: the reference machine `homebox-ref` (ADR 0014), a logged-in desktop session (`DISPLAY=:0` with the session's `XAUTHORITY`, reachable over SSH), a pre-warmed app home (its `config/app.toml` has `first_run=false`, as in the 1.4.0 baseline below), and a release binary built from the commit under test, passed as `STUDYFROG_BIN`. A run on any other machine, or in a container with a virtual display, is a dry run: label it with `FRAME_TIME_MACHINE` and do not record its numbers as the baseline.

## Frame-time baseline (1.4.0, STORY-0204, TASK-0284)
Measured on the `ADR 0014` reference machine (`homebox-ref`, Intel Core i5-10210U @ 1.60 GHz, 8 logical CPUs, kernel `7.3.5-arch1-1`, `rustc 1.99.1`, commit `c48dd40d`, `tree_dirty_files=0`) in the live release window (`target/release/studyfrog --frame-times`) on `DISPLAY=:0` via `scripts/bench-frame-time.sh` (3 separate-process passes per run, pre-warmed `app.toml` so `first_run=false`, clean exit via `ctl ui click "Exit StudyFrog"`, `dropped=0` in every pass).

Machine hygiene warnings recorded in `machine-warnings.txt`: CPU governor `powersave` (not `performance`), turbo boost `enabled` (not disabled), 5 processes above 10% CPU (`smt=on`).

### Run 1 — Unmodified 10k-note vault (`docs/benchmarks/frame-time-1.4.0/`)
10,000 notes across 100 stacks, 0 flashcards (`scripts/gen-vault-10k.sh`). All `steps.csv` commands succeeded (`ok=1`, 0 refused steps; `rehearse` queued notes directly).

| Screen | Pass 1 (frames / med / p95 / worst) | Pass 2 (frames / med / p95 / worst) | Pass 3 (frames / med / p95 / worst) |
|---|---|---|---|
| `rehearse` | 354 / 1921 us / 2911 us / 8942 us | 352 / 1858 us / 3006 us / 4511 us | 350 / 1829 us / 2646 us / 4139 us |
| `reports` | 2308 / 864 us / 1891 us / 3617 us | 2301 / 879 us / 1761 us / 5144 us | 2220 / 848 us / 1817 us / 3780 us |
| `console` | 15 / 954 us / 8994 us / 8994 us | 14 / 993 us / 7544 us / 7544 us | 15 / 939 us / 11312 us / 11312 us |
| `home` (setup/nav) | 234 / 581 us / 1165 us / 5257 us | 235 / 580 us / 1419 us / 6080 us | 238 / 630 us / 1450 us / 4885 us |
| `welcome` (startup) | 47 / 448 us / 999 us / 2658 us | 57 / 399 us / 1033 us / 4494 us | 56 / 391 us / 1069 us / 2858 us |

### Run 2 — 10k-note vault + 5 seeded flashcards (`docs/benchmarks/frame-time-1.4.0/cards/`)
Same 10,000-note vault plus 5 flashcards in `stack000` so active rehearsal-card rendering (`setup`, `start`, `flip`, `rate`, `stop`, all `ok=1`) is measured across all 3 passes.

| Screen | Pass 1 (frames / med / p95 / worst) | Pass 2 (frames / med / p95 / worst) | Pass 3 (frames / med / p95 / worst) |
|---|---|---|---|
| `rehearse` | 340 / 1995 us / 2875 us / 4558 us | 350 / 2236 us / 3637 us / 6400 us | 349 / 1860 us / 2917 us / 6955 us |
| `reports` | 2287 / 863 us / 1852 us / 4797 us | 2273 / 871 us / 1800 us / 5572 us | 2253 / 880 us / 1912 us / 3881 us |
| `console` | 12 / 1021 us / 5328 us / 5328 us | 12 / 862 us / 7423 us / 7423 us | 13 / 971 us / 9684 us / 9684 us |
| `home` (setup/nav) | 253 / 649 us / 1677 us / 4548 us | 238 / 607 us / 1512 us / 4623 us | 273 / 684 us / 1304 us / 8356 us |
| `welcome` (startup) | 64 / 436 us / 1019 us / 2771 us | 54 / 428 us / 898 us / 2920 us | 55 / 468 us / 1286 us / 3026 us |

- **Slowest screen (by median):** `rehearse` (1.83–2.24 ms median, 2.65–3.64 ms p95; `console` has a small-sample transient worst/p95 spike of 5.33–11.31 ms over 12–15 frames).
- **What this does NOT cover:** GPU time, compositor and display latency, and input latency. Only UI-thread CPU frame time as observed by `app_ui` is recorded. The frame budget is deferred to the owner's baseline decision (`STORY-0204`).
