---
id: STORY-0327
type: story
title: "Trash: delete items into a vault trash folder, restore them, and empty it after 30 days or on demand"
status: in-progress
resolution: null
priority: medium
epic: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [c0932cde]
pull_requests: [46]
labels: [vault, items, ui, store]
created: 2026-12-10
updated: 2026-12-21
---

# STORY-0327: Trash: delete items into a vault trash folder, restore them, and empty it after 30 days or on demand

## User story

As a user, I want to delete items and restore them later, so that a deletion I regret can be undone.

## Acceptance criteria

- [ ] Given an item (note, card, question) in a vault, when I delete it, then it moves into the vault's `.trash` folder
      and disappears from its stack, folder and rehearsal queues
- [ ] Given an item in `.trash`, when I restore it, then it returns to its original place with its content, links and
      history unchanged
- [ ] Given a stack, when I delete it, then the stack and every item in it move into `.trash` together, and restoring
      the stack brings all of them back
- [ ] Given a question, when I delete it, then its related items move into `.trash` together with it, and restoring
      it brings them back (which items count as related is open, see Notes)
- [ ] Given an item in `.trash` for 30 days, when the app checks the trash, then the item is deleted for good
- [ ] Given I choose to empty the trash, when I confirm, then every item in `.trash` is deleted for good at once
- [ ] Given a vault, when I open the trash view, then I see each item with its deletion date and the days left before
      it expires, and can restore or delete it
- [ ] Given a deletion, when the vault is synced or moved to another machine, then `.trash` travels with it
- [ ] Tests cover delete, restore, expiry and emptying, and the control protocol can drive delete and restore; the
      accessibility audit passes; `scripts/check.sh` passes; CHANGELOG names this story

## Resolution

When closed: what was delivered. When dropped: why the story is no longer wanted.

## Notes

- Requested by the owner on 2026-12-10: "delete and restore items; StudyFrog keeps a `.trash` dir in a vault and
  auto-deletes after 30 days or on clicking the button".
- Open for the owner before work starts:
  - Deleting a stack takes all its items with it (owner, 2026-12-10). Which items count as "related" to a question is
    not yet decided: its answers and review history, the notes it is linked to, or the card it was made from?
  - Which kinds of item go to the trash on their own: notes, cards, questions?
  - "or on clicking the button": is that a button that empties the whole trash, or a per-item delete that skips the 30
    days? The criteria above assume an empty-trash button and a per-item delete that is permanent.
  - Are the 30 days counted from deletion, and does the app check on start-up, on a timer, or both?
- MCP `vault_delete_item` (STORY-0119): decided, route through the trash (DEC-0130). Criterion 1 holds for MCP once the code change is made.
  - What happens to rehearsal history and the review events of a deleted item: kept in `.trash` with it, or dropped?
  - Does the expiry prompt the user first, or is it silent?
- Likely touches: `studyfrog-store` (move and restore on disk, expiry), `studyfrog-core` (the deletion date), the
  rehearsal and stack queues (exclude trashed items), `studyfrog-ui` (a trash view and the delete and restore
  actions), the control protocol.

## Progress (AGT-204, 2026-12-20)

- Service layer built, not compiled (DEC-0087): `trash_path` (criteria 1, 3), `trash_related` (criterion 4, option
  recorded in DEC-0088), `restore_entry` (criteria 2, 3, 4), `expire_due` at vault open (criterion 5), `empty_trash`
  and `delete_entry` (criterion 6 and the per-item delete of criterion 7), `list_trash` with `days_left` for the view.
- Not done: the trash view and the delete and restore actions in `studyfrog-ui` and the control protocol (criterion 7
  and the control part of criterion 8), the accessibility audit, and switching the UI's delete to the trash.
- Criterion 8 (sync and move): `.trash` sits in the vault folder, so it travels; a backup that skips hidden folders is
  not checked.
- Tests in `crates/studyfrog-service/tests/trash/` have not been run; the question test assumes the index links from
  the question body after `???`.

## Progress (AGT-205, 2026-12-20)

- UI slice written, not compiled (DEC-0087): a trash section on the settings screen's Data tab (`trash_ui`,
  `exec_trash`, `view/trash`), with the days left, restore, delete for good, and empty trash after a confirmation
  (criterion 7). The expiry pass stays at vault open and shows nothing.
- Item delete now moves into the trash: `bulk_apply` with `BulkEdit::Delete` calls `trash_unindexed` per item and
  re-reads the index once (`bulk/trash_items.rs`, criterion 1). A bulk delete no longer has an undo snapshot; the
  trash section restores it instead. The delete dialog's wording now says "trash".
- Not done: the control protocol (the control part of criterion 8), the accessibility audit, and running the tests.
  The trash section reads the trash when it is shown and keeps its rows until a change, so a vault switch while the
  settings screen is open can show the previous vault's rows until the next change.

## Progress (AGT-216, 2026-12-20)

- Criterion 8, control part (built, not compiled, DEC-0087): `trash list`, `trash restore <id>`, `trash delete <id>`
  and `trash empty` in the control protocol, following the homework pattern: `control_cmd/trash.rs` (`TrashCmd`),
  `control_words/trash.rs`, `control_plan/trash.rs` (a named entry must be one the last listing showed),
  `control_reply/trash.rs` (the list answer, null until read), `control_help/trash.rs`. Classes: list reads, restore
  writes, delete and empty are destructive (refused unless `--control-allow-destructive`).
- Accessibility audit of the trash section, fixed in `view/trash.rs` only: the section title is announced as a heading
  (its own helper, so `kit::section` and other screens are unchanged); each row's Restore and Delete for good buttons
  are named with their item (`trash-restore-named`, `trash-delete-now-named` in `en/common.ftl`, other locales fall
  back to English per key). Checked by reading: every button label comes from the catalogue; focus order follows the
  visual order (per row restore, delete for good, then empty trash, then in the confirmation confirm and cancel).
- Tests added in `crates/studyfrog-ui/tests/control_trash/main.rs` (words, class, plan, list answer); not run.
- Not verified: compilation, clippy, the tests, screen-reader output on a real platform, and the non-English
  catalogues (the trash keys exist in English only).

## Progress (2026-12-21)

Progress (2026-12-21): stays `in-progress`. Done: the MCP `delete_item` now routes through the trash (DEC-0130), with tests in `mcp_structural` and `mcp_staged_ui` passing; `scripts/check.sh` passed on this change. Open: owner decision on closure.
