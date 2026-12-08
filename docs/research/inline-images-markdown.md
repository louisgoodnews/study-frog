# Research: inline images in item Markdown (EPIC-093)

Status: research note, no code changed. Linked from EPIC-093. Paths are repo-relative; line numbers are as read on
branch `main` at the start of this research.

## Summary

Most of EPIC-093 already exists in the code. Items and notes already accept `![alt](assets/name-hash.ext)`, copy the
picture into the vault's `assets/` folder, decode it with egui's image loaders, and draw it inline in the editor
preview and in study runs. The epic's remaining work is hardening: a memory budget with downscaling (none exists
today), tests for the missing-file and Windows-path cases, and verifying the round trips (export, import, backup,
restore) against the five acceptance criteria. The recommendation is to keep the current design and close the gaps,
not to build a new one.

## 1. How Markdown and items are stored and rendered today

### Storage model

- Markdown files are the source of truth. SQLite holds derived indexes only (`docs/architecture/README.md:47`,
  `:55`). So a picture stored in the vault folder travels with the notes, and a blob table would not.
- Item types live in `crates/studyfrog-core/src/items.rs`: `Note` (`body: String`, line 20), `Card` with `front` and
  `back` (lines 33 and 35), and `Question` with `prompt` and `reference` (lines 46 and 48). Each carries a `Meta`.
- Front matter and body are split by `crates/studyfrog-md/src/fence.rs`. Documents are typed in
  `crates/studyfrog-md/src/doc.rs` (Markdown body fields at lines 30, 43 and 104).

### Markdown parsing

