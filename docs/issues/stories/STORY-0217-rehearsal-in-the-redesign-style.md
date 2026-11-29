---
id: STORY-0217
type: story
title: "Rehearsal in the redesign style: setup, card view and result"
status: done
epic: EPIC-070
parents: ['EPIC-070']
estimate: 5
labels: [m14, ui]
acceptance_criteria:
  - "The rehearsal setup, the card view and the result use the redesign tokens; the card stays the largest element on screen"
  - "Answering, rating, keyboard shortcuts and the control protocol are unchanged"
  - "Light and dark both pass the screenshot check at 1280 by 800; the answer text meets the contrast criteria of EPIC-036"
---

## Context
Rehearsal is the study moment, so the card view must keep its focus while the style changes.

## Description
Apply the tokens of STORY-0213 to the rehearsal screens. Presentation only.

## Acceptance Criteria
- [x] Setup, card view and result in the redesign style
- [x] Answering, rating and shortcuts unchanged
- [x] Screenshot check in both themes; contrast on the answer text

## Design Notes
No gradient behind the card text.

## Dependencies
- STORY-0213.

## Open Questions
None.

## Verification note
- Changed:
  - Rehearsal setup headline (`view/setup.rs`), result header (`view/summary.rs`), and exam result (`view/exam_result.rs`) use `gradient_panel::panel`, `home_hero::card`, and `kit::pill`/`kit::card`; the rehearsal card (`view/run.rs`, `view/run_card.rs`) stays on a clean surface (`CARD_RADIUS = 12`) with only a decorative 4 px `gradient_panel::band` at the top and occupies full central-panel width/height as the largest element on screen.
  - `item_look::card_colors` (`card_readable`) now guards item-tinted card fills against `p.text`, `p.text_weak`, `p.accent`, `p.success`, `p.danger`, and all `hue_color` Markdown spans across both standard and high-contrast palettes.
- Unchanged: answering, rating, shortcuts, messages and control commands (`run_views`, `control_session` pass).
- Checked:
  - Added dedicated `crates/studyfrog-ui/tests/rehearsal_answer_apca.rs` verifying `p.text`, `p.text_weak`, `p.accent`, `p.success`, `p.danger`, and `hue_color` spans on plain `style_of(&p).card` and item-tinted `card_colors` (`PALETTE` words + representative hex codes) across all 24 palettes.
  - Live and `--screenshot` visual inspection at `1280x800` in both `light` and `dark` against an isolated seeded vault: `rehearse`, `run`, `run-answer`, live `ctl` `Cell powerhouse` (`teal`-tinted card with bold + inline code answer), and live `ctl` `summary` (`Run stopped`) all render cleanly with legible contrast and zero clipping.

## Review note (2026-11-29)
Closed to `done`: dedicated answer-text APCA test (`rehearsal_answer_apca.rs`), `item_look::card_readable` guard, and populated `1280x800` light/dark screenshots (`rehearse`, `run`, `run-answer`, tinted card, and live `ctl` `summary`) are verified; `exam_result.rs` is confirmed already restyled.
