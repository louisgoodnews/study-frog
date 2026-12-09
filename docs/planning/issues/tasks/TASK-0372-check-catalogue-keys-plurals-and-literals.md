---
id: TASK-0372
type: task
title: "Check the catalogue: key coverage, Fluent parse and resolver errors, plurals and a hard-coded string ratchet"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: [TASK-0370]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0052-translation-catalogue-format.md, docs/decisions/DEC-0022-shrinking-baseline-for-source-checks.md]
commits: [7dea45fdbcb6ea9a129fdae4800f11883439724a]
pull_requests: []
labels: [localization]
created: 2026-12-07
updated: 2026-12-09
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

- [x] `scripts/i18n/check_catalogue.py` (or the Rust test) reports a deliberately removed English key, and a language key
      missing from English, as failures (shown in the commit message with the output)
- [x] A deliberately malformed `.ftl` file fails the test, and a `{ $name }` argument missing from one language fails it
- [x] The literal ratchet reports the baseline count in `scripts/i18n/` and fails on one added literal (shown in the commit
      message; run in the working tree, not on a scratch branch, as the brief asked)
- [x] `scripts/check.sh` runs the new step and passes; the run is shown in the commit message (the Windows gate runs
      clippy and tests on Linux only, so note which steps ran here)
- [x] The first baseline count is recorded in the task Notes, with the regex used, next to the DEC-0051 figure
- [x] CHANGELOG.md line under Unreleased names TASK-0372

## Resolution

Closed 2026-12-09 (checks added; the full `scripts/check.sh` gate ran on Linux and passed, see the commit).

- **Checks added.** `scripts/i18n/check_catalogue.py` (key coverage over the `SOURCES` table, `.ftl` cap of 300 lines);
  `scripts/i18n/check_plurals.py` (hand-written plural rule, allow list `plural-allow.txt`);
  `scripts/i18n/check_literals.py` (UI literal ratchet, baseline `literal-baseline.txt`); unit tests `test_*.py` beside
  each script; Rust integration tests `crates/studyfrog-i18n/tests/ftl_parse.rs` (every `.ftl` parses with
  `try_new`) and `ftl_resolve.rs` (English messages resolve without errors; every translation uses the English
  `$arguments`); the step `i18n: catalogue, plurals, literals` in `scripts/check.sh` after the source step.
- **Baseline count.** 1,267 UI literals in 211 files (see Notes for the regex).
- **False positives of the plural rule.** Four kinds, five hits: `library_table.rs:135` (a state choice, not a count),
  `run_strip.rs:67` (a count shown in a label), `xfer_obsidian.rs:85` (unrelated strings), and
  `control_words/calendar.rs:15-16` (match guards on command words). They are recorded in the allow list with the reason.
- **Real plurals.** 14 hits are hand-written plurals in product code. They are recorded in the allow list and not
  rewritten here; migrating each to one Fluent message with a selector belongs to its module's migration task.
- **Not done here.** The key-coverage warnings stay warnings until the localization stories close, when `STRICT_MISSING`
  in `check_catalogue.py` becomes `True`.

## Notes

- DEC-0051 counts about 1,350 UI sites with a broader regex; a simpler regex gave about 1,033 call-site lines across 196
  files (research section 6.2). The script's count replaces both.
- The language list in the key-coverage check comes from the catalogue table, not from a hand list, so a story adds a
  language without editing the check.

- **Literal regex (`CALL` in `scripts/i18n/check_literals.py`):**
  `\.(?:label|button|heading|on_hover_text|hint_text|selectable_label|small)\(\s*"|RichText::new\(\s*"`.
  It counts matches per file in `crates/*/src/**/*.rs`; multi-line calls match, calls whose first argument is not a
  literal do not. `format!` text that reaches egui and literals in `match` arms are not counted.
- **First baseline count (2026-12-09):** 1,267 literal matches in 211 files, written to `scripts/i18n/literal-baseline.txt`
  by `check_literals.py --write`.
- **Comparison with DEC-0051 and research 6.2.** DEC-0051 counted about 1,350 sites in 764 files with a broader regex
  (it also counted `format!`). Research 6.2's simple regex (`.label`, `.button`, `.heading`, `.on_hover_text` with a
  literal) gives 999 lines in 199 files when run on this tree, and 1,158 lines in 211 files with `RichText::new("`
  added; the research's 1,033 lines in 196 files could not be reproduced exactly. Adding `hint_text`,
  `selectable_label` and `small` gives the 1,267 matches above.
- **Plural rule, first run: 19 hits, reviewed by hand.** Real plurals (14), recorded in `plural-allow.txt`:
  `achieve/src/defaults.rs:15` (`Finish a rehearsal run.` / `Finish {n} rehearsal runs.`);
  `service/src/xfer_discover.rs:119` and `ui/src/library_bulk.rs:97` (`item`/`items` suffix);
  `ui/src/view/library_bulk/menus.rs:119` (suffix); `ui/src/view/folders/grid.rs:118`, `list.rs:152`, `status.rs:58`
  and `status.rs:69` (`1 item` / `{n} items`, `1 item in view`); `ui/src/view/item_details/tab_schedule.rs:49`
  (`Due in 1 day` / `Due in {n} days`); `ui/src/view/modal_pdf_preview.rs:22` and `:24` (suffix); `ui/src/view/pdf.rs:143-145`
  (`page`/`pages`, `holds`/`hold`, `It`/`They`).
  False positives (5), recorded with their reason: `ui/src/view/library_table.rs:135` (empty library against a search
  with no match, not a count); `ui/src/view/run_strip.rs:67` (`Comments (n)` or `Comments`, no grammatical form);
  `service/src/xfer_obsidian.rs:85` (`len == 0 || name.starts_with("http")`); `ui/src/control_words/calendar.rs:15-16`
  (match guards on command words).
- **Known gaps of the plural rule.** `match` arms with literal patterns (`0 => ...`) are not detected; the window is
  four lines, so a plural split further apart is missed.
- **Missing keys.** `check_catalogue.py` reports an English key that a language lacks as a warning. `STRICT_MISSING`
  becomes `True` when the localization stories close (EPIC-087).
- **Decision.** The allow list follows the shrinking-baseline pattern of DEC-0022; no new DEC was needed.
