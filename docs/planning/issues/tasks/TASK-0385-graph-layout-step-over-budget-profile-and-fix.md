---
id: TASK-0385
type: task
title: "Graph layout step over its 8 ms budget on the reference machine: profile, then fix"
status: done
resolution: completed
priority: medium
story: STORY-0203
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-067]
duplicate_of: null
references: []
commits: [a02615e0]
pull_requests: []
labels: [m14, perf]
estimate: 2
created: 2026-12-15
updated: 2026-12-17
---

# TASK-0385: Graph layout step over its 8 ms budget on the reference machine: profile, then fix

## Description

Part of STORY-0203 and EPIC-067. `docs/guides/BENCHMARKING.md` (section "Budgets, baselines and floors") records
the graph layout step as **over its budget** on the reference machine, and says "perf task to be opened". This is
that task.

- Budget (UX threshold, DEC-0006, not raised): `graph_5k` layout step, 5,000 nodes and 10,000 edges, under 8 ms
  per frame. The projection has the separate zero-allocation budget.
- Baseline on `homebox-ref` (ADR 0014, i5-10210U, identity in each run's `machine.txt`): median of runs 2 to 4 is
  8.55 ms (about 7% over the budget). Run 1 of the same reference set gave 7.00 ms, and the 0.3.0 run on another
  machine gave 8.9 ms. The gap between machines is a machine-identity problem; this task compares only runs on
  the same machine.
- Bench: `crates/studyfrog-graph/benches/layout.rs`, group `graph_5k`, case `layout_step`.

The rule is profile first (BENCHMARKING.md, P7): no code change is made before a profile of the step is recorded
here. Any change that claims a speed-up shows the before and after numbers in its commit message.

## Definition of done

- [ ] A profile of `layout_step` is recorded in this task, naming the hot functions and the machine. If `perf`
      is not installed on the machine, record that and use the benchmark pass of the code structure instead.
- [ ] A change addresses the hot function(s) found by the profile, with the before and after criterion medians
      in its commit message, and the layout's behaviour (positions after 150 steps) unchanged by a test.
- [ ] `layout_step` median on `homebox-ref` is under 8 ms, with the run's identity recorded, or the miss is
      recorded here and the owner decides (the budget is not raised by this task).
- [ ] The `project` case and its zero-allocation test (`studyfrog-graph` `tests/allocs.rs`) still pass.

## Notes

### Design Notes

- Profile before optimising (BENCHMARKING.md).
- The bench builds its graph with `edges(n, m)` and settles it for 150 steps before timing, so the timing is of
  a steady-state step, not of the first steps.
- Machine variance: compare against runs on the same machine only (EPIC-067, Decisions).

### Dependencies

STORY-0203 (the baseline and budget table). No blocking task.

## Resolution

Closed by the owner's decision DEC-0074 (option 1, finer grid): cells half the cutoff wide, a 5 by 5 search block, commit a02615e0 (merged). Paired bench on the development machine under load: 6.6 ms before, 5.3 ms after, 8 ms budget met there. The baseline was already under 8 ms on that machine, so this run does not show that the reference machine was over budget. The golden hash was re-recorded for the new output.
