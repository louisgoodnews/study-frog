---
id: EPIC-093
type: epic
title: "Inline images in item Markdown"
status: backlog
resolution: null
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [markdown, images]
created: 2026-12-07
updated: 2026-12-07
---

# EPIC-093: Inline images in item Markdown

## Summary

Items (cards, notes and the like) hold Markdown. Let a user place an image inside that Markdown, so that the image
shows in the item where the text refers to it. The image is stored with the vault, not linked to an outside file
that may move or disappear.

## Acceptance criteria

- [ ] An item's Markdown can reference an image stored in the vault, and the image renders inline
- [ ] Images are stored in the vault with a stable reference, and survive export and import
- [ ] A missing or unreadable image shows a visible placeholder, not a crash or a blank gap
- [ ] Image size stays within a measured memory budget on the reference machine
- [ ] Image references survive a vault backup and restore

## Resolution

When closed: what was delivered. When dropped: why.

## Notes

The image editor that creates or changes these images is tracked in EPIC-094. The Markdown syntax, the storage
location and the decoding crate are open questions for research (see the research note this epic will link to).

### Research already in the code (AGT-237, 2026-12-20)

- Syntax: `![alt](path)` is already parsed (`studyfrog-md` `Link::Image`), so no new Markdown syntax is needed.
- Storage: pictures are copied into the vault's `assets/` folder by `studyfrog-service` `images.rs`
  (`add_image`, `store_image`), named from the file stem and a content hash, so a copy is reused. This is
  STORY-0044, done. The storage location in `assets/` is therefore a decision to confirm, not an open question.
- Display: `studyfrog-ui` `view/image.rs` `draw_image` loads through `egui_extras` image loaders from a `file://`
  address that `images.rs` `image_uri` builds, and shows `[picture: ...]` text for a missing or unreadable
  picture. Preview, editor, rehearsal and hint all draw through `preview::draw_blocks`.
- Backup: `backup/vault_prefix.rs` `vault_files` walks the whole vault, so `assets/` is archived with it.
- Decoding crate: egui_extras (already a dependency). No new crate was added.
- Build vs buy: no new dependency. Reusing `egui_extras` and the existing `zip` writer is smaller than a
  custom decoder, and decoding is a hard general problem (P10 keeps crates for those).

### Slice 1 (done, code only, not built per DEC-0087): scoped export carries referenced pictures

Gap found: `export_bundle` with a stack scope collected only files under the stack folder, so an item whose
picture lives in `assets/` lost it in a stack's JSON, ZIP or Markdown export. Fix: `xfer_export/referenced_images.rs`
`add_referenced_pictures` adds every `![..](path)` picture named by the in-scope items, resolved with the PDF
export's `resolve_image_file` (now `pub(crate)`). Test: `tests/xfer_scoped_pictures.rs`. CHANGELOG line under Fixed.

### Remaining slices, in order (each is one agent, one item)

2. **Backup and restore round trip (criterion 5).** Write a test: a vault with an item that references `assets/`,
   backed up, restored into a new directory; the picture bytes and the reference both survive. No code change is
   expected, because `vault_files` already walks `assets/`. Covers `studyfrog-service` backup and restore tests.
3. **Export and import round trip (criterion 2).** Test that a stack export imported into a second vault restores the
   picture under `assets/` (`xfer_files.rs` writes `Bundle.files` on import) and that the item's reference resolves.
   Covers `xfer_formats*` style tests.
4. **Missing and unreadable placeholder (criterion 3).** Test `draw_image` for a missing file and for bytes that do
   not decode (`crates/studyfrog-ui/tests/image_render.rs` pattern). Its strings are literal in `view/image.rs`.
   Move them to the catalogue, so `check_literals.py` stays at or below 1649. Must not raise the ratchet.
5. **Memory budget (criterion 4).** Measure a reference-size picture's decoded texture memory on the reference
   machine (BENCHMARKING.md, idle machine, `#[ignore]` budget test, DEC-0002). Needs the budget number first:
   **QUESTION for the owner: what memory budget per inline picture and per card view?** Until answered, skip.
6. **Close the epic.** Walk the five criteria against the tests above, set `status`, `resolution` and `commits`
   through the coordinator, and add the STATUS entry. Not in this worktree unless the coordinator asks.
