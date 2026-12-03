---
id: TASK-0279
type: task
title: "Interleaved paired runs of two builds (baseline and new, alternating)"
status: done
resolution: completed
priority: medium
story: STORY-0201
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [2a3c6e8b, 01b9a1a3]
pull_requests: []
labels: [m14, perf, tooling]
estimate: 2
created: 2026-11-22
updated: 2026-11-29
---

# TASK-0279: Interleaved paired runs of two builds (baseline and new, alternating)

## Description

EPIC-067 Decisions: 5 interleaved invocations per side, baseline and new alternating, so the comparison is paired.
TASK-0278 repeats one build only, so it does not yet meet that decision.

Interleaving needs the two binaries. Plan: `cargo bench --no-run` reports each bench executable's path; the
owner copies the baseline binary to a folder, builds the new one, and passes both paths. The script then runs
A and B alternately for each case.

## Definition of done

- [x] Invocations of two binaries alternate for one case
- [x] Each side is written to its own .ns file that bench-compare reads

## Resolution

### Verification (2026-11-29)

- Ran on `ADR 0014` reference machine `homebox-ref` (`Intel Core i5-10210U @ 1.60GHz`, `c48dd40d`, `tree_dirty_files=0`) with same-filesystem `TMPDIR`:
  `scripts/bench-paired.sh studyfrog-srs scheduling fsrs_schedule_100k HEAD~1 HEAD "$PROBE/paired" 5`
- Spread exceeded 5% (`A 3.2%, B 10.3%`), so the script auto-extended to 10 rounds (`A median_ns=4891250 spread=4.8%`, `B median_ns=4875450 spread=10.3%`, `paired difference B vs A: -0.32%`, `floor = 14.5%`, exit `0`).
- Fed both generated `.ns` files (`fsrs_schedule_100k-A.ns`, `fsrs_schedule_100k-B.ns`) to `scripts/bench-compare.sh`:
  `verdict=no-change ratio=0.997 ci95=[0.978,1.050] effect=-0.3% floor=14.5% base_spread=4.8% runs=10/10 more_runs_needed=no` (exit `0`).

## Notes

### Design Notes

- `scripts/bench-paired.sh` implements the alternating paired runner referenced as `bench-reference.sh` in front-matter AC #1.
- No git worktree is used (EPIC-067 and the disk limit); the owner builds the baseline from its own checkout or passes git refs when `TMPDIR` is on the same filesystem (`git clone --local` hardlinks objects, so cross-device `/tmp` tmpfs requires setting `TMPDIR` on the repo filesystem or passing built binary paths).
- The paired comparison is what the regression rule assumes. Until this exists, the new side is compared against
  a saved baseline from another session, which the rule treats as unpaired.

### Dependencies

STORY-0201, TASK-0278.

### Open Questions

- Where the baseline binary is kept between releases.
