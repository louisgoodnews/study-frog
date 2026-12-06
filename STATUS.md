# Status

**Phase:** 1.4.0 released (2026-11-26, tag `v1.4.0`). The `v1.0.0` tag exists (2026-11-25); its benchmark release check (TASK-0282) is done. **Branch:** `main`.
Live work: [BOARD.md](docs/planning/BOARD.md). History: [CHANGELOG.md](CHANGELOG.md). Release notes: `docs/RELEASE_NOTES_<version>.md`.

## What exists
- A Cargo workspace of crates under `crates/` plus an example extension under `examples/` (layering enforced by `scripts/check-deps.sh`, ADR 0001), including the standard crates `crates/cli`, `crates/logging` and `crates/debugging` (DEC-0023), which replaced `studyfrog-log` and `studyfrog-debug`:
  `core`, `config`, `md`, `store`, `srs`, `rehearsal`, `calendar`, `board`, `graph`, `slm`, `candle`,
  `report`, `achieve`, `ext`, `script`, `agent`, `net`, `pdf`, `service`, `ui`, `app`. No inherent `impl` blocks; files are at most 150 lines ([principles](docs/rules/principles.md)).
- The app (`cargo run -p studyfrog-app`): vault of Markdown notes, cards and questions with links and a graph;
  FSRS-6 and SM-2 scheduling per stack; rehearsal runs in any order with latency capture, difficulty marks, a
  reading-speed baseline and a review after each run; typed answers compared offline (language model or word
  matching); calendar and kanban board; achievements; retention, answer-time and forecast reports; ScriptStudio
  and FrogScript automation.
- Guardrails: `scripts/check.sh` (fmt, clippy, tests, line count, layering, no-OOP, planning checks via `scripts/planning/planning.py`).

