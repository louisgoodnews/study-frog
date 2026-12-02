# Idle-machine spread, all benchmark cases (STORY-0203, DEC-0006)

Date: 2026-12-02. Command per case: `scripts/bench-spread.sh <package> <bench> <case> 10`, driven by a
wrapper that starts a case only when the 1-minute load (`/proc/loadavg`) is under 2 and discards a case
whose run window reached 2 (retried in up to three passes).

**Result: 0 of 33 cases measured on this machine in this session. 1 case (FSRS) has an earlier measurement
in a different regime. The protocol could not be met, so no floor below 5% is supported yet.**

## Machine state (not changed by this work)

- Machine: Intel Core i5-10210U (ADR 0014 reference), 8 logical CPUs, kernel 7.3.5-arch1-1.
- SMT: `on` (`/sys/devices/system/cpu/smt/control`). Governor: `powersave`. Turbo: `enabled`
  (`intel_pstate/no_turbo` = 0). This is the baseline regime of DEC-0006, not the hygiene regime of
  `spread-fsrs-2026-12-01`.
- Load before every attempt: 1-minute load under 2 at the start (the gate of the wrapper), window peaks
  between 2.3 and 4.1 in the 10 discarded attempts.

## Why no case could be measured

1. A user-session process, `/usr/bin/appimagelauncherd` (pid 2253), was at 99.8 % of one core in a
   `top` sample taken during the run (`top -bn2`). It is not part of this work and was not stopped.
   With it running, the machine's background 1-minute load sits near 1.0 before any benchmark starts.
2. A single-threaded criterion run adds about 1.0 to the 1-minute load on its own. Background (about 1.0)
   plus the benchmark (about 1.0) gives a load of 2.0 to 2.6, so every case's window reached 2.
3. Ten attempts were discarded in pass 1 (graph layout 2 cases, PDF 8 cases; `raw/` holds their output).
   No attempt completed. The run was stopped after about 70 minutes, rather than running the same
   discards for hours. The first pass-1 attempts were also affected by the cargo builds of the other
   `-p` feature sets, which left the load high for the first 20 minutes.

To finish: stop the process above (or run on a machine with no busy background process), then run
`scripts/bench-spread.sh` for the 32 cases below, 10 runs each, under load < 2. Use the same regime as the
baseline (SMT on, powersave, turbo on) so the floors describe the baseline.

## Script fix made in this work

`scripts/bench-spread.sh` read the median from a fixed field of the criterion line. That is correct only
for case names without spaces. Criterion also prints a long case name on its own line, with the `time:`
line below it. The script now takes the median three fields after `time:` on whichever line holds it.
Names with regex characters (`survival report (true retention, tier curves, fit)`) must be passed escaped:
`survival report \(true retention, tier curves, fit\)`. The FSRS result is unaffected (name has no spaces).

## Table

Floor = max(5 %, 3 x spread) per case. Cases without a spread keep the 5 % default and that floor is
unmeasured. "Load before" is the 1-minute load at the start of the attempt.

| Package | Bench | Case | Runs | Mean (ms) | CV | Spread | Load before | Machine state | Floor |
|---|---|---|---|---|---|---|---|---|---|
| studyfrog-srs | scheduling | fsrs_schedule_100k | 10 | 11.0881 | 0.52% | 1.68% | 0.6 (2026-12-01) | SMT off, performance, turbo off (hygiene) | 5.04% (provisional, other regime) |
| studyfrog-graph | layout | graph_5k/layout_step | 0 | - | - | - | under 2, peak 2.45 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-graph | layout | graph_5k/project | 0 | - | - | - | under 2, peak 3.97 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/info | 0 | - | - | - | under 2, peak 4.14 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/all_text | 0 | - | - | - | under 2, peak 2.69 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/page_text_with_words | 0 | - | - | - | under 2, peak 2.58 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/render_one_page_at_1x | 0 | - | - | - | under 2, peak 2.58 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/render_one_page_at_2x | 0 | - | - | - | under 2, peak 2.27 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/render_one_thumbnail | 0 | - | - | - | under 2, peak 2.46 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/parse_document_only | 0 | - | - | - | under 2, peak 2.49 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-pdf | pdf | pdf_500_pages/reverse_all_pages | 0 | - | - | - | under 2, peak 3.13 (discarded) | SMT on, powersave, turbo on | 5% (unmeasured) |
| studyfrog-report | reports | retention curve over the history | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | reports | latency stats and histogram over one sample per review | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | reports | replay, estimate, forecast and compare (backtest) | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | reports | familiarity of 10,000 items with 25 events each | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | survival report (true retention, tier curves, fit) | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | chronotype of every review and answer time | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | fatigue report of one sample per review | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | leeches of every item | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | confusion pairs of 400 lapsing items | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | forecast of 5,000 cards, 90 days, 16 futures | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | forecast of 5,000 cards, 365 days, 16 futures | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-report | analytics | cmrr of 5,000 cards, 12 targets, 180 days, 4 futures | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-store | vault | vault_10k/scan_parse_only | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-store | vault | vault_10k/cold_reindex | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-store | vault | vault_10k/warm_reindex_no_changes | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-rehearsal | rehearsal | rehearsal/run_through_1000_items_2001_steps | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-rehearsal | rehearsal | rehearsal/build_queue_10k_spaced | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-rehearsal | rehearsal | rehearsal/build_queue_10k_shuffled | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-rehearsal | rehearsal | rehearsal/build_queue_10k_hardest_first | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-rehearsal | rehearsal | rehearsal/build_queue_10k_lowest_retrievability | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-srs | scheduling | sm2_schedule_100k | 0 | - | - | - | not attempted | - | 5% (unmeasured) |
| studyfrog-slm | compare | score a 30-word answer, lexical | 0 | - | - | - | not attempted | - | 5% (unmeasured) |

Measured: 0 of 33 cases in this session (FSRS from 2026-12-01 in the hygiene regime, the only spread that
exists). Not measured: 32 of 33. Cases with the earlier DEC-0006 baseline medians are listed in
`docs/contributing/BENCHMARKING.md`; that table is unchanged here.

## Raw data

- `raw/`: per-case output of each attempt (`<case>.pass<n>.txt`), including the discarded ones.
- `results.tsv`: one row per completed case. Empty, because no case completed.

## Status

STORY-0203 criterion 3 (the 10-run spread per case on the owner's machine) stays open. The story stays
`in_progress`. It moves to `review` only when all 32 remaining cases have a row above.
