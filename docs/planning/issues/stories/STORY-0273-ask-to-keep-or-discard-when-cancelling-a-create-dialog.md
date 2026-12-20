---
id: STORY-0273
type: story
title: "Ask to keep or discard when cancelling a create dialog"
status: done
resolution: completed
priority: medium
epic: EPIC-087
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-20
---

# STORY-0273: Ask to keep or discard when cancelling a create dialog

## User story

As a user who has typed part of a new item, I want to be asked whether to keep or discard it when I cancel,
so that I do not lose my work by accident.

## Acceptance criteria

- [x] Cancelling a create dialog with unsaved input asks: Keep or Discard
- [x] The question appears as a pop-up dialog or as a toast with Keep and Discard buttons
- [x] Keep leaves the input in place; Discard closes the dialog and drops the input
- [x] Cancelling an empty dialog closes it without asking

## Notes

- 2026-12-20: already built: `crates/studyfrog-ui/src/modal_discard.rs` asks when the form is dirty, and
  `view/modal_size/discard_question.rs` draws the question as a banner with "Keep editing" and "Discard".
  `tests/create_dialog_layout/closing_a_filled_dialog_asks_first_and_an_untouched_one_closes_at_once.rs` covers the
  three behaviours (5 tests pass). Open: the criterion asks for a pop-up dialog or a toast; the banner sits inside the
  dialog. The owner decided on 2026-12-20: a pop-up window. The question is now an `egui::Window` on the top layer
  (`Order::Tooltip`, above the dialog's backdrop), drawn from the create dialog.