## Active work (2026-12-06)
- **Live board:** [BOARD.md](docs/planning/BOARD.md) (regenerated each commit). This section is the human summary of what is open.
- **Speech (EPIC-083), merged to `main`:** DEC-0030 (runtime and models), DEC-0031 to DEC-0034 (espeak data, Kokoro voices, Piper credit notice, Whisper int8), DEC-0035 (model chooser), DEC-0036 (microphone library), DEC-0037 and DEC-0038 (download staging and folders), DEC-0039 (chooser persistence), DEC-0040 (push-to-talk flow), DEC-0041 (runtime location; accepted), DEC-0042 (AMD and Intel unknown on Windows). ADR 0016 accepted. STORY-0320 (chooser), STORY-0321 (wizard downloads), STORY-0323 (recorder) and STORY-0322 (adapter) are merged.
- **Open, speech:**
  - `STORY-0324` push-to-talk button (merged; open: real microphone, real model and Windows runtime checked by hand).
  - `STORY-0325` sherpa-onnx runtime download and Windows library path (merged; open: the archive is not downloaded, so its layout and extracted size are unmeasured; the Windows end-to-end transcription is not checked by hand).
  - `STORY-0323` recorder (merged; open: manual device check on the reference machine).
  - `STORY-0272` English read-aloud (done on `feat/story-0272-read-aloud`, not merged; Linux gate green on `0014fe0e`; open: the control shows on every card, so German cards are read with the English voice; no audible check on a device; the owner's budget decision).
- **Closed 2026-12-06:** `BUG-0070` (Windows backup and four service tests; the bug was in the test fixtures and path joins, not the settings writer).
- **Open, other:**
  - `BUG-0068` Ollama model fit on Windows (fix merged; open: a real audit run on the reference machine).
    - `BUG-0067` focus timer shows two hints.
  - `TASK-0335` convert the 51 functions over 100 KB to in-place updates (in progress since 2026-12-04).
  - `STORY-0203` replace provisional budgets with measured baselines (in progress).
  - `STORY-0263` and `STORY-0267` handwriting research and conversion (in progress; owner handwriting samples needed).
  - `GAP-009` and `GAP-010` line-limit and doc-comment burn-down (owner decision on DEC-0028 pending: keep 150 with a burn-down, or raise to 250).
  - Windows test flakiness: one `images flow` test failed once in a full run and passed on rerun (BUG-0069).
- **Decisions open for the owner:** DEC-0028 (line-limit path) and the BUG-0068 reference-machine audit result.

## Latest
- **1.4.0 released (2026-11-26):** exam scheduler with an adaptive preparation window (EPIC-076) and WIP complexity warnings in the Create dialog (EPIC-077). See `docs/RELEASE_NOTES_1.4.0.md`.
- **1.3.0 released (2026-11-26):** vault-sourced Match mode (EPIC-075), full-width text wrapping and the Rehearse preset highlight with item-limit chips (STORY-0250, STORY-0251), question and answer-type import fixes (STORY-0249), and BUG-0058 to BUG-0060. See `docs/RELEASE_NOTES_1.3.0.md`.
- **1.2.0 released (2026-11-26):** Nautilus-style Folders view (EPIC-074) and the Home three-column overflow fix (BUG-0057). See `docs/RELEASE_NOTES_1.2.0.md`.
- **1.1.1 and 1.1.0 released (2026-11-26):** 1.1.1 fixes the CI test build (a linker bus error). 1.1.0 moves most screens to the redesign style (EPIC-073, and parts of EPIC-070) and makes violet the default accent. See `docs/RELEASE_NOTES_1.1.0.md`.
- **1.0.0 released (2026-11-25 tag, CHANGELOG dated 2026-11-24):** the academic workstation: homework planner, Universal Import hub, FrogScript wiki, Memory Mode, cognitive profile, case-study matrices, psychometric math drills and a mock-exam generator with the German grade scale (EPIC-056 to EPIC-063). See `docs/RELEASE_NOTES_1.0.0.md`.
- **0.9.0 released (2026-11-16):** FrogCanvas 2D spatial concept board (`crates/studyfrog-ui`, `crates/studyfrog-store`), PDF precision area cropping and synchronized split navigation (`crates/studyfrog-pdf`), continuous priority queue and anti-paralysis slicing (`crates/studyfrog-srs`), gamified match mode and embedding distractor exams (`crates/studyfrog-ui`, `crates/studyfrog-candle`), FSRS Adam parameter optimizer and inline card syntax scanner (`crates/studyfrog-srs`, `crates/studyfrog-md`), and private offline local SLM assistant sidecar (`crates/studyfrog-agent`, `crates/studyfrog-app`). See `docs/RELEASE_NOTES_0.9.0.md`.
- **0.8.0 released (2026-11-11):** FrogScript standalone domain-specific language engine (`crates/studyfrog-script`), ScriptStudio multi-tab automation workbench with in-vault script persistence (`.studyfrog/scripts/`), dedicated stdout and stderr stream execution logging with filter controls, and full 14-event reactive application lifecycle event bus. See `docs/RELEASE_NOTES_0.8.0.md`.
- **0.7.1 released (2026-11-11):** Assistant conversational chat interface, universal importer integration in items view, file launching in folders view, dedicated item deletion modal popup, difficulty-weighted metacognitive calibration, window icon integration, ScriptStudio & FrogScript rebranding and language specification, and critical fixes for calendar rehearsal setup and due item calculation. See `docs/RELEASE_NOTES_0.7.1.md`.
- **0.7.0 released (2026-11-10):** Phase M13 completed: Timetable schedule planner for lessons and lectures (STORY-0141, EPIC-044), calendar daily and weekly schedule views (STORY-0142, EPIC-044), expanded markdown macro library with escaping syntax (STORY-0143, STORY-0144, EPIC-045), enhanced markdown list syntax (STORY-0145, EPIC-046), stylized *Breviceps macrops* mascot icon (STORY-0146, EPIC-047), UX research and working prototype of floating burger navigation (STORY-0147, EPIC-047), scriptrunner development environment with internal Python API (STORY-0148, EPIC-048), profile and vault switcher overhaul (STORY-0138, EPIC-043), file navigator and in-app file dialogue overhaul (STORY-0139, EPIC-043), expandable comments drawer during rehearsal and exam modes (STORY-0140, EPIC-043), high-contrast bold markdown text (BUG-0017), code block indentation preservation (BUG-0018), and optional stack membership for notes (BUG-0019). See `docs/RELEASE_NOTES_0.7.0.md`.
- **0.6.1 released (2026-11-10):** In-rehearsal quick item editing via shortcut (`Ctrl+E`/`Cmd+E`/`F2`) and button (hot-reloads content in place without resetting run), intermittent typed active recall sampling (STORY-0136, EPIC-040), end-of-run queue positioning for cards rated Again, and realistic metacognitive calibration accuracy baselines (BUG-0016). See `docs/RELEASE_NOTES_0.6.1.md`.
- **EPIC-040 (intermittent typed recall) done:** STORY-0136 done (rehearsal setup sampling setting, random prompt alternation between typing and flip, notes excluded, visual indicator).
- **BUG-0016 done:** Metacognitive calibration measured accuracy baseline calculation factoring in novelty, familiarity, rating weights, and reading latency.
- **EPIC-028 scripting part done (ADR 0013)**: STORY-0130 (lifecycle events `vault_opened`, `vault_closed`, `item_created`, `item_saved`, `rehearsal_finished`, `script_finished`; control command `subscribe`), STORY-0131 (Python client `python/studyfrog/`, stdlib only, unittest suite against the real binary), STORY-0132 (`<app home>/scripts/scripts.toml`: cron and event-bound jobs run by every window and headless instance as child processes with a timeout and a socket limited to their access; `studyfrog script run|list|daemon|install-client`), STORY-0133 (Console screen), STORY-0134 (help page `scripting`, spec `docs/specs/scripting.md`, `examples/scripts/`, EXTENDING.md). Tested headless and with the real binary; the runner and the Console were checked once in a real window (event-bound job on vault open and item creation, Console screenshot); typing into a real window's Console was not tried. Not built: Windows support, item delete/move events, script entries in the window's import dialog. EPIC-028 stays in progress for STORY-0085 (in progress) and STORY-0083/0084 (review), another package.
- **EPIC-036 (UI aesthetics) done (2026-11-23)**: STORY-0113 done (OKLCH palettes in `theme_tokens.rs`, in-house Oklab/OKLCH/APCA in `color_science.rs`, APCA gate `tests/appearance_apca.rs` over all 24 palettes; spec `docs/specs/ui-colour-and-type.md`). STORY-0114 done (type scale, 1.5 line height, a 70-character reading measure of about 450 pt rather than the 620-680 px the story names, tabular timers; the note editor's Split is a "Preview below" toggle under the text, so every view keeps 55 to 75 characters per line); STORY-0115 done (borderless tonal cards, 4/8/16/24 rhythm by density, one primary action per view); STORY-0116 done (Zen mode: Ctrl+Shift+F/F11/top-bar button, `zen_in_runs`; 36 pt targets; no header shift). Checked by tests and screenshots, not in an interactive window.
- **EPIC-035 (active-recall formats) done**: STORY-0110 done ("Extract / Sync N card(s)…" on a note's page: preview of new/updated/unchanged items, sync into the note's stack with `extracted_from`/`extract_key` and a `Source: [[Note#Heading]]` link, idempotent, undoable; spec `docs/specs/inline-extraction.md`). STORY-0108 done (cloze gaps `{{c1::answer::hint}}` in cards and notes: masked in runs, groups take turns per review, highlighted answer, typed answers compared with the gap, toolbar button and Ctrl+Shift+C; spec `docs/specs/cloze.md`). STORY-0112 done (focus timer in the top bar on every screen, presets and custom lengths, blocks recorded against the overlapping calendar study session in `focus_block` (migration 26), "Start break" and "Log in Diary…"; spec `docs/specs/focus-timer.md`). STORY-0111 done (contrastive drill from a confused pair or 2-4 Library rows: match, compare side by side, keep the distinction as hints or a comparison note; spec `docs/specs/contrastive-drill.md`). STORY-0109 done (image occlusion cards: masks in an `occlusion` front-matter block, drawn on the card's page or started from a picture saved in the PDF viewer, Hide all / Hide one in runs; spec `docs/specs/image-occlusion.md`). Checked by tests and screenshots, not yet in an interactive window.
- **EPIC-034 (analytics) done**: STORY-0107 done (true retention, retention by maturity and timing, forgetting curves per stability tier with the FSRS prediction and a fitted personal half-life; `report::retention_survival`, `ReportBundle.analytics`, Reports > Memory; 5.2 ms on 100k reviews). STORY-0102 and STORY-0103 done (Reports > Habits: hour/weekday profile with peak and low point, fatigue within a run; the slow-answer line in runs). STORY-0104 done (leeches and confusion pairs with open/pause/drill, Reports > Leeches and the stack Reports tab). STORY-0105 done (simulated forecast with stages, band and minutes; exam pacer; Reports > Workload and the stack pages). STORY-0106 done (workload against desired retention with the recommendation and one-click apply for the vault and each stack). STORY-0118 done (MCP leeches resource and report, study minutes, true retention curves; read-only checked again in tests and as the real binary), so EPIC-037 is done.
- **EPIC-033 (Exam mode) done**: split into STORY-0125 to STORY-0129 (tasks TASK-0234 to TASK-0242), all done. `RunMode::Exam` (persisted `exam`, migration 25 with `exam_result`); the engine refuses flip, skip, rate, mark and blank answers and locks each answer (property tests); answers scored by the usual comparison, graded from what is stored (`studyfrog-service/src/exam.rs`), shown with percentage, grade, pass/fail and review; Reports > Runs, diary note, help page, control protocol (`rehearse type|submit|finish`). Checked by tests, screenshots of setup, run and result, the binary over pipes and `ctl`; not yet used by a person in a window. Exams never change the schedule (spec decision), so they do not feed familiarity.
- **STORY-0121 done (assistant as MCP client):** tool servers (program or HTTP address) on the Connections tab with discovery, consent for remote servers, and tool calls during wiki tasks and exams that wait for "Allow" unless trusted and read-only; tested against fake local servers (a shell script, an in-process router, a fake HTTP endpoint), never a real one. EPIC-037 in review only because STORY-0118 waits for EPIC-034.
- **STORY-0119 done (MCP authoring):** standard prompts as MCP prompts; staged authoring tools (items, inline cards, diary, calendar) reviewed and applied in the Assistant; destructive move/delete behind both flags with undo entries. Tested headless and with the egui harness, not with a real AI client.
- **STORY-0118 in review (MCP read-only part):** reports and diary resources, the schedule of an item per stack, `vault_get_due_queue`, `analytics_get_report`, `forecast_simulate_workload`, `pdf_read_pages`; tested on sample vaults, including that no file and no index row changes. Waits for EPIC-034: leech diagnostics, study-minute forecast, true retention curves.
- **STORY-0120 done:** `studyfrog --mcp --mcp-http 127.0.0.1:<port>` serves the MCP server on local HTTP (`POST /mcp`, 127.0.0.1 only, bearer token from `secrets.toml` or printed to standard error, Host and Origin checks); in-house HTTP reader in `studyfrog-net`; tested over a real local socket and as the real binary, not with a real AI client. No sessions or server-sent events.
- **STORY-0124 (control protocol) in review**: `studyfrog --control-stdio [--vault PATH]` (headless, JSON Lines on standard input and output), `run/control.sock` served by the window and by headless instances (`run/control.json`, stale sockets replaced), `studyfrog ctl <command>`; `state`, `nav`, item/stack operations, rehearsal stepping, `query`, `search`, import/export, `screenshot` (window only), `logs --follow`; a policy like the MCP one (destructive needs `--control-allow-destructive`). Tested headless, over a real socket, as the real binary over pipes, and by driving a real window with `ctl`. Not built: an AccessKit tree, the actions of settings, achievements, the assistant, graph, match, folders and PDF (reachable by `nav` only). Since 2026-11-23 the board (`board`, `board column`, `board add`), the diary (`diary list|open|add`), the nine report tabs (`reports <tab>`) and the calendar views answer with their data; `homework tab` and `calendar view|period` answer with the selection.
- **STORY-0096 (item keys) done**: keys (`STACK_1`, `FLASHCARD_12`, ...) in front matter, given on creation; the Library's confirmed, undoable "Assign keys…" for older items; `key` in queries, exact keys in the top-bar and Library search; Key column, toolbar badge with "Copy key", Details row; migration 24. Not built: the `key:STACK_1..10` range form.
- **STORY-0097 and STORY-0123 (item colours) done:** `color` in front matter (palette word or quoted code), Color row in Details > Properties (swatches, None, picker, `#RRGGBB`); tinted item page, Details cards, rehearsal card and Library rows, contrast-checked (4.5:1) in every theme; checked by tests and screenshots (`--screen item:<ULID>`), not yet in an interactive window. EPIC-032 is in review (STORY-0098 still in review). Not built: Folders-view dot, bulk colour.
- **0.6.0 released (2026-11-09):** the rest of phase M12 (Exam mode, item keys and colours, analytics, active-recall formats, the control protocol and Python scripting, the rest of the MCP work, the appearance refinements, the finished PDF work); see `docs/RELEASE_NOTES_0.6.0.md`. 430 issues are done and four are in review: STORY-0114 (a reading measure in pixels or in characters is for the owner to choose) and STORY-0124 (control commands for every screen), with their epics EPIC-036 and EPIC-038. Everything is gate-checked; no new screen was used by a person in an interactive window, only tested and looked at in screenshots of the real binary. Lessons for the next work: gate with a scratch `STUDYFROG_HOME`, run it detached (about 8 minutes), keep files under 250 lines (shared test helpers in `tests/<name>_common/`), and clean the workspace crates' build output after each package.
- **0.5.0 released (2026-11-08)** with part of phase M12: the application home and logs, the MCP server (read-only), Gemini and DeepSeek, the prompt library and screen, 32 achievement tiers with a per-stack view, the reports as CSV, and the PDF fixes. About a third of the planned stories; the rest moves on (see `priority-list.md` and `docs/RELEASE_NOTES_0.5.0.md`). Everything is gate-checked; the new screens were tested headless only. **Next:** the unbuilt M12 stories in priority order (control protocol `STORY-0124`, item keys and colours, Exam mode, analytics, active-recall formats, UI refinements, Python API), and a real-window check of this release.
- **EPIC-037 (MCP) done:** STORY-0117 to STORY-0121 done; STORY-0118 finished on 2026-11-08 with the EPIC-034 reports. Run as the real binary over pipes; not tried with a real AI client or a real external MCP server.
- **STORY-0098 (reports as CSV) done:** "Export as CSV" writes `exports/studyfrog-report-<vault>-<date>.csv`, "Save CSV to..." asks for a folder; totals, per-stack statistics and the streak are in (2026-11-08).
- **EPIC-029 (achievements) done:** 32 built-in tiers (STORY-0086) and the filter, grouping and per-stack summary (STORY-0087, seen in the real binary on 2026-11-08).
- **STORY-0083 (Google Gemini) and STORY-0084 (DeepSeek) done, EPIC-028 done:** two more providers with their wire formats, default addresses and suggested models, and "Test connection to <name>" for every connection; tested through the real HTTP sender against fake local servers (exam, prompt action, 429, 5xx, a dead server), never against the real endpoints.
- **EPIC-030 (prompt expansion) built:** prompts `explain`, `exam`, `socratic` and `concept_map` (STORY-0088 to 0091, done); categories, search and options in the prompts (STORY-0092) and the Prompts screen (TASK-0233) are done (seen in the real binary on 2026-11-08).
- **STORY-0122 (application files in `~/.local/share/studyfrog`, logs) done (2026-11-08: Open logs folder, worker events logged):** config, models and logs live in one home (`STUDYFROG_HOME` overrides); the old `~/.config/studyfrog` is copied in, never moved; every notice goes to `logs/studyfrog.log` and `logs/console.jsonl` (5 MB x 3); `studyfrog --print-paths` and `studyfrog logs [--tail N] [--follow] [--json]`; Settings > Data lists the paths. Not done: non-notice events, "Open logs folder", `run/` socket. Not tried on a real `~/.config`. Details in the story.
- **STORY-0098, STORY-0122, STORY-0087, STORY-0092, TASK-0233 done; EPIC-029, EPIC-030, EPIC-032 done**: the CSV export has per-stack statistics, learned/mastered totals and the streak, and "Save CSV to..."; Settings > Data has "Open logs folder" (injected opener, `xdg-open` in the binary) and worker failures, import/export outcomes and slow work go to the log; the achievements filter and stack summary, the prompt categories and options and the Prompts screen were looked at in the real binary (new screenshot names `achievements:<folder>`, `prompts:<category>`).
- **STORY-0085 (PDF viewer performance) and BUG-0010 (illegible pages) done**: picture caches are a true LRU by last use (`pdf_cache.rs`); a 500-page file runs at a median 8.3 ms per frame even in a debug build (`tests/pdf_frame_time.rs`, update + layout + tessellation, not the GPU upload); thumbnails are requested per visible row (counted); the page's texels per screen pixel are checked at every zoom, fit mode, density and window size (`tests/pdf_sharpness.rs`); the page scale is capped at the texture and render limits. Seen sharp in the real binary at 1x with `--screen "pdf:<path>@<zoom>+pages"`. A per-session parsed document is still not built (parsing is ~6 % of a render).
- **TASK-0232 (Documentation, help and release notes for the PDF export) done:** in-app help topic `pdf-export` and FAQ entries explaining export routes, options, and supported/unsupported elements; complete showcase example in `examples/pdf-export/complete-note.md`; end-to-end service test verifying text extraction of all elements; manual verification in a real window; draft release notes for 0.4.0 in `docs/RELEASE_NOTES_0.4.0.md`.
- **TASK-0231 (Export to PDF in the application) done:** PDF export modal dialog with page size, margins, font size, title page, TOC, page numbers, and card/question answers; live preview before export; accessible entry points on item page, library bulk bar, stack page, and Transfer dialog; notifications and toasts opening exported PDFs in the viewer.
- **TASK-0174 (Self-assessment against measured results) done:** pure calibration report in `report` comparing subjective diary ratings (understanding, retention, focus, mood) against measured review accuracy and familiarity; over/underconfidence bias analysis; "Self-assessment" tab in Reports screen with metrics, sample size indicators, and timeline.
- **TASK-0173 (Prompt for an entry after a rehearsal) done:** compact post-rehearsal self-assessment prompt in the run summary pre-filling duration, linked run ULID, stack, and reviewed item counts; exposes 1..=5 primary scale buttons with level tooltips; quick reflection field; single-key dismissal (`Esc`); non-blocking exit.
- **TASK-0230 (Export use cases for PDF in the service) done:** pure export planning and safe execution in `studyfrog-service` for single items, selected item sets, and stacks (including sub-stacks and deduplicated referenced items); resolves internal wikilinks and picture attachments with missing-picture placeholders; atomic writing via temp file; hostile path protection; cooperative cancellation and progress reporting.
- **TASK-0172 (Diary screen) done:** full Diary screen with list and month-calendar views, rich entry draft editing form, 13 standard 1–5 self-assessment scales with level descriptions, user-defined custom scales in Settings, stack/rating/tag filters, date navigation, and delete confirmations.
- **TASK-0229 (Markdown layout and PDF writer) done:** pure layout engine and lopdf PDF writer in `crates/studyfrog-pdf/src/write/` paginating Markdown AST into pages with wrapped text, code block syntax highlighting, aligned tables, lists, blockquotes, bookmarks, web/internal wikilinks, and accessible ToUnicode CMaps.
- **TASK-0204 (Folders view and Items view in the application) done:** Folders screen modelled on Obsidian's file explorer with toolbar (+Note, +Folder, sort order, expand/collapse), virtualized indent tree, kind badges, context menus, drag & drop, cross-stack move confirmation, F2 inline rename, keyboard shortcuts, and full accessibility.
- **TASK-0171 (Diary entries in the data model, Markdown and index) done:** `DiaryEntry` types in `core`; `kind: diary` frontmatter parsing, rendering, and lossless roundtrip in `md`; SQLite migration 23 and index tables with day-listing, text search, and item linkage in `store`.
- **TASK-0203 (Folder operations in the service) done:** pure plans and atomic execution with undo snapshots for create, rename, move, and delete inside the vault; link and image attachment rewriting; cross-stack boundary primary stack transitions and `referenced_by` updates; hostile path protection; tests pass.
- **TASK-0170 (Specify the diary) done:** authored `docs/specs/diary.md` with entry format, 13 standard 1–5 self-assessment scales, custom scales in TOML, bidirectional links, and post-rehearsal prompts.
- **TASK-0202 (Specify the folders and items views) done:** authored `docs/specs/vault-views.md` defining the Obsidian-modelled Folders view and structured Items view.
- **TASK-0228 (Specify the Markdown to PDF export and choose the writer) done:** authored `docs/specs/pdf-export.md` and `docs/adr/0012-markdown-to-pdf-writer.md` selecting in-house layout on `lopdf`.
- **TASK-0220 (Export formats TOML and RON next to JSON) done:** export dialog offers JSON, TOML and RON with advanced per-stack scheduling values.
- **Next up:** TASK-0195 (Calm the remaining screens).
- **Verified by hand in a window:** PDF export dialog options, live preview, and generated 4-page showcase PDF were verified in a real window environment on Linux (with X11/Wayland).
- **Released:** 0.2.0 (notes in `docs/RELEASE_NOTES_0.2.0.md`). EPIC-022 (PDF
  support, phase M9) is done: viewer, index and search, highlights and notes, rearranging, notes, cards and pictures from
  PDFs, assistant reading, library; OCR is deferred (docs/specs/pdf.md).
- **Not verified by hand in a window:** the PDF viewer, thumbnails, highlights and the arrange grid were tested headless
  only (see the release notes for what else).
- EPIC-021 (knowledge workspace) is done: item page and Markdown editor, pictures, priority and difficulty,
  subjects and teachers, the performance explorer, backups, profiles and the AI assistant (docs/specs/agent.md).
- **Not verified by hand in a window:** the item page, the Markdown toolbar, the date picker, the assistant screen,
  the backup and profile menus and the new board cards were tested headless and by logic only. The Home, Calendar
  and rehearsal screens were looked at in a real window earlier.
- **Never run against a real provider:** the three wire formats follow the providers' documentation and are tested
  against a local fake server only.
- Home page, theme, library cards and rehearsal card layout are in (STORY-0038). The home summary reloads when the
  home or library screen opens, not on every vault change.

## Decisions
- **Accepted by the owner:** ADR 0006 (service layer); run defaults (spaced runs update the schedule, the
  presets that go through everything and the drill presets are practice-only), with shuffling as a separate
  switch that works for every order; a native folder dialog for choosing the vault.
- **ADR 0008 accepted by the owner:** extensions are records of function pointers in a registry, compiled in.
- **ADR 0007 accepted by the owner:** settings live in TOML next to the Markdown content (`studyfrog.toml`,
  `_stack.toml`, `achievements.toml`, `app.toml`), keyed by folder and id.

## Known limits
- **Answer comparison** measures similarity, not truth: a wrong answer that differs from the reference by one
  decisive word usually scores as correct (10 of 11 in the labelled set). The language model is optional and
  must be placed in `~/.local/share/studyfrog/models/all-MiniLM-L6-v2/`.
- **Forecast** error (weekly totals off by 9 to 11 %) was measured on a simulated history only; the Reports
  screen says which history it used.
- **Marks** (easy/medium/difficult) are stored and used in reports and rating suggestions, but never change the
  schedule by themselves.
- **UI:** the folder dialog goes through the desktop portal and has not been tried on a real desktop session;
  wikilinks resolve by title only; IME and real screen-reader behaviour are unverified (ADR 0002).
- **Settings:** the renderer does not preserve comments (a settings UI should use `toml_edit`); `studyfrog.toml`
  is read on demand, with no hot reload; after a scheduler switch `Review.elapsed_days` restarts for the new
  algorithm.
- **Performance:** lowest-recall queue building is 3.9 ms for 10k items (a `powf` per comparison).
- **Extensions** are compiled in (no plugin loading, no sandbox); an extension cannot keep settings or state.
- Macro-generated impl detection in `repo-lint` is heuristic. Citations marked `[u]` in `docs/research/` are
  unverified from memory. The remote `origin` is github.com/louisgoodnews/study-frog. CI (`.github/workflows/ci.yml`) runs on each push to `main`; the last five runs on `main` succeeded (checked 2026-11-30 with `gh run list`).

## Next
- **Owner & quiet-machine actions (`EPIC-067`):** run `scripts/bench-spread.sh` under controlled root CPU/thermal hygiene for the remaining 27 cases and confirm provisional budget/regime decisions (`STORY-0203`, `in_progress`). `STORY-0201`, `STORY-0202`, `STORY-0204`, and `STORY-0205` (`TASK-0285`, `TASK-0286`) are `done`.
- **`EPIC-070` follow-up remediation:** address the three Medium M4 verification defects (`reports bio` null figures in `--control-stdio`, `rating_buttons`/`kit::pill` APCA contrast on plain/tinted cards, and `item_surface`/`page_fill` HC `90/75` APCA targets).
- **Voice handling (`EPIC-083`, `backlog`):** `STORY-0262` is `done`; `STORY-0269` is `done` (go, `DEC-0019`, 2026-12-03); `STORY-0270` (`blocked`, DEC-0043) awaits the owner's decision on the `espeak-ng-data` licence (unstated upstream), then the voice licence, the measurements and the owner listening check; `STORY-0272` (`in_progress`) awaits `DEC-0016` Step 1 OOV measurement/licence verification and owner budget/voice confirmation; `STORY-0271` (`backlog`) awaits `STORY-0269` and `STORY-0270`.
- **Touch PDF editor (`EPIC-084`, `backlog`):** `STORY-0264`–`STORY-0266` and `BUG-0061`–`BUG-0063` are `done`; `STORY-0263` and `STORY-0267` (`review`) await owner handwriting samples, error threshold, and `DEC-0012` Step 2 recogniser measurement; `STORY-0268` (`backlog`) awaits `STORY-0267` and owner provider/localhost decisions. See `priority-list.md` for execution order.

## Using the app now
`cargo run -p studyfrog-app`: pick a vault folder, create a stack and cards, set up a run (any order or filter),
rehearse from the keyboard. `--smoke-frames N` draws N frames and exits.

## M4 summary
- Link graph (pan/zoom/click, 5k nodes in ~4 ms per frame, zero allocation) and a Markdown editor with live preview and conflict-safe saving. Window, navigation, vault chooser with remembered vault, library overview, stack browser (filter, create stack
  and card), settings view, run setup with presets/filters/live count, rehearsal screen and summary.
- Pure `update(State, Msg) -> (State, Vec<Effect>)`; effects run on a worker thread; vault use cases live in
  `studyfrog-service`. About 70 UI tests, all headless (egui_kittest), plus an accessibility audit.

## M3 summary
- `studyfrog-core`: `RunPlan` (order, filter, effect, seed, limit, requeue) and persisted names.
- `studyfrog-rehearsal`: pure `step` state machine (validate-then-mutate), injected clock, latency without
  paused time, requeue with cap; queue builders for all orders and filters (seeded in-house shuffle).
  Engine step 23 ns; 10k-candidate queues 82 us to 3.9 ms.
- `studyfrog-store`: schema v2, run/event persistence, crash recovery, reviews and FSRS state.
- `studyfrog-service`: end-to-end tests over a real vault and database.

## M2 summary
- `studyfrog-md`: in-house ULID and RFC 3339 codecs, fence/key-block splitter, typed parse and render for
  all four kinds, unknown keys preserved verbatim, `???` splitter, wikilinks, duplicate-id check.
  1000-case round-trip property.
- `studyfrog-store`: SQLite schema v1 + migrations, vault scanner (non-fatal errors, duplicate ids),
  library builder (inbox stack), incremental reindex (rename-safe), polling change detection.
  10k notes: scan+parse 282 ms, cold index 571 ms, warm reindex 43 ms (budget 3 s).
- Decisions: polling instead of a watcher crate; canonical key order with verbatim unknown keys;
  orphans go to an implicit Inbox stack (uid 0).

## M1 summary
- `studyfrog-core`: `Uid`, `Idx<T>`, `Arena<T>`, `Meta`, `Stack`, `Note`, `Card`, `Question`,
  `Library` (one arena per kind), `Rating`, `Review`, `Run`, `RunEvent`, `Latency`, `MemState`,
  `Sm2State`, `UnixMs`.
- `studyfrog-srs`: FSRS-6 (golden test reproduces py-fsrs intervals; 7 properties), SM-2 (hand-computed
  vectors + properties), deterministic fuzz. Benchmarks: FSRS 2.9 ms / 100k cards, SM-2 0.72 ms.
