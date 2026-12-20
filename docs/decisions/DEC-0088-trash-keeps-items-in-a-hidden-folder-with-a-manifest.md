# DEC-0088: The vault trash is a hidden `.trash/` folder with one manifest per deletion

- **Status:** proposed (2026-12-20, recorded by AGT-204 for STORY-0327; the owner has not yet confirmed the open
  choices listed in the story's Notes)
- **Date:** 2026-12-20
- **Decided by:** AGT-204, under the coordinator's brief, for the choices the story leaves open. The owner may override
  any part of it.
- **Items affected:** STORY-0327
- **ADR:** none

## Question

STORY-0327 asks for deleted items to move into a vault `.trash` folder, to be restored, and to be deleted for good after
30 days or on demand. The story leaves open: which items are related to a question, which kinds go to the trash, whether
the 30 days run from deletion, when expiry is checked, and what happens to history.

## Decision

- **Location and layout.** Each deletion is one folder `.trash/<deleted_ms>-<n>/` holding `trash.txt` (the deletion time
  and each part's original path and whether it is a folder) and the moved parts as `p0`, `p1`, and so on. The folder is
  hidden, so the vault walk and the index skip it (`studyfrog-store` `vault.rs`), which removes the items from their
  stack, folder and rehearsal queues on the next index refresh.
- **Kinds.** Notes, cards and questions all go to the trash, through the same move. A stack moves with all its items as
  one folder (the owner's rule from 2026-12-10).
- **Related items of a question (RESEARCH option chosen).** Options were: (a) only the question; (b) the items the
  question links to by wikilink; (c) the card it was made from; (d) its answers and review history. Recommended and
  chosen: (b), restricted to the links that no other live item uses, so that an item shared with other notes is not
  taken away. (a) fails criterion 4; (c) has no stored link to follow; (d) is not a file, and history is kept by identity
  (see below).
- **Restore.** The parts move back by rename. A restore is refused, and the entry kept, when any original path exists
  again. Items keep their content, so their identity and links are unchanged.
- **History.** Review and rehearsal history is keyed by item identity, not by file (`schema/v1.rs`), and a file delete
  does not remove it. Trashing therefore keeps history, and restoring brings the same identity back. Emptying or expiry
  deletes the files for good; the history rows then stay as they are for any deleted file today.
- **Expiry.** An entry is expired when 30 days (2,592,000,000 ms) have passed since its deletion time. The app checks
  when a vault is opened (`open_vault`). No timer is set up yet, and expiry is silent (no prompt).
- **Empty trash.** Emptying deletes every entry at once, on request. One entry can be deleted for good on its own (`delete_entry`), for the trash view.

## Consequences

- The trash is part of the vault folder, so it travels with a sync or a move, unless a backup tool skips hidden folders
  (not checked).
- The existing `delete_path` (the undo-based delete) is not changed and is still used by the UI until the UI slice moves
  it to the trash.
- The restore after a long gap assumes the parent folder can be recreated; a stack that was deleted with its folder
  comes back with the folder.
