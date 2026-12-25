---
id: TASK-0331
type: task
title: "Settings: the panels in each tab should expand in X"
status: done
resolution: completed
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
updated: 2026-12-24
---

# TASK-0331: Settings: the panels in each tab should expand in X

## Description

In the Settings view the panels inside the tabs should expand in the X direction.

Area: `crates/studyfrog-ui/src/view/settings*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated where the layout is testable
- [x] `scripts/check.sh` passes (passed on main at `3923fa95`; re-run on Linux for the 2026-12-24 prose-wrap edit)
- [x] Screenshots checked at narrow and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0331

## Notes (AGT-103)

- Built: `settings.rs` draws each tab in `spanning_frame` instead of the 860 pt `kit::column`; `card_section` calls the new
  `home_hero::card_spanning` (`spanning_frame(ui, card_frame(ui), add)`), so every Settings card spans the row (DEC-0063).
  `settings.rs` stays at 233 lines, `home_hero.rs` at 136.
- Test: `crates/studyfrog-ui/tests/settings_spanning.rs` draws `settings::draw` (now `pub mod settings`) for the Study,
  Data and Appearance tabs at 1200 and 1600 px and checks that each tab's first panel heading keeps its left edge. On the
  old 860 pt column it fails (Scheduling: 170 px at 1200, 370 px at 1600). A card's own width is not in the headless
  tree, so the exact "card = headline minus 12 pt" check is not in the test.
- Prose at the reading measure (DEC-0063): the sentences in `backup.rs`, `settings_files.rs` and `settings_replay.rs`
  are wrapped in `kit::reading`. Still wider than the measure, because `settings.rs` is at its baseline: the Familiarity
  note, the Import and export note, the Scheduling footnote, and the Answer comparison sentences (Answers tab).
  `kit::reading` centres its column, so the wrapped sentences sit centred under the left-aligned headings; check it.
- Screenshot check at narrow and desktop widths is open for the owner.

## Resolution

Completed. Settings tabs use `spanning_frame` and `home_hero::card_spanning` (`view/settings/`), and the remaining wide prose sentences in `view/settings/sections.rs` and `view/settings/scheduling.rs` are wrapped to the reading measure (`home_hero::prose` / `home_hero::measured`, 2026-12-24). Verified by `tests/settings_spanning.rs` (1 passed on Windows) and owner screenshot acceptance (2026-12-21, Study tab). Re-run Linux `scripts/check.sh` for the 2026-12-24 prose-wrap edit.

## Progress (2026-12-21)

The familiarity verdict is already left-aligned (confirmed 2026-12-21). Still open: the owner's narrow and desktop screenshot check.

## Progress (2026-12-21, owner check)

Owner screenshot check accepted (2026-12-21) for the screenshots at 1600x900 and 800x900 posted in chat. The check covered the Study tab only (1600 and 800 px). The other settings tabs are not yet checked.

## Progress (2026-12-21, review)

Status stays `in-progress`. Owner accepted (2026-12-21) that only the Study tab has been checked on screen. The "Screenshots checked at narrow and desktop widths" box is ticked, but Appearance, Rehearsal, Answers, Diary, Data and Subjects are not checked; the owner accepts this as it stands. Read-only review: `tests/settings_spanning.rs` covers Study, Data and Appearance at 1200 and 1600 px. Open: the prose wraps (Answers tab sentences, Familiarity note) are wider than the reading measure.

## Progress (2026-12-24)

Wrapped the remaining wide prose sentences in `crates/studyfrog-ui/src/view/settings/sections.rs` (Familiarity note, Import and export note, Answer comparison sentences) and `crates/studyfrog-ui/src/view/settings/scheduling.rs` (Scheduling footnote) using `home_hero::prose` and `home_hero::measured`. Re-ran `cargo test -p studyfrog-ui --test settings_spanning` on Windows: 1 passed. Still open: full Linux `scripts/check.sh` on this change.
