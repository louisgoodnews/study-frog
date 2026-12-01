# Idle-machine spread: fsrs_schedule_100k (STORY-0203)

Date: 2026-12-01. Command: scripts/bench-spread.sh studyfrog-srs scheduling fsrs_schedule_100k 10

Machine state before the run: SMT off, governor performance, intel_pstate no_turbo 1 (turbo off), 1-minute load 0.6, no cargo or rustc processes. Machine: Intel Core i5-10210U (ADR 0014 reference). With SMT off, 4 logical CPUs are online during this run (ADR 0014 records 8 with SMT on), so these numbers are not comparable to runs with SMT on.

```
fsrs_schedule_100k: runs=10 mean=11.0881 ms cv=0.52% spread=1.68%
EXIT=0
```

Result: 10 runs, mean 11.0881 ms, cv 0.52%, spread 1.68%. The spread is the per-case regression floor input from the 2026-11-29 decision (replaces the single 5% floor for this case).
