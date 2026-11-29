---
id: STORY-0218
type: story
title: "Reports in the redesign style: charts and figure cards"
status: done
epic: EPIC-070
parents: ['EPIC-070']
estimate: 5
labels: [m14, ui]
acceptance_criteria:
  - "Reports use the redesign card and ring tokens for figures and summaries; the chart colours still come from the palette"
  - "Every report tab, export and control protocol answer is unchanged"
  - "Light and dark both pass the screenshot check at 1280 by 800"
---

## Context
Reports are the last screens of EPIC-070's first pass; they use the most figures and charts.

## Description
Apply the tokens of STORY-0213 to the reports screens, keeping the chart drawing as it is.

## Acceptance Criteria
- [x] Figure cards and summaries in the redesign style
- [x] Tabs, exports and control protocol unchanged
- [x] Screenshot check in both themes at 1280 by 800

## Design Notes
The `dataviz` rules apply to any chart colour change.

## Dependencies
- STORY-0213.

## Open Questions
None.

## Verification note
- Changed:
  - Unified card framing (`kit::card` -> `home_hero::card` with `s.card` and `s.card_edge`) across `view/reports_leeches.rs`, `view/report_pacer.rs`, and `view/games/bio.rs`.
  - Added consistent `home_hero::card` framing and `kit::section` headers across `view/reports_cognitive.rs` (with `view/reports_cognitive/sections.rs` keeping files <= 250 lines), `view/reports_runs.rs`, `view/reports_survival.rs`, `view/reports_fam.rs`, and `view/reports_calibration.rs`.
  - Switched `view/reports_header.rs` tabs to `rail::buttons` (`s.rail` / `s.rail_active` + tooltips) while preserving all labels.
  - Updated `redesign_parts::progress_sized`, `kit::bar_rows` (uncoloured rows), `report_rows.rs`, `reports_calibration.rs`, and `reports_cognitive.rs` to use `s.ring_track` / `s.ring_fill` tokens.
  - Added `"bio"` tab parity to `tests/control_reports.rs`, `control_words/reports.rs`, `control_help/screens.rs`, and `app_shot.rs`.
- Checked:
  - `control_reports`, `reports_ui`, `reports_tabs_ui`, `reports_leeches_ui`, `reports_cognitive_ui`, `reports_workload_ui`, `reports_analytics_ui`, `reports_cmrr_ui`, `reports_diary`, `bio_ui`, `style_tokens`, `text_button_tooltips`, and `no_hardcoded_colours` all pass.
  - Visually verified `1280x800` `light` and `dark` screenshots across `reports` and all 10 `reports:<tab>` tabs (`performance`, `memory`, `familiarity`, `calibration`, `cognitive`, `runs`, `habits`, `leeches`, `workload`, `bio`) plus live `ctl` populated reports and Stack > Reports (`report_pacer` + `reports_leeches`).
