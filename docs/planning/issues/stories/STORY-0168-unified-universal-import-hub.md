---
id: STORY-0168
type: story
title: "Unified Universal Import Entry Point and Redundant Button Consolidation"
status: done
resolution: completed
priority: medium
epic: EPIC-057
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [37fee5d0, d103240d, db57037d, 06e2ff4e, 85b8ebe8, 442ed75d, 24e244ee, 5065e1dd]
pull_requests: []
labels: [m14, ui, ext]
estimate: 3
created: 2026-11-18
updated: 2026-11-22
---

# STORY-0168: Unified Universal Import Entry Point and Redundant Button Consolidation

## User story

Consolidate all import workflows into a single unified entry point:
- Remove redundant duplicate buttons across the items view, stack page, and navigation bar.
- Provide a single prominent "Import" action that opens a modal with drag-and-drop or file picker.
- Automatically detect the file type (CSV/TSV tables, Markdown card decks, Anki `.apkg`, or PDF documents) and present clear options for target stack or vault location.

## Acceptance criteria

- [x] Single top-level Import button in the UI replaces separate card, stack, note, and question buttons
- [x] Importer wizard auto-detects input file format (CSV, TSV, Markdown, Anki, PDF, JSON)
- [x] Clear target destination picker (existing stack, new stack, or unstacked vault notes)

## Resolution

### Implementation so far (2026-11-21)

The items toolbar, the stack menu and the modal's More menu each have one "Import…" (the transfer dialog's Import tab, scoped to the open stack) and one "Export…". The duplicate "Import or export…" buttons and the launcher card in the legacy dialog are gone. Extension importers and card types stay behind "Add from extension…", shown only when extensions provide them. The Import tab says what the chosen path looks like before it is read (`studyfrog_service::xfer_adapters::describe_input`; tests in `studyfrog-service/tests/xfer_describe.rs`).

The Import tab's "Import into" menu offers as the file says, the vault root (no stack), each existing stack, and "New stack…", which takes a name. The name and the root go through `import_target`, so the preview and the import agree; an empty new-stack name is refused with the reason. In the service, an empty target is the vault root (`xfer_plan::destination`; tests in `studyfrog-service/tests/xfer_destination.rs`); the UI tests are in `studyfrog-ui/tests/transfer_destination.rs`.

Still open: PDF documents are detected and pointed at "Add PDF…" in a stack, but they are not imported as cards, so the second criterion is only partly met. Format detection covers the built-in importers (JSON, TOML, RON, zip, CSV and TSV, Anki `.apkg`, Obsidian folders).

### Implementation (2026-11-22)

Built: a Markdown reader (`studyfrog-service::xfer_markdown`, registered as the eighth adapter). A `.md` file is detected by the import dialog ("Looks like Markdown cards…") and read as one card per `## ` heading, or as one note when it has none. Headings inside code fences are text. Tests: `studyfrog-service/tests/xfer_markdown.rs`; the adapter count is checked in `xfer_hostile.rs`.

Correction: the "Still open" note above is out of date for PDF. `xfer_pdf::from_pdf` already reads a PDF as one card per page with text (through `read_source`), and `tests/xfer_pdf.rs` covers it. The second criterion is now met for the six listed formats (CSV, TSV, Markdown, Anki, PDF, JSON) and the others the registry holds (TOML, RON, zip, Obsidian folder).

Not done: the criterion is checked by tests and by reading the dialog text. Whether the Import tab reads well on screen, and whether the single-file Markdown rule (one card per `## `) suits real decks, needs the owner at a window. The `## ` rule is a choice made here; it is not in `docs/specs/interchange.md` before this change.

### Implementation (2026-11-22, audit)

