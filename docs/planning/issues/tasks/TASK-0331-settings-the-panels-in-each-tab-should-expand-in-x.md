---
id: TASK-0331
type: task
title: "Settings: the panels in each tab should expand in X"
status: in-progress
resolution: null
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/decisions/DEC-0063-panels-span-the-row-prose-keeps-the-reading-measure.md, docs/research/ui-layout-open-problems.md]
commits: []
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-14
---

# TASK-0331: Settings: the panels in each tab should expand in X

## Description

In the Settings view the panels inside the tabs should expand in the X direction.

Area: `crates/studyfrog-ui/src/view/settings*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [ ] Code implemented
- [ ] Unit and integration tests added or updated where the layout is testable
- [ ] `scripts/check.sh` passes
- [ ] Screenshots checked at phone and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0331

## Notes (AGT-103)

- Built: `settings.rs` draws each tab in `spanning_frame` instead of the 860 pt `kit::column`; `card_section` calls the new
  `home_hero::card_spanning` (`spanning_frame(ui, card_frame(ui), add)`), so every Settings card spans the row (DEC-0063).
  `settings.rs` stays at 233 lines, `home_hero.rs` at 136.
- Test: `crates/studyfrog-ui/tests/settings_spanning.rs`: the first panel heading of the Study, Data and Appearance tabs
  keeps its left edge at 1200 and 1600 px. A card's own width is not in the headless tree, so the exact
  "card = headline minus 12 pt" check is not in the test.
- Prose: the `ui.weak` sentences in the Study and Data tabs (Familiarity, Import and export, Scheduling footnote, Backup
  and restore, Application files, Does familiarity help?) are NOT yet at the reading measure: wrapping each in
  `kit::reading` adds lines to `settings.rs`, which is at its baseline. They now run wider than the measure.
- Screenshot check at phone and desktop widths is open for the owner.

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.