- CommonMark comes from `pulldown-cmark` 0.13 with default features off (`Cargo.toml:78`), as P10 allows.
- `crates/studyfrog-md/src/blocks.rs` defines the block model. `Link::Image(String)` is at line 31 ("`![alt](path)`:
  a picture; the span's text is the description"). `Block` is at line 74. `parse_blocks` is at line 120.
- The walker is `crates/studyfrog-md/src/blocks_build.rs` (`build`, line 131). An image start sets
  `Link::Image(dest_url)` in `crates/studyfrog-md/src/blocks_tags.rs:38-40`. The end is `end_image` in
  `crates/studyfrog-md/src/blocks_text.rs:50-61`, which guarantees a span even for an empty alt text.
- Picture paths are also read by `images_in` and `without_images` in `crates/studyfrog-md/src/occlusion.rs:106-118`
  (used by image occlusion, which stores its masks in front matter).

### Rendering

- Editor preview: `crates/studyfrog-ui/src/view/md_editor/blocks.rs:19` caches `parse_blocks` output per text.
- Preview spans: `crates/studyfrog-ui/src/view/preview.rs:183-193`. A `Link::Image` whose path is a PDF target is a
  PDF link; any other picture goes to `draw_image`.
- Study runs parse prompt and answer with the same parser: `crates/studyfrog-ui/src/run_state.rs:21`.
- `draw_image` is `crates/studyfrog-ui/src/view/image.rs:24-50`. It resolves the path with `image_uri`, calls
  `ctx.try_load_texture` with `SizeHint::default()`, and shows one of three texts: `[loading picture: ...]`,
  `[picture: ... could not be shown]`, or `[picture: ... Only pictures inside the vault are shown.]`. It
  sets `max_width` to the available width but no maximum height.
- `vault_texture` (`view/image.rs:54-74`) is the same loader returning a texture, used by image occlusion
  (`crates/studyfrog-ui/src/view/occlusion_paint.rs:22`).
- Loaders are installed once in `crates/studyfrog-ui/src/app.rs:66` (`egui_extras::install_image_loaders`).
- The vault root reaches the drawing code through a context value set per frame
  (`crates/studyfrog-ui/src/view/image.rs:12-19`, called from `view/mod.rs:207`).
- `crates/studyfrog-ui/src/images.rs`:
  - `IMAGE_EXTENSIONS` (line 4): png, jpg, jpeg, gif.
  - `image_uri` (lines 8-25): accepts only plain relative paths with no drive letter, no backslash, no `..` or `.`
    segment, and a picture extension. It builds `file:///C:/...` style addresses with forward slashes (fixed by
    BUG-0069).
  - `image_markdown` (lines 28-32) writes `![stem](rel)`, and `append_line` (lines 35-44) adds it on its own line.
- Adding a picture: `crates/studyfrog-ui/src/image_ui.rs` (pick, then append to the text area) and
  `crates/studyfrog-ui/src/exec_import.rs:166-173` (copy through the service).

### Vault copy and naming

- `crates/studyfrog-service/src/images.rs`:
  - `ASSETS_DIR = "assets"` (line 13).
  - `MAX_IMAGE_BYTES = 20 MiB` (line 15). Files over the limit are refused (lines 32-33, 51-53).
  - `store_image` (lines 45-63) names the file `slug(stem)-{hash_bytes:08x}.ext`, so identical bytes reuse one file,
    and returns `assets/<name>`. The hash comes from `studyfrog_store::hash::hash_bytes`.
- Pictures from PDFs use the same path: `crates/studyfrog-service/src/pdf_pictures.rs:10,44-45`.

### Related behaviour already in place

- Folder operations rewrite picture links when a file is renamed: `crates/studyfrog-service/tests/folder_ops.rs:65-83`
  (asserts `![diag](assets/diagram.png)` is rewritten to the new name).
- PDF export resolves picture paths: `crates/studyfrog-service/src/pdf_export_doc.rs:16-40` (rejects unsafe paths and
  looks under `assets/`). The export test with a ghost picture is `crates/studyfrog-service/tests/pdf_export_safety.rs:137-138`.
- Obsidian import copies media into `images/obsidian` (`crates/studyfrog-service/src/xfer_obsidian.rs:15`), and Anki
  import uses `images/anki` (`crates/studyfrog-service/src/xfer_anki.rs:19`). Both are separate from `assets/`.

## 2. Options and recommendation

### Markdown syntax

| Option | For | Against |
|---|---|---|
| A. Standard `![alt](assets/name-hash.ext)` (current) | Already parsed by pulldown-cmark, already drawn, already rewritten on rename and exported. Readable in any Markdown editor and in Obsidian. Path is relative to the vault, so it survives moving the vault. | The path changes if the bytes change (new hash). Renaming the picture by hand breaks the link unless the rename goes through the service. |
| B. Id-based `![alt](studyfrog://asset/<id>)` | Stable across renames and content edits. | Needs a new id table and resolver. Breaks plain Markdown outside the app. Rename rewrites become unnecessary but the id table becomes a second source of truth, against the architecture rule. |
| C. Wikilink `![[name.png]]` | Obsidian-style, short. | Name lookup is ambiguous when two folders hold the same name. The parser already reads `[[...]]` as note links, so it adds a second meaning. |

Recommendation: **A, keep the current syntax.** Reasons: it is the form the code already parses, draws, exports and
rewrites. The vault-relative path is what EPIC-093 criterion 2 asks for ("a stable reference"), because the name is
derived from content and the rename path already updates it. Option B would add a second source of truth that the
Markdown files cannot show on their own.

### Image bytes

| Option | For | Against |
|---|---|---|
| A. File in the vault `assets/` folder (current) | Markdown files stay the source of truth. Backup, export, sync and Obsidian compatibility come for free because the folder is copied. Deduplicated by content hash. | Orphans are possible when an item is deleted (no garbage collection exists). Folder listings show binary files. |
| B. Blob table in SQLite | One file to back up. Transactional with the item. | SQLite is a derived index by rule. Export of Markdown would not carry the pictures. Every read goes through the store, and a rebuild of the index would lose the images unless the blobs are kept apart. |

Recommendation: **A, keep the `assets/` folder.** Add an orphan report to the planning list (not auto-delete) as a
later item if needed. Blob storage would contradict the source-of-truth rule in `docs/architecture/README.md`.

## 3. Decoding and display: crate or egui facility

- Workspace dependencies (`Cargo.toml`): `egui_extras = { version = "0.37", default-features = false, features = ["image", "file"] }`
  (line 94) and `image = { version = "0.25", default-features = false, features = ["png", "jpeg", "gif"] }` (line 95).
  Decoding is therefore already provided by the `image` crate through egui_extras. No new crate is needed.
- Display uses egui's texture loaders (`try_load_texture`, `egui::Image::from_texture`). This is the existing and
  correct path. The studyfrog-pdf crate also uses `image` for encoding (`crates/studyfrog-pdf/src/render.rs:115-118`).
- P10 (build vs buy): decoding PNG, JPEG and GIF is a hard general problem, so the crate stays (buy). Drawing and
  texture caching are provided by egui, so nothing is built. The only piece worth building is the policy layer: a
  downscale before upload and the size budget. That is a few lines in `view/image.rs`, not a crate.
- Note: `image` is in use with `default-features = false`. Confirm that the `gif` decoder covers animated GIFs
  (only the first frame is shown); that is acceptable for a first version and should be stated in the task.

## 4. Risks

### Memory budget (criterion 4)

- No budget exists for pictures. `docs/guides/BENCHMARKING.md` has budgets for graph, analytics, reports and PDF
  pages, but none for images.
- `draw_image` uses `SizeHint::default()` (`view/image.rs:34,65`), so each picture is decoded and uploaded at full
  resolution. A 20 MiB JPEG can decode to several hundred MiB of RGBA. The 20 MiB cap (`images.rs:15`) limits the
  file size, not the decoded size.
- The PDF path already downscales to a pixel budget (`crates/studyfrog-ui/src/view/pdf_page.rs:32,86` uses
  `max_texture_side`). The same approach fits pictures: a `SizeHint` with a maximum side, derived from the
  window's `max_texture_side`.
- Height is unbounded (only `max_width` is set, `view/image.rs:38`). A tall picture can push the item off screen.
  A maximum height or a click-to-enlarge is needed.
- Measurement is required (P7 and `docs/guides/BENCHMARKING.md`): record the decoded size and upload time for a
  representative set (for example 4000 x 3000 JPEG, 20 MiB PNG), on the reference machine, before setting the budget.

### Missing or unreadable file (criterion 3)

- Handled in `view/image.rs:46-48` and `:72` with visible text, not a crash. Gaps: the text is not a box (no
  placeholder frame), and a file that exists but is corrupt returns the same text as a missing file. Both
  cases need a test in `crates/studyfrog-ui/tests/` (none exists yet for a missing picture in an item; `image_render`
  and `occlusion_views` cover the vault case).
- A picture deleted by hand leaves the Markdown link in place. Acceptable, with the placeholder text. A check
  command ("find broken picture links") would help; out of scope for this epic.

### Export, import, backup and restore (criteria 2 and 5)

- Backup copies `assets/`: `crates/studyfrog-service/tests/backup.rs:82` restores `assets/p.png` byte for byte, and
  line 204 lists `vault/assets/p.png` in the manifest. The fixture is `tests/backup_common/mod.rs:34`.
- PDF export embeds pictures (`pdf_export_doc.rs`), and Obsidian import copies media into `images/obsidian`.
  A round trip test (vault with an item picture, export, import into a new vault, the link still resolves) is not
  present for StudyFrog's own export format. That test is the proof for criterion 2.
- Hash-named files are stable across backup and restore because the name is the content hash.

### Windows paths (criterion 1 and `app.toml`)

- Picture links are forward slashes and vault-relative, so Markdown is portable. `image_uri` rejects backslashes
  and drive letters (`ui/src/images.rs:12-14`), and builds `file:///C:/...` (BUG-0069, fixed).
- Paths written to `config/app.toml` must be valid TOML strings. The writer escapes them (`crates/studyfrog-config/src/values.rs:50`,
  BUG-0070, fixed). If the epic wants literal strings (`'C:\...'`) for readability, that is a change to the writer and
  needs a round-trip test with a Windows path. Basic strings with escaping are the safer default.
- The Windows gate: `cargo test` on Windows must include the picture tests. BUG-0069 lists `image_render` and
  `occlusion_views` as Windows-specific failures, so new picture tests must run on both platforms.

### Other

- Clippy, tests and the 150-line rule (CLAUDE.md) apply to every new file; `view/image.rs` is short enough to grow.
- The editor preview decodes on the UI thread through egui's loader; large pictures can stall a frame on first view.
  The budget task should measure that too.

## 5. Proposed child TASK items (dependency order)

Titles are proposals; numbers are assigned when the tasks are created. Nothing has been created.

1. **Measure picture decode and upload cost on the reference machine.** Scope: benchmark or ignored test for a 20 MiB
   PNG and a 4000 x 3000 JPEG; record the decoded size, the upload time and the frame time. Output: numbers in
   `docs/guides/BENCHMARKING.md` and in the task notes. Blocks task 2.
2. **Cap the decoded size of inline pictures.** Scope: pass a maximum side (from `max_texture_side`) through
   `SizeHint` in `view/image.rs`; add a maximum height or click-to-enlarge. Test: a large fixture stays within the
   budget from task 1.
3. **Placeholder for missing and corrupt pictures.** Scope: draw a framed box with the path and a short reason
   instead of plain weak text; distinguish "file missing" from "could not be decoded". Tests in `studyfrog-ui/tests`
   on Windows and Linux.
4. **Round-trip test: picture survives export, import and backup/restore.** Scope: integration test in
   `studyfrog-service/tests` with a temporary vault and an item picture; no test touches a real vault. Fix whatever it finds.
5. **Windows path check for picture links and app.toml.** Scope: test that a vault path with backslashes and
   spaces produces a working picture URI and a TOML settings file that reads back. Mostly confirms BUG-0069 and BUG-0070.
6. **Decide and document the picture policy.** Scope: an ADR or DEC recording the choice of syntax A and storage A
   (this note's recommendation), and the animated-GIF limit (first frame only). Blocks nothing; should land before task 2.
7. **Orphan picture report (optional, later).** Scope: list files in `assets/` no Markdown file references. Report
   only; no deletion.

Dependency order: 6 (decision) and 1 (measure) first, then 2 and 3 (they can run in parallel), then 4 and 5, then 7.

## Open questions for the owner

- Is the 20 MiB file limit right for a study app, or should it be lower to match the memory budget?
- Should pictures be shown full size in study runs, or only in the editor?
- Is a click-to-enlarge wanted in the first version (it interacts with EPIC-094, the image editor)?