Audit (2026-11-22): criterion 1 MET: one Import... entry in the items toolbar's More... menu and in the stack page's More actions; no separate card, stack, note or question import buttons (/tmp/claude-0/audit/g5/0168-more-menu.png, /tmp/claude-0/audit/g5/0168-items.png). The entry is under an overflow menu, not top level. Criterion 2 MET for CSV, Markdown, JSON and PDF: "Looks like CSV or TSV cards" (/tmp/claude-0/audit/g5/0168-import-dialog.png), "Looks like Markdown cards (one per ## heading) or one note" (/tmp/claude-0/audit/g5/0168-import-md.png), "Looks like StudyFrog export (JSON)" (/tmp/claude-0/audit/g5/0168-import-json.png), "Looks like PDF document (one card per page)" (/tmp/claude-0/audit/g5/0168-dest-menu.png); a two-line-per-page PDF gave two cards. Anki (.apkg) NOT CHECKABLE: no sample package in the test vault. Criterion 3 MET: the Import into menu offers As the file says, Vault root (no stack), each stack and New stack... (/tmp/claude-0/audit/g5/0168-dest-menu.png). A CSV imported into a chosen stack nested its rows under it, and the menu then listed two look-alike stacks (BUG-0037). Status left at review: the Anki path is not exercised and BUG-0037 is open.

### Review (2026-11-22)

Review (2026-11-22): criterion 1 unticked. As written it asks for a top-level Import button. The app has none: the single Import is an entry in an overflow menu (items toolbar More..., stack page More actions; /tmp/claude-0/review-a/items-more2.png, /tmp/claude-0/review-a/stack-more.png). The duplicate buttons are gone. Whether an overflow entry counts is the owner's call. Criterion 2 MET: a minimal Anki package with no format chosen was detected and imported as two cards in a Physik stack (ctl import, notice "Imported: 2 created"; /tmp/claude-0/review-a/physik.apkg); the earlier audit saw the CSV, Markdown, JSON and PDF hints. The "Looks like Anki" hint text was not seen on screen. Criterion 3 MET: the Import into menu lists As the file says, Vault root (no stack) and the stacks (/tmp/claude-0/review-a/import-dest.png). Status stays review (criterion 1 open). BUG-0037 (nested stack) is still open.

### Verification (2026-11-22, top-bar button)

Criterion 1 is met now. The top bar has an "Import" button after "+ Create" (`crates/studyfrog-ui/src/view/navbar.rs`). It opens the same transfer dialog on the Import tab (`TransferMsg::Open(Tab::Import, scope)`), scoped to the selected stack when there is one. The Import entries in the items toolbar's More menu and in the stack page's More actions were removed, since they are now the same entry. Export stays in both. The Create dialog's own More menu and Settings > Import and export keep their Import entries: the first is reached only from inside a modal, the second is a settings page. The top bar has no collapse rule, so the button stays visible at both sizes and the search field narrows instead. At 960x640 the search field is about 60 px wide. Recheck that as a real search-width question for the owner.

Checked in the running binary (display :89, a copy of the build, vault `/home/user/study-frog`):
- 960x640 after the first attempt (the bell was drawn under the button; search floor 110 px). Fixed by a 60 px search floor and a 176 px trailing reserve. The screenshot of the first attempt was overwritten; the pre-change bar had the bell at the same place as the fixed one.
- 960x640 after the fix: /tmp/claude-0/import/c960.png (all controls visible, gap before the bell)
- 960x640 click on Import: /tmp/claude-0/import/f960-dialog.png (dialog opens on Import)
- 1280x800: /tmp/claude-0/import/c1280.png (all controls, Import between Create and the zen button)
- 1280x800 click on Import: /tmp/claude-0/import/d-dialog1280.png (dialog opens on Import)

Tests: `studyfrog-ui/tests/chrome_views.rs`, `the_import_button_in_the_top_bar_opens_the_import_dialog` (the top-bar list now includes "Import").

Criteria 2 and 3 are unchanged and were not re-checked in this pass (see the notes above). Criterion 2 includes the Anki detection from the 2026-11-22 review, which was not repeated here.

## Notes

### Context

Currently, users are confronted with redundant, competing import buttons depending on whether they are importing cards or stacks, creating confusion and visual clutter.

### Design Notes

Consolidate UI logic from `modal_transfer_import.rs` and `modal_import.rs` into a unified controller adhering to Invariant P6 ($\le 250$ LOC).

### Dependencies

EPIC-057
