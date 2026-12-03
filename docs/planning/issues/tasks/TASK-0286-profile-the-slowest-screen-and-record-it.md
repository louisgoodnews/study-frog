---
id: TASK-0286
type: task
title: "Profile the slowest screen and record the profile"
status: done
resolution: completed
priority: medium
story: STORY-0205
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f47b44fd, 01b9a1a3, f2cdfe1b, 5624face, 41a23d2d]
pull_requests: []
labels: [m14, perf]
estimate: 1
created: 2026-11-22
updated: 2026-12-01
---

# TASK-0286: Profile the slowest screen and record the profile

## Description

Part of STORY-0205. EPIC-067 asks for a profile of the slowest screen.

Profile on the owner's machine. `perf` is not installed in this container, so no profile is recorded here.

## Definition of done

- [x] A profile is recorded here, naming the hot functions (see Profile below)
- [x] Changes show before and after numbers in their commit (no change was made, so there are none to show)

## Resolution

### Attempt (2026-11-24)

- `perf` is not installed on the reference machine (`which perf` is empty). No system package was installed.
  The task stays in `backlog`.

### Attempt (2026-11-29)

- `STORY-0204` is now `done` and identified `rehearse` as the slowest interactive screen by median frame time (1.83–2.24 ms median on `homebox-ref`, `docs/benchmarks/frame-time-1.4.0/`).
- Re-checked profiler availability on `homebox-ref`: `which perf` is still missing, `cargo flamegraph --help` is unavailable, and `/proc/sys/kernel/perf_event_paranoid` is `2`. Remains blocked in `backlog` until `perf` or `cargo-flamegraph` is installed by the owner.

### Profile (2026-11-30, reference machine `homebox-ref`)

- Slowest screen from STORY-0204 by median: `rehearse`. Scripted visit (`scripts/bench-frame-time.sh`, 3 passes, 10,000-note vault, 0 flashcards, release build of commit `c1f1f0c8` with `line-tables-only` debug info), live window: rehearse median 10.5 / 11.1 / 10.1 ms, p95 39.0 / 36.1 / 31.8 ms, worst 103.1 / 97.0 / 238.9 ms (1,684 / 1,774 / 1,618 frames). The 1.4.0 baseline was 1.8 to 2.2 ms median, so these are not comparable (see caveats).
- Profile: `perf record -e task-clock -F 999 -p <pid>` for 30 s on the open window, rehearse visit driven through `studyfrog ctl`. 5,540 samples. Top self-time symbols (share of samples): `sqlite3BtreeIndexMoveto` 5.7%, `sqlite3VdbeExec` 3.7%, `accessPayload` 3.3%, `pcache1Fetch` 3.0%, libc `pthread_mutex_lock` 2.4%, `walFindFrame` 2.4%, epaint `Tessellator::tessellate_text` 1.4%, libc `pread` 1.3%, `btreeParseCellAdjustSizeForOverflow` 1.3%, `egui::Context::create_widget` 1.2%, `sqlite3VdbeRecordCompareWithSkip` 1.2%, epaint `GalleyCache::layout_internal` 1.1%. By DSO: studyfrog 59.9%, libc 33.3% (mostly unsymbolised), libgallium 5.3%.
- Reading (hypothesis, not yet a finding): most of the rehearse screen's sampled CPU time is SQLite (B-tree, pager, WAL) on the UI thread, which suggests the screen queries the database on frames where it need not. Call-graph sampling was refused here, so the callers are unknown.
- Not done: a flame graph. `perf record -g` (every call-graph mode tried) fails with "Failure to open any events", so there are no stacks for `cargo flamegraph` to fold. No change was made, so no before/after numbers apply.

Caveats:
- Load: 1-minute load was 4 to 25 while waiting; the 20-minute cap was reached without a reading at or below 2 (`docs/benchmarks/profile-rehearse-0286/load-polls.txt`). The profile ran at load 28; the frame-time passes at 16 to 27.
- Machine identity drifted during the session: `scripts/bench-machine.sh` read 8 logical CPUs, SMT on and `powersave` at 18:26, and 4 logical CPUs, SMT off and `performance` at 21:03 (`docs/benchmarks/profile-rehearse-0286/machine.txt`). The owner should confirm the reference state before a number from this run is compared.
- Scratch home: `/home/louisgoodnews/.cache/sf-0286-home` (short, because the control socket path must fit `SUN_LEN`).

Files: `docs/benchmarks/profile-rehearse-0286/` (`perf-profile.txt`, `machine.txt`, `machine-warnings.txt`, `load-polls.txt`, `summary.csv`, `summary.txt`, `steps.csv`, `profile-ctl.log`). Raw `perf.data` and per-frame CSVs are not committed.

## Notes

### Design Notes

- Profile before optimising (BENCHMARKING.md).

### Dependencies

STORY-0204 (which screen is slowest); a profiler on the owner's machine.
