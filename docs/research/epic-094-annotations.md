# Research: annotations on a picture (EPIC-094 slice 4)

Status: research note, no code changed, nothing built or run (DEC-0087). Requested by the owner, who asked research
agents to decide. Question from AGT-248 in `docs/agents/FORUM.md`. Paths are repo-relative, on branch `main` at
commit 4476ff12. The coordinator records the decision as a DEC.

## Decision

**Option B: burn the marks into a new picture file in `assets/`, as slice 1 (crop and turn) does.** No sidecar file.

The annotated copy is a new vault file. The original is never changed. The Markdown keeps its old reference until
the user chooses to switch the open item to the copy. Marks use relative coordinates (0 to 1 of the picture's width
and height). A text label needs one font rasteriser, which is the only new crate, and it can be left out of the first
cut without changing the rest.

Option B does not close the door on re-editable marks. If the owner later wants them, a sidecar can be added as a
separate slice that stores the same mark list next to the copy. The stored mark list is the only part that would
change.

## Why

1. **Every reader sees the marks with no new code path.** The item preview, study runs, PDF export, Obsidian and the
   StudyFrog export all read the picture's bytes. Burned-in marks reach all of them with no change to those paths.
2. **The sidecar would need work in three places that already fail quietly.** See option A below: export drops
   files that no Markdown names, PDF export has to composite the marks itself, and a rename orphans the sidecar.
3. **The original is kept.** Crop and turn are already burned in, and the original stays in the vault. The only thing
   lost by B is the annotation layer, which the user can redo from the original. The epic asks for the edited
   picture to be saved to the vault with the original kept (EPIC-094 acceptance criterion 3). B does exactly that.
4. **Smallest change.** No new file kind, no schema, no migration, no second source of truth. It repeats the pattern
   the team has already tested in slice 1 (`image_edit_vault::edit_picture`, `store_image`).

## The two options

### A. Sidecar next to the picture

What it does: the picture file is untouched. A sidecar (for example `assets/<name>.marks.json`) holds the marks, and
the UI draws them over the picture.

- **Vault:** two files per annotated picture. The sidecar is a new kind of file under `assets/`, and it is listed next
  to pictures in the vault tree.
- **Backup:** travels with the picture, because `backup/vault_prefix.rs` walks the whole vault (`vault_files`). This is
  the one point in A's favour.
- **Export:** does **not** travel. `xfer_export/referenced_images.rs` adds only the pictures that item text names
  (`images_in` over `text` and `answer`). No Markdown names the sidecar, so a StudyFrog export would carry the picture
  without its marks unless the exporter is taught the naming rule.
- **PDF export:** `pdf_export_doc/paths.rs` reads the picture bytes as they are. Marks would have to be composited at
  export time, which needs the same drawing code as option B plus a second read path.
- **Re-edit:** the best of the two. The marks are a list that can be changed and saved again, and the original and the
  marks are both kept.
- **Failure modes:**
  - Rename or move of the picture: `folder_ops_walk.rs` and `folder_ops_links.rs` rewrite only Markdown link targets.
    The sidecar is not a link target, so it is orphaned unless the rename code is also taught to move it.
  - Two-file write: the picture and the sidecar can disagree after a crash between the two writes. Needs an ordering
    rule and a repair on read.
  - Deduplication: `store_image` names files by content hash. A sidecar keyed by the picture's hash is shared by any
    two items that use the same bytes; keyed by name, it breaks on rename.
  - Hand-deleted or hand-replaced picture: the sidecar then points at a different picture.
  - Orphans: there is no garbage collection for `assets/` today, so sidecars add to the existing orphan problem.
- **Code needed:** the mark model, a JSON or TOML reader and writer (serde_json and toml are already in the
  workspace), the sidecar naming rule, the export change, the rename change, the PDF compositing (shared with B), and
  the UI. Larger than B by the export, rename and repair code.
- **New crate:** none for the file format. The text and drawing crate question is the same as B.

### B. Burned into a new picture file (chosen)

What it does: the marks are drawn into a decoded copy of the picture and saved as a new `assets/` file. The original
is untouched. The copy has its own content-hashed name.

- **Vault:** one new file per save, as with crop and turn. Deduplicated by content hash, as today.
- **Backup:** the copy is in `assets/`, so the whole-vault walk includes it.
- **Export and PDF:** nothing new. The copy is a picture the Markdown names (once the user switches the link), so
  `referenced_images.rs` and `pdf_export_doc` carry it as they carry any picture.
