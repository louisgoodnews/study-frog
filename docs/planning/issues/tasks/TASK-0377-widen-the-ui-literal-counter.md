---
id: TASK-0377
type: task
title: "Widen the UI literal counter to the call forms it misses (weak, checkbox, collapsing, colored_label, kit helpers)"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0372, TASK-0373, EPIC-087]
duplicate_of: null
references: [scripts/i18n/check_literals.py, scripts/i18n/literal-baseline.txt, docs/research/fluent-catalogue-strategy.md]
commits: [519963a77fd28ddd0ee510e454ab8007d5764a8c]
pull_requests: []
labels: [localization, tooling]
created: 2026-12-09
updated: 2026-12-10
---

# TASK-0377: Widen the UI literal counter to the call forms it misses

## Description

`scripts/i18n/check_literals.py` (TASK-0372) counts literals in `label`, `button`, `heading`, `on_hover_text`,
`hint_text`, `selectable_label`, `small` and `RichText::new`. While migrating the wizard (TASK-0373) the agent found
call forms it does not count: `ui.weak`, `ui.checkbox`, `ui.collapsing`, `ui.colored_label`, `kit::section`,
`kit::quiet_button` and similar project helpers. The baseline (1,217 after TASK-0373) is therefore an undercount, and
a new hard-coded string in one of those forms passes the ratchet.

## Definition of done

- [x] The counter covers the missing egui call forms and the project's own UI helpers (list them from the `kit`
      module, not by hand guess), with unit tests for each new form
- [x] The baseline is rewritten once for the wider count (a one-time rise, explained in the commit message), then
      ratchets down again
- [x] The files migrated by TASK-0373 still count zero, or the remaining literals are migrated in this task
- [x] `scripts/check.sh` passes; CHANGELOG names TASK-0377

## Resolution

When closed: the forms added and the new baseline. When dropped: why.

## Notes

- Found on 2026-12-09 in the TASK-0373 report.

### Counts

- Old count: 1,217 literals in 200 files (`literal-baseline.txt` before this task).
- New count: 1,677 literals in 210 files. The rise is +460, a one-time rise recorded by rewriting the baseline from empty.
- Per form, the new count: RichText::new 163, first-argument methods 1,248, second-argument methods 34,
  third-argument methods 2, kit second argument 214, kit third argument (stat caption, progress text) 14,
  kit fourth argument (progress name) 2. Sum 1,677.
- Files migrated by TASK-0373 (`wizard.rs`, `setup*.rs` in the first-run wizard) still count zero.

### Regex, before and after

- Before (`check_literals.py`): `\.(?:label|button|heading|on_hover_text|hint_text|selectable_label|small)\(\s*"` or `RichText::new\(\s*"`.
- After (`ui_forms.py`): one pattern per argument position that takes text. Each argument is `ARG` (no comma or `;`,
  parentheses nest two levels). Method forms are `\.(?:names)\(\s*` plus the arguments before the literal, then `"`.
  Kit forms are `kit::(?:names)\(\s*ui, ...` with the literal at the position the helper's signature gives.

### Forms added and where each name came from

- First argument (egui `Ui` methods): `weak`, `strong`, `small_button`, `link`, `hyperlink_to`, `collapsing`.
  `weak` (133 literal sites), `small_button` (41), `strong` (11), `link` (2) and `hyperlink_to` (1) are found by grep
  in `crates/studyfrog-ui/src`. `collapsing` has no literal call site yet; it is in the list because the task names it.
- Second argument (egui `Ui` methods): `checkbox`, `colored_label` (named in the task), `radio`, `toggle_value`.
- Third argument: `radio_value`, `selectable_value`.
- Kit helpers, from the signatures in `crates/studyfrog-ui/src/view/kit.rs` and `kit_card.rs` (re-exported by `kit`):
  `section`, `caption`, `group` (kit_card.rs); `pill`, `figure_pill`, `quiet_button`, `primary_button`, `stat`,
  `progress_with_text` (kit.rs). `progress_with_text` counts `text` (third) and `name` (fourth), because the screen
  reader hears `name`. `figure_pill` counts `text` only: its fourth argument is a layout sample (`"000.0 s"`), not shown text.
- Not counted, because no visible text is passed: `card`, `card_with`, `card_button`, `column`, `reading`, `hscroll`,
  `bar_rows` (the `id` arguments are not text).

### Known gaps

Literals in struct fields (`BarRow { label: "..." }`), label arrays, `egui::Button::new`, `Label::new`,
`ComboBox::from_label`, hint texts and `format!` strings are not counted. The count stays a heuristic over the source text.

### Tests

`scripts/i18n/test_ui_forms.py` has one test per new form position, and `test_check_literals.py` uses `count_literals`.
The Python suite is 46 tests.
