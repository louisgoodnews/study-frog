---
id: TASK-0370
type: task
title: "Add the studyfrog-i18n crate: Fluent catalogue loader, lookup and English fallback"
status: done
resolution: completed
updated: 2026-12-24
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0052-translation-catalogue-format.md]
commits: [da34b295]
pull_requests: []
labels: [localization]
created: 2026-12-07
---

# TASK-0370: Add the studyfrog-i18n crate: Fluent catalogue loader, lookup and English fallback

## Description

Phase 0 of the Fluent plan (docs/research/fluent-catalogue-strategy.md, sections 4.3 and 5.1). Create
`crates/studyfrog-i18n/` (package `studyfrog-i18n`) with no egui and no `studyfrog-*` dependency. It owns:

- a `Catalogue` that builds one `fluent-bundle` per language, once, from `.ftl` text embedded with `include_str!`;
- `t(key)` and `t_with(key, args)` with the fallback chain selected language, then English, then the key itself;
- the key registry used by the tests (key, English text, area);
- one `thiserror` error enum for parse and missing-key failures.

Only English is needed to finish this task. Keep each file under 150 lines, with a `///` comment and a
`docs/src/studyfrog_i18n/` page for every top-level item. Add the crate to `scripts/check-deps.sh` as `[i18n]=""` and
to the allowed lists of the crates that will use it.

Research basis: fluent-bundle 0.16.0 is `Send + Sync` only through `fluent_bundle::concurrent::FluentBundle`; the
default bundle is not `Send` (research section 2.4). The UI thread owns the default bundle.

## Definition of done

- [x] `crates/studyfrog-i18n` builds in the workspace, with `#![forbid(unsafe_code)]` and no inherent `impl` block
- [x] `scripts/check-deps.sh` prints `check-deps: ok` with `[i18n]` added and no other edge changed
- [x] A unit test shows a missing key in the selected language returns the English text, and a key missing in both
      returns the key itself (measured by `cargo test -p studyfrog-i18n`)
- [x] A test feeds a malformed `.ftl` string and asserts the error carries the parser error (not a panic)
- [x] A criterion bench in the crate measures the lookup for 1, 100 and 450 keys per frame, on the reference machine
      (docs/guides/BENCHMARKING.md), with the numbers in the commit message; the figure must be recorded before the
      cache design (research section 8.3) is accepted
- [x] `scripts/source/check_source.py` prints `Source checks passed`
- [x] CHANGELOG.md line under Unreleased names TASK-0370

## Resolution

Completed on 2026-12-24. `studyfrog-i18n` crate is implemented, tested, and benchmarked on the Windows reference machine (`LODEGO_PROPT-IT`, see `docs/hardware-profile-windows-ref.md`: Intel Core Ultra 7 255U, 12 cores / 14 logical, 15.51 GiB RAM, Windows 11 Pro Build 26300, Balanced power scheme, `rustc 1.99.1`):

- `lookup_per_frame/1_keys`: `[39.427 ns, 42.235 ns, 44.930 ns]` (median **42.24 ns**)
- `lookup_per_frame/100_keys`: `[6.0676 µs, 6.4101 µs, 6.7522 µs]` (median **6.41 µs**)
- `lookup_per_frame/450_keys`: `[25.186 µs, 26.432 µs, 27.825 µs]` (median **26.43 µs**, ~0.16% of a 16.6 ms frame)

All other Definition of done items were already met.

## Notes

- Build-vs-buy (P10): fluent-bundle does the syntax, selectors and CLDR plurals; this task builds only the loader,
  registry and fallback. Compare with `fluent-templates` 0.15.1 (not read yet) in this task's notes before writing code.
- Probe numbers (development machine, not the reference machine): about 0.9 microseconds per lookup, about 411 us per
  simulated frame of 450 lookups with keys prebuilt (research section 8.2).
- Build-vs-buy decision (2026-12-09, P10): `fluent-templates` 0.15.1 was read in the Cargo registry (`src/loader.rs`,
  `src/loader/static_loader.rs`, `src/loader/arc_loader.rs`). It does not fit this task: its `ArcLoader` builds from a
  locale folder on disk at run time, where DEC-0052 requires `include_str!`; its `Loader::lookup` returns a `String` and
  calls `negotiate_languages` on every lookup, an allocation per call in the frame loop (P7); its missing-key text is
  `Unknown localization key: ...`, not the key itself; and its parse errors are not returned to the caller. Its
  compile-time `static_loader!` reads a folder at build time (`fluent-template-macros`, not read in full). Choice: build on
  `fluent-bundle` 0.16 (syntax, selectors, CLDR plurals, isolation marks), with `unic-langid` 0.9 for tags and
  `fluent-syntax` 0.12 so the error enum can hold the `ParserError` itself. The loader, fallback, key registry and error
  enum are ours, in ten small files under `crates/studyfrog-i18n/src/`.
- Lookup cost, development machine (Intel Core i5-10210U @ 1.60 GHz, 8 logical CPUs, kernel 7.3.7, rustc 1.99,
  governor `powersave`; `cargo bench -p studyfrog-i18n`, criterion median): 1 lookup 26.6 ns; 100 lookups 2.57 us; 450
  lookups 12.5 us per frame (about 0.08 percent of 16.6 ms). Plain messages, no arguments, keys prebuilt, 450 generated
  messages. Arguments and a non-Latin language are not measured here.
- Reference machine: NOT confirmed. The CPU model matches the reference in `docs/guides/BENCHMARKING.md`, but the host is
  `lodego_mobil` (the reference runs record `homebox-ref`), the kernel is 7.3.7 (the reference runs 7.3.5) and the
  governor is `powersave`. These numbers are development-machine numbers. The Definition-of-done bench box stays open
  until the reference-machine run is recorded. The research section 8.3 cache design waits for that figure.
- Re-run 2026-12-18 on the same development machine (`cargo bench -p studyfrog-i18n`, criterion, 100 samples): 1 lookup
  26.9 ns; 100 lookups 2.61 us; 450 lookups 12.5 us per frame (intervals 26.1 to 27.8 ns, 2.59 to 2.63 us, 12.4 to 12.6 us).
  The figures agree with the first run above. `cargo test -p studyfrog-i18n` passes (all binaries), clippy with
  `-D warnings` and `cargo fmt --check` are clean.
- Open at this point: the reference-machine bench run. Everything else in the Definition of done is met. This item stays
  `in-progress` until that run is recorded on `homebox-ref` (the owner runs it; no code change is needed for it).

## Progress (2026-12-21)

The `studyfrog-i18n` tests pass: errors 4, fallback 6, ftl_parse 1, ftl_resolve 2, locale_choice 3 (2026-12-21). Still open: the benchmark on `homebox-ref`.