- **Re-edit:** the marks cannot be changed after the save. To change them, the user starts again from the original
  (crop and turn are repeated too). This is the cost, and the owner should accept it in writing.
- **Failure modes:**
  - JPEG generation loss: each save re-encodes. `image_edit/codec.rs` `encode` uses the `image` crate's default JPEG
    quality. Set an explicit quality (for example 92) in the annotation path, and test that a save does not shrink the
    picture by more than a stated amount.
  - Text outside the font's coverage shows as boxes. The bundled `assets/fonts/NotoSans-Regular.ttf` covers Latin;
    other scripts need the family the UI already bundles (`studyfrog-ui/src/fonts.rs`), or the limitation is stated.
  - Name chains: the current code names an edit `<stem>-edited-<hash>`, so editing an edit gives
    `x-edited-<h1>-edited-<h2>`. Annotation should strip a trailing `-edited-<hex8>` or `-marked-<hex8>` before adding
    its own suffix. Small fix, but it must be in slice 4.
  - Cost on large pictures: drawing is per mark, bounded by the mark count and the length of each line. Measure on a
    24 Mpx picture (EPIC-094 slice 6), do not estimate.
  - No garbage collection of the superseded copies (existing issue).
- **Code needed:** see the change list below. About 250 lines of new code across the service and the UI, in files
  of 150 lines or fewer.
- **New crate:** none for the shapes. One optional crate for text (see build vs buy).

## The re-edit path (B)

1. Right-click a shown picture in the preview, "Annotate a copy". The picture opens in a mark mode.
2. The user adds marks (box, arrow, text label). Marks are kept in memory in the UI state until the save.
3. "Save a copy" queues `EffectImport::AnnotatePicture(path, marks)`. The service decodes the source, draws the marks,
   encodes, writes `assets/<base>-marked-<hash>.<ext>`, and returns the new vault path. This mirrors
   `EffectImport::EditPicture`.
4. The notice shows the new path. A button "Use this copy in the open item" replaces the one link in the open
   editor field (the `insert_into` path in `image_ui.rs` already edits the field text). Nothing in an item changes
   until the user presses it.

The Markdown reference changes to the new file name when the user takes the copy. It does not keep the same name.
Content-hashed names are what make dedup and the image cache correct, so the reference cannot be kept stable without
giving those up. The old link stays valid because the original is still in the vault.

## Annotation model (minimal)

Marks are an in-memory list passed to the service once. Nothing is stored in the vault as a file or a schema (B).

```text
Point  { x: f32, y: f32 }            relative, 0.0 ..= 1.0 of the source picture's width and height
Mark   = Box   { from: Point, to: Point }     outline of a rectangle
       | Arrow { from: Point, to: Point }     a line with a head at `to`
       | Text  { at: Point, text: String }    label, top-left corner at `at`
```

Choices:

- **Relative coordinates, not pixels.** The preview draws the picture at a width that depends on the window, so the UI
  has the relative position and the source's size is known only to the service. The service converts once:
  `px = round(x * (w - 1))`. Pixels would make the UI convert with the source size it has from the texture, which is
  more code in two places. Relative also lets the same mark list be drawn at any size in a later sidecar, if one is added.
- **One fixed colour** (a high-contrast red), one stroke width (`max(2, width / 400)` pixels), one text size
  (`height / 30` pixels). No style fields. Styles are a later item.
- **Validation in the service:** NaN and values outside 0 to 1 are clamped or refused (refuse NaN, clamp the rest).
  At most 200 marks, text at most 200 characters. The 24 Mpx header check in `image_edit::apply` runs first.
- **Annotations apply to the source file as shown,** after no crop or turn in the same save. Crop or turn first, save,
  then annotate the copy. This keeps one operation per save and one coordinate space.
- **`EditOp` is `Copy`** and cannot carry a `Vec`. Annotation gets its own entry point (`apply_marks`), not a new
  `EditOp` variant. Changing `EditOp` to drop `Copy` would touch slice 1 for no gain.

## Build vs buy (P10)

- **Shapes (box, arrow):** build. Bresenham lines and a clipped rectangle are about 60 lines on the decoded
  `RgbaImage`. Nothing in the workspace draws them, and no crate is worth its tree for two primitives.
