---
id: TASK-0372
type: task
title: "Check the catalogue: key coverage, Fluent parse and resolver errors, plurals and a hard-coded string ratchet"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0370]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0051-translation-catalogue-format.md, docs/decisions/DEC-0022-source-line-limit-baseline.md]
commits: []
pull_requests: []
labels: [localization]
created: 2026-12-07
updated: 2026-12-07
---

# TASK-0372: Check the catalogue: key coverage, Fluent parse and resolver errors, plurals and a hard-coded string ratchet

## Description

Phase 0 gates (research section 7 and 6.2). Put the checks in place before any key is migrated, so every later task
is checked mechanically:

1. **Key coverage.** Every English key exists in every language file, and every key in a language file exists in
   English. A missing key is a warning now and an error when the stories close (the rule is written in the script header).
2. **Parse errors fail the test.** A Rust test loads every `.ftl` file with `FluentResource::try_new` and fails on any
   error.
3. **Resolver errors fail the test.** Each English message is formatted with its declared arguments and the `errors`
   vector must be empty. A missing `{ $name }` leaks as `{$name}` in the UI otherwise.
4. **No hand-written plural.** A script rule rejects, in `crates/*/src/**/*.rs`, a count compared to `1` or `0` that
   chooses between two strings. The rule is a heuristic and its first run is reviewed by hand.
5. **Hard-coded string ratchet.** `scripts/i18n/check_literals.py` counts string literals in the UI call positions
   (`ui.label`, `ui.button`, `RichText::new`, `on_hover_text`, `hint_text`, and similar) and writes the count to a
   baseline file that may only go down, as `scripts/source/baseline.py` does (DEC-0022). A new hard-coded string fails.
6. **`.ftl` length cap.** Each `.ftl` file is at most 300 lines. The source check (`check_source.py`) reads `*.rs` only,
   so this rule lives in the new script.

Run 1 to 5 in `scripts/check.sh` (a new step next to "source: 150 lines, docs, pages") and the unit tests in the crate.

## Definition of done

- [ ] `scripts/i18n/check_catalogue.py` (or the Rust test) reports a deliberately removed English key, and a language key
      missing from English, as failures (shown in the commit message with the output)
- [ ] A deliberately malformed `.ftl` file fails the test, and a `{ $name }` argument missing from one language fails it
- [ ] The literal ratchet reports the baseline count in `scripts/i18n/` and fails on one added literal in a scratch
      branch (shown in the commit message)
- [ ] `scripts/check.sh` runs the new step and passes; the run is shown in the commit message (the Windows gate runs
      clippy and tests on Linux only, so note which steps ran here)
- [ ] The first baseline count is recorded in the task Notes, with the regex used, next to the DEC-0051 figure
- [ ] CHANGELOG.md line under Unreleased names TASK-0372

## Resolution

When closed: the baseline count, the checks added, and any false positive found by the plural rule. When dropped: why.

## Notes

- DEC-0051 counts about 1,350 UI sites with a broader regex; a simpler regex gave about 1,033 call-site lines across 196
  files (research section 6.2). The script's count replaces both.
- The language list in the key-coverage check comes from the catalogue table, not from a hand list, so a story adds a
  language without editing the check.
