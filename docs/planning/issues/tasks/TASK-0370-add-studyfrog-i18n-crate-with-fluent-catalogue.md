---
id: TASK-0370
type: task
title: "Add the studyfrog-i18n crate: Fluent catalogue loader, lookup and English fallback"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0051-translation-catalogue-format.md]
commits: []
pull_requests: []
labels: [localization]
created: 2026-12-07
updated: 2026-12-07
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

- [ ] `crates/studyfrog-i18n` builds in the workspace, with `#![forbid(unsafe_code)]` and no inherent `impl` block
- [ ] `scripts/check-deps.sh` prints `check-deps: ok` with `[i18n]` added and no other edge changed
- [ ] A unit test shows a missing key in the selected language returns the English text, and a key missing in both
      returns the key itself (measured by `cargo test -p studyfrog-i18n`)
- [ ] A test feeds a malformed `.ftl` string and asserts the error carries the parser error (not a panic)
- [ ] A criterion bench in the crate measures the lookup for 1, 100 and 450 keys per frame, on the reference machine
      (docs/guides/BENCHMARKING.md), with the numbers in the commit message; the figure must be recorded before the
      cache design (research section 8.3) is accepted
- [ ] `scripts/source/check_source.py` prints `Source checks passed`
- [ ] CHANGELOG.md line under Unreleased names TASK-0370

## Resolution

When closed: what was delivered and the measured lookup cost. When dropped: why.

## Notes

- Build-vs-buy (P10): fluent-bundle does the syntax, selectors and CLDR plurals; this task builds only the loader,
  registry and fallback. Compare with `fluent-templates` 0.15.1 (not read yet) in this task's notes before writing code.
- Probe numbers (development machine, not the reference machine): about 0.9 microseconds per lookup, about 411 us per
  simulated frame of 450 lookups with keys prebuilt (research section 8.2).
