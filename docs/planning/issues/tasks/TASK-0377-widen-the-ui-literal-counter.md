---
id: TASK-0377
type: task
title: "Widen the UI literal counter to the call forms it misses (weak, checkbox, collapsing, colored_label, kit helpers)"
status: backlog
resolution: null
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0372, TASK-0373, EPIC-087]
duplicate_of: null
references: [scripts/i18n/check_literals.py, scripts/i18n/literal-baseline.txt, docs/research/fluent-catalogue-strategy.md]
commits: []
pull_requests: []
labels: [localization, tooling]
created: 2026-12-09
updated: 2026-12-09
---

# TASK-0377: Widen the UI literal counter to the call forms it misses

## Description

`scripts/i18n/check_literals.py` (TASK-0372) counts literals in `label`, `button`, `heading`, `on_hover_text`,
`hint_text`, `selectable_label`, `small` and `RichText::new`. While migrating the wizard (TASK-0373) the agent found
call forms it does not count: `ui.weak`, `ui.checkbox`, `ui.collapsing`, `ui.colored_label`, `kit::section`,
`kit::quiet_button` and similar project helpers. The baseline (1,217 after TASK-0373) is therefore an undercount, and
a new hard-coded string in one of those forms passes the ratchet.

## Definition of done

- [ ] The counter covers the missing egui call forms and the project's own UI helpers (list them from the `kit`
      module, not by hand guess), with unit tests for each new form
- [ ] The baseline is rewritten once for the wider count (a one-time rise, explained in the commit message), then
      ratchets down again
- [ ] The files migrated by TASK-0373 still count zero, or the remaining literals are migrated in this task
- [ ] `scripts/check.sh` passes; CHANGELOG names TASK-0377

## Resolution

When closed: the forms added and the new baseline. When dropped: why.

## Notes

- Found on 2026-12-09 in the TASK-0373 report.