- **Text:** a rasteriser is a hard general problem (outline parsing, coverage, hinting, kerning). Per CLAUDE.md, keep a
  crate for it. `ab_glyph` is pure Rust, small, and works on the TTF already bundled (`assets/fonts/NotoSans-Regular.ttf`,
  loaded with `include_bytes!` from the service crate, the same file the UI uses). `ab_glyph` is not in `Cargo.lock`
  today. Before adding it, check the lock for `ttf-parser` (a dependency of the candidate), since a second copy would
  add weight.
- **`imageproc`:** it draws shapes and text on top of a glyph crate. It would add a larger tree for the two primitives
  we write ourselves. Rejected.
- **Own text rasteriser:** rejected, as above.
- **Fallback if the owner rejects a new crate:** ship slice 4 with boxes and arrows only, and make text a later item.
  That loses nothing in the design.

## Acceptance check against the epic

- Criterion 2 (text and marks on a picture): met by the model above.
- Criterion 3 (edited picture saved to the vault, original kept): met, the original is never written.
- Criterion 4 (responsiveness, measured): the drawing cost is bounded per mark; slice 6 measures it on the owner's
  machine. Not claimed here.
- Criterion 5 (keyboard): slice 5, with focus order and the mark tool bound to keys.

## Change list (slice 4, if B is accepted)

Service (`crates/studyfrog-service`):

- `src/image_marks.rs` (new): `Point`, `Mark`, validation (clamp, count and length limits). Pure.
- `src/image_marks/draw.rs` (new): box, arrow and pixel write on `RgbaImage`. Pure.
- `src/image_marks/text.rs` (new, only if the text crate is accepted): `ab_glyph` label drawing with the bundled font.
- `src/image_edit.rs`: `pub fn apply_marks(bytes, ext, marks)` reusing `codec::format_of`, `check_size`, `decode`, `encode`.
  Set an explicit JPEG quality in the annotation path.
- `src/image_edit/codec.rs`: JPEG quality parameter (only if the default is kept out of the annotation path).
- `src/image_edit_vault.rs`: `annotate_picture(session, rel, marks)`, sharing the path checks with `edit_picture`
  (move the checks into a helper so both use one copy); name chain fix (strip `-edited-` and `-marked-` suffixes).
- `Cargo.toml` (workspace) and `crates/studyfrog-service/Cargo.toml`: `ab_glyph` (only if text is in slice 4).
- `tests/image_marks.rs` (new): validation, a box lands on the expected pixels, text on a blank picture changes pixels
  inside its box, a save keeps the original byte for byte, the name chain is short after two saves, a refused path
  outside `assets/`.

UI (`crates/studyfrog-ui`):

- `src/effect/import.rs` and `src/msg/import.rs`: `AnnotatePicture(String, Vec<Mark>)`.
- `src/update/import.rs` and `src/exec/areas/vault.rs`: route the new variant.
- `src/exec_import.rs`: call `annotate_picture` through the service, as `edit_picture` does.
- `src/image_marks_ui.rs` (new): mark-mode state and the pure screen-to-relative mapping (clamped), with unit tests.
- `src/view/image_marks_paint.rs` (new): draws the marks over the shown picture.
- `src/image_ui.rs`: "Use this copy in the open item" replaces the one link in the editor field.
- `locales/en/common.ftl` (or the picture catalogue): keys for the mark tool, the save and the use-copy labels.
- `src/registry/*`: catalogue registration of the new keys, as slice 1 did for `picture-rotate-*`.

Docs and planning (owned by the implementing agent, not this research):

- `CHANGELOG.md`: one Added line under Unreleased naming EPIC-094.
- `docs/src/` pages for each new top-level item (`image_marks`, `apply_marks`, `annotate_picture`, the UI pieces).
- EPIC-094 notes: slice 4 status, the decision, and the open items.
- `docs/decisions/` DEC for the storage choice (the coordinator records it, per DEC rules); no ADR, since it does not
  change structure beyond one service module.

## Open items for the owner

1. Accept that a saved mark cannot be changed; re-editing starts from the original (the one real cost of B).
2. Accept or refuse one new crate for text (`ab_glyph`). If refused, slice 4 ships shapes only.
3. JPEG quality for annotated copies (default 75 in the `image` crate; proposal 92).
