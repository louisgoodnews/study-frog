# Roadmap

Plan of record and release history for StudyFrog. Shipped releases cover `v0.1.0` through `v1.4.0` (plus `[Unreleased]` post-1.4.0 work on `main`), tracked across 84 epics (`EPIC-001`–`EPIC-084`) and 732 issue files in [`docs/issues/`](../../README.md) (`721` `done`, `11` non-done; counted 2026-12-02). Live work and execution order are tracked in [`BOARD.md`](../../BOARD.md) and [`priority-list.md`](../priority-list.md); release history and current status live in [`CHANGELOG.md`](../../../../CHANGELOG.md) and [`STATUS.md`](../../../../STATUS.md).

| Phase / Release | Name | Epics | Status | Detail |
|---|---|---|---|---|
| M0 (`v0.1.0`) | Bootstrap | EPIC-001, EPIC-002 | Done | [M0-bootstrap](M0-bootstrap.md) |
| M1 (`v0.1.0`) | Core domain | EPIC-003, EPIC-004 | Done | [M1-core-domain](M1-core-domain.md) |
| M2 (`v0.1.0`) | Markdown and storage | EPIC-005, EPIC-006 | Done | [M2-markdown-and-storage](M2-markdown-and-storage.md) |
| M3 (`v0.1.0`) | Rehearsal engine | EPIC-007, EPIC-018 | Done | [M3-rehearsal-engine](M3-rehearsal-engine.md) |
| M4 (`v0.1.0`) | UI shell | EPIC-008, EPIC-009 | Done | [M4-ui-shell](M4-ui-shell.md) |
| M5 (`v0.1.0`) | Calendar and board | EPIC-010, EPIC-011 | Done | [M5-calendar-and-board](M5-calendar-and-board.md) |
| M6 (`v0.1.0`) | SLM comparison & rehearsal insights | EPIC-012, EPIC-013, EPIC-019 | Done | [M6-slm-comparison](M6-slm-comparison.md) |
| M7 (`v0.1.0`) | Achievements and reporting | EPIC-014, EPIC-015 | Done | [M7-achievements-and-reporting](M7-achievements-and-reporting.md) |
| M8 (`v0.1.0`) | Extensibility, UI rework & knowledge workspace | EPIC-016, EPIC-017, EPIC-020, EPIC-021 | Done | [M8-extensibility-and-plugin-boundaries](M8-extensibility-and-plugin-boundaries.md) |
| M9 (`v0.2.0`) | Documents (PDF) | EPIC-022 | Done | [M9-documents](M9-documents.md) |
| M10 (`0.3.0`, `0.3.1`) | Usability and insight (2026-11-03) | EPIC-023, EPIC-025 | Done | [M10-usability-and-insight](M10-usability-and-insight.md) |
| M11 (`0.4.0`–`0.4.3`) | Diary, calmer UI, writing, prompts, appearance, tabs & CSV import | EPIC-024, EPIC-026, EPIC-027, EPIC-031 | Done | [M11-diary](M11-diary.md) |
| M12 (`0.5.0`, `0.6.0`) | External models, PDF optimization, Python API, achievements, prompts, item keys & colour, exam mode, analytics & forecasting, active-recall formats, UI psychophysics, MCP & CLI control | EPIC-028 to EPIC-030, EPIC-032 to EPIC-038 | Done | [M12-models-and-extensibility](M12-models-and-extensibility.md) |
| M13 (`0.6.1`, `0.7.0`) | Universal item linking, typed recall sampling, modularity, guided prompts, nav/file UX, timetable, macros, lists, mascot & scriptrunner | EPIC-039 to EPIC-048 | Done | [priority-list](../priority-list.md) |
| `0.7.1`–`0.8.0` | ScriptStudio & FrogScript DSL, job scheduling, execution logging | EPIC-049 | Done | [RELEASE_NOTES_0.8.0](../../../RELEASE_NOTES_0.8.0.md) |
| `0.9.0` | FrogCanvas, PDF crop/split, priority queue, match mode, FSRS auto-tuning & offline SLM assistant | EPIC-050 to EPIC-055 | Done | [RELEASE_NOTES_0.9.0](../../../RELEASE_NOTES_0.9.0.md) |
| M14 (`v1.0.0`) | Academic workstation, CLI control coverage, rehearsal polish, learn-mode platform & classroom simulation | EPIC-056 to EPIC-066, EPIC-068 | Done | [v1.0.0-roadmap](../../../v1.0.0-roadmap.md) |
| `v1.1.0`–`v1.1.1` | In-house logging/debugging (`EPIC-071` done), gradient dashboard redesign (`EPIC-070` done), wizard & choice rollout | EPIC-069 to EPIC-073 (`EPIC-069`, `EPIC-072` and `EPIC-073` closed 2026-11-29) | Done | [RELEASE_NOTES_1.1.0](../../../RELEASE_NOTES_1.1.0.md) |
| `v1.2.0` | Nautilus-style Folders view redesign & Home three-column fix (`BUG-0057`) | EPIC-074 | Done | [RELEASE_NOTES_1.2.0](../../../RELEASE_NOTES_1.2.0.md) |
| `v1.3.0` | Vault-sourced Match mode, wrapping/preset/import polish (`STORY-0243`, `0249`–`0251`, `BUG-0058`–`0060`) | EPIC-075 | Done | [RELEASE_NOTES_1.3.0](../../../RELEASE_NOTES_1.3.0.md) |
| `v1.4.0` | Exam scheduler with adaptive prep window & personalized authoring guardrails | EPIC-076, EPIC-077 | Done | [RELEASE_NOTES_1.4.0](../../../RELEASE_NOTES_1.4.0.md) |
| `[Unreleased]` | Post-1.4.0 serious-games phases, bio recording, companion frog, progress analysis (`STORY-0254`), learner-type research (`EPIC-082`) & completed speech/PDF-ink slices | EPIC-078 to EPIC-082 | Done on `main` | [serious-games-strategy](serious-games-strategy.md) |
| Active & Open | Benchmarking, voice research, touch PDF editor | EPIC-067, EPIC-083, EPIC-084 | Open (11 non-done issues) | [Current Phase Status](#current-phase-status--open-items) |
| M15 (planned) | Platform-agnostic build: the gate, IPC and process control, paths and private files, and Windows and macOS packaging | EPIC-085 to EPIC-088 | Backlog | [M15-platform-agnostic-build](M15-platform-agnostic-build.md) |

## Current Phase Status & Open Items

- **Latest release:** `v1.4.0` (2026-11-26), followed by `[Unreleased]` work on `main`: `EPIC-078`–`EPIC-082`, `STORY-0254`, `EPIC-050`/`STORY-0256`, `STORY-0258`–`0262`, `STORY-0264`–`0266`, `BUG-0061`–`0063`, `STORY-0205`/`TASK-0286`, `DEC-0006`–`DEC-0017`, and the WIP (`10` per `DEC-0017`) and budget-test rules.
- **Issue inventory (from `docs/issues/`; matches [`BOARD.md`](../../BOARD.md) as regenerated 2026-12-02):** `732` total issues — `721` `done`, `11` non-done. Backlog (5): `EPIC-083`, `EPIC-084`, `STORY-0268`, `STORY-0270`, `STORY-0271`. Ready (1): `EPIC-067`. In progress (3/10 WIP per `DEC-0017`): `STORY-0203`, `STORY-0269`, `STORY-0272`. Review (2): `STORY-0263`, `STORY-0267`. Blocked (0).
- **Execution order:** [`priority-list.md`](../priority-list.md).

1. **`EPIC-067` (`ready`) — Performance benchmarking.** `STORY-0201`, `STORY-0202`, `STORY-0204`, and `STORY-0205` (`TASK-0285`, `TASK-0286`) are `done`. `STORY-0203` is `in_progress` (WIP 1/10): `DEC-0006` confirmed provisional budgets as UX thresholds and `homebox-ref` baselines (runs 2–4), and `fsrs_schedule_100k` idle spread is 1.68% (5.04% floor); the remaining 27/28 cases await quiet idle-machine spread runs (blocked on `2026-12-02` by core contention) and owner budget/regime confirmation.
2. **`EPIC-082` (`done`) — Learner types and modality.** `EPIC-082` and all four follow-ups (`STORY-0258`, `STORY-0259`, `STORY-0260`, `STORY-0261`) are `done` on `main`.
3. **`EPIC-083` (`backlog`) — Voice handling research.** `STORY-0262` (Whisper small spike on `candle` vs `sherpa-onnx`; `DEC-0009`: no-go `candle`, `sherpa-onnx` candidate) is `done`. In `in_progress` (WIP slots 2/10 and 3/10): `STORY-0269` (Parakeet TDT v3 measured through `sherpa-onnx`; awaiting quiet interleaved batch with `candle` and written go/no-go) and `STORY-0272` (English card read-aloud via official `Kokoro-82M` `af_heart` RTF 0.661; awaiting `DEC-0016` Step 1 OOV measurement/licence checks and owner budget/voice decisions). In `backlog`: `STORY-0270` (rescoped per `DEC-0014`/`DEC-0015` to eSpeak-ng-gated German Piper spike through `sherpa-onnx`) and `STORY-0271` (speech-runtime ADR, blocked on `STORY-0269` and `STORY-0270`).
4. **`EPIC-084` (`backlog`) — PDF editor with touch support.** `STORY-0264` (PDF strokes sidecar `name.pdf.ink.toml`), `STORY-0265` (pinch zoom and one-finger pan, 44 pt touch targets per `DEC-0008`), `STORY-0266` (touch/pen Write mode per `DEC-0007`), and `BUG-0061`–`BUG-0063` (`DEC-0010`/`DEC-0011`) are `done`. In `review` (2): `STORY-0263` (research note merged, awaiting owner handwriting samples and recogniser benchmarks) and `STORY-0267` (Step 1 manual-entry review dialog merged, awaiting `DEC-0012` Step 2 samples, threshold, and off-thread recogniser). In `backlog`: `STORY-0268` (opt-in cloud handwriting recognition, blocked on `STORY-0267` and owner provider/localhost decisions).
5. **`EPIC-070` (`done` in `docs/issues/`) — M4 verification follow-up.** `EPIC-070` (`6/6` children `done`) still carries three Medium UI/control defects recorded in M4 verification (`reports bio` returning `null` figures in `--control-stdio`, `rating_buttons`/`kit::pill` APCA contrast failures on plain/tinted cards, and `item_surface`/`page_fill` omitting high-contrast `90/75` APCA targets) pending remediation in a follow-up milestone.

## M0 Bootstrap

Workspace, guardrails and documentation exist; nothing else.

**Entry:** Repository exists with an initial commit.

**Exit criteria:**
- `cargo check --workspace` passes with all 12 crates
- `scripts/check.sh` runs fmt, clippy, test, line-count and exits 0 on the tree
- `scripts/check.sh` fails when a `.rs` file exceeds 250 lines (demonstrated)
- Dependency-direction check fails on a forbidden edge (demonstrated)
- All docs in the required tree exist; ADRs 0001-0005 written
- M0 issues seeded in `docs/issues/`

**Work breakdown:**
- **EPIC-001** Workspace and guardrails
  - **STORY-0001** Workspace skeleton
    - TASK-0001 Convert to Cargo workspace
    - TASK-0002 Create crate skeletons with doc comments
    - TASK-0003 Dependency-direction check script
  - **STORY-0002** Guardrail scripts
    - TASK-0004 scripts/check.sh
    - TASK-0005 scripts/linecount.sh
    - TASK-0006 impl-block scan for P1
- **EPIC-002** Documentation library
  - **STORY-0003** Core docs and ADRs
    - TASK-0007 Vision, architecture, principles, glossary
    - TASK-0008 ADRs 0001-0005
  - **STORY-0004** Roadmap and issue tracking
    - TASK-0009 Roadmap and phase files
    - TASK-0010 Issue format and README
    - TASK-0011 Specs, research, contributing guides

## M1 Core domain

Pure data types and the scheduling algorithm.

**Entry:** M0 exit met.

**Exit criteria:**
- `studyfrog-core` defines ids, Stack, Note, Card, Question, Review, Run and event types, data only
- FSRS and SM-2 pass proptests and golden vectors
- `cargo bench -p studyfrog-srs` baseline recorded
- No `impl` behaviour blocks (scan passes)

**Work breakdown:**
- **EPIC-003** Core domain types
  - **STORY-0005** Identity and content types
    - TASK-0012 Id newtypes and arena indices
    - TASK-0013 Stack, Note, Card, Question structs
  - **STORY-0006** Review and run data
    - TASK-0014 Review and Rating types
    - TASK-0015 Run and event types
- **EPIC-004** SRS scheduling
  - **STORY-0007** FSRS implementation
    - TASK-0016 FSRS pure functions
    - TASK-0017 FSRS property and golden tests
  - **STORY-0008** SM-2 baseline
    - TASK-0018 SM-2 functions
    - TASK-0019 SRS criterion benchmark

## M2 Markdown and storage

Vault files parse into core types and are indexed in SQLite.

**Entry:** M1 exit met.

**Exit criteria:**
- A fixture vault of 10k notes scans, parses and indexes under budget
- `parse(render(x)) == x` property holds for all kinds
- Renaming a file keeps history (id-based)
- Corrupt files are reported, not fatal
- Migrations apply on an empty DB and on the previous version

**Work breakdown:**
- **EPIC-005** Markdown and front-matter
  - **STORY-0009** Front-matter parse and render
    - TASK-0020 Schema structs and validation
    - TASK-0021 Fence splitter and serde-saphyr parsing
    - TASK-0022 Round-trip property test
  - **STORY-0010** Body parsing
    - TASK-0023 Wikilink extraction
    - TASK-0024 Card and question section split
- **EPIC-006** Storage
  - **STORY-0011** SQLite schema and migrations
    - TASK-0025 Initial schema
    - TASK-0026 Migration runner
  - **STORY-0012** File layer and index sync
    - TASK-0027 Vault scanner
    - TASK-0028 Incremental reindex
    - TASK-0029 File watcher

## M3 Rehearsal engine

Headless rehearsal runs with latency capture and SRS updates.

**Entry:** M2 exit met.

**Exit criteria:**
- A scripted run (test harness) produces the expected event log
- Latency excludes paused time (tested)
- Run results update SRS state and persist
- Crash recovery marks runs aborted
- Rehearsal step bench under budget

**Work breakdown:**
- **EPIC-007** Rehearsal engine
  - **STORY-0013** Run state machine
    - TASK-0030 Run input types and transition errors
    - TASK-0031 Transition functions
    - TASK-0071 Requeue on Again and schedule effect
  - **STORY-0014** Latency capture
    - TASK-0032 Injected monotonic clock
    - TASK-0033 Persist run events
  - **STORY-0015** Queue selection
    - TASK-0034 Spaced (due-first) queue with daily budgets
    - TASK-0035 Rehearsal benchmark
  - **STORY-0033** Run plans, orders and filters
    - TASK-0068 Run plan types in core
    - TASK-0069 Practice orders
    - TASK-0070 Queue filters
    - TASK-0072 Persist run plan (schema v2)
- **EPIC-018** Service layer completion (M3 follow-up)
  - **STORY-0034** Stack settings, SM-2, budgets and filter persistence
    - TASK-0074 Persist the run filter
    - TASK-0075 Stack settings in the index
    - TASK-0076 SM-2 in the service
    - TASK-0077 Per-stack daily budgets

## M4 UI shell

First usable desktop app: browse, edit, rehearse.

**Entry:** M3 exit met; ADR 0002 accepted.

**Exit criteria:**
- App launches and opens a vault
- User can create a stack, write a card, rehearse it with the keyboard, and see it rescheduled
- Markdown editor with preview works
- Link graph renders 5k nodes at 60 fps with no per-frame allocation
- `update` layer has unit tests; UI crate holds no business logic

**Work breakdown:**
- **EPIC-008** UI shell
  - **STORY-0016** App frame
    - TASK-0036 eframe window and navigation
    - TASK-0037 Elm-style update loop and effects
  - **STORY-0017** Stack browser and rehearsal screen
    - TASK-0038 Stack browser
    - TASK-0039 Rehearsal screen
    - TASK-0073 Run setup screen (plan picker)
- **EPIC-009** Editor and graph
  - **STORY-0018** Markdown editor and preview
    - TASK-0040 Editor widget
    - TASK-0041 Preview renderer
  - **STORY-0019** Link graph view
    - TASK-0042 Force-directed layout (SoA)
    - TASK-0043 Graph render benchmark

## M5 Calendar and board

Planning and task management.

**Entry:** M4 exit met.

**Exit criteria:**
- Sessions can be scheduled, linked to stacks, and recur
- Board enforces WIP limits (property-tested)
- Drag and push semantics work in the UI
- Calendar and board persist across restarts

**Work breakdown:**
- **EPIC-010** Calendar and planning
  - **STORY-0020** Session planning
    - TASK-0044 Session model and recurrence
    - TASK-0078 Local time zone and local-day windows
    - TASK-0079 Persist sessions
    - TASK-0045 Calendar view
- **EPIC-011** Scrum/kanban board
  - **STORY-0021** Board model
    - TASK-0046 Columns and WIP limits
    - TASK-0047 Move and push semantics
    - TASK-0080 Persist the board
  - **STORY-0022** Board UI
    - TASK-0048 Board view with drag and drop

## M6 SLM comparison

Local SLM scoring of free-text answers.

**Entry:** M4 exit met (M5 not required); ADR 0004 spike run.

**Exit criteria:**
- ADR 0004 Accepted with measured numbers
- User types an answer and receives a score and verdict offline
- Scoring proptests pass; p95 latency within budget
- Runtime swappable behind `SlmRuntime` (second impl or test double proves it)

**Work breakdown:**
- **EPIC-012** SLM runtime
  - **STORY-0023** Runtime trait and implementation
    - TASK-0049 SlmRuntime trait
    - TASK-0050 candle embedder and spike
    - TASK-0051 Model management
- **EPIC-013** Comparison scoring
  - **STORY-0024** Scoring contract
    - TASK-0052 Score functions
    - TASK-0053 Scoring property tests
  - **STORY-0025** UI integration
    - TASK-0054 Answer input in rehearsal
    - TASK-0055 SLM benchmark
- **EPIC-019** Rehearsal insights (added during M6; `STORY-0035`)
  - Marks (`easy`, `medium`, `difficult`), reading-speed rating suggestions, post-run review, stored answer scores, word-matching mode, and native folder dialog (`TASK-0081`–`TASK-0092`)

## M7 Achievements and reporting

Motivation and insight.

**Entry:** M3 and M4 exit met.

**Exit criteria:**
- Stack and global achievements unlock from run data
- Retention curve, latency distribution and review-load forecast are shown
- Forecast backtest error reported on real or simulated history
- Reports compute within budget on 100k reviews

**Work breakdown:**
- **EPIC-014** Achievements
  - **STORY-0026** Rule engine
    - TASK-0056 Rule data model
    - TASK-0057 Evaluator
  - **STORY-0027** Achievement UI
    - TASK-0058 Achievements screen and toasts
- **EPIC-015** Reporting and forecasting
  - **STORY-0028** Retention and latency reports
    - TASK-0059 Retention curves
    - TASK-0060 Latency distributions
  - **STORY-0029** Forecasting
    - TASK-0061 Review-load forecast
    - TASK-0062 Report screens

## M8 Extensibility and plugin boundaries

Explicit extension points and release readiness.

**Entry:** M1-M7 exit met.

**Exit criteria:**
- Documented extension traits exist for card types and importers
- An example extension is built without modifying core crates
- Profiling pass done; all benchmarks within budget
- Linux package (AppImage or Flatpak) builds from CI

**Work breakdown:**
- **EPIC-016** Plugin boundaries
  - **STORY-0030** Extension traits
    - TASK-0063 Define extension points
    - TASK-0064 Registry as plain data
  - **STORY-0031** Example extension
    - TASK-0065 Example card type or importer
- **EPIC-017** Release hardening
  - **STORY-0032** Performance and packaging
    - TASK-0066 Profiling pass
    - TASK-0067 Linux packaging
- **EPIC-020** UI rework (added during M8; `STORY-0036`–`STORY-0037`)
  - Top bar, sidebar and menus, global search, notification list, nested stacks, and Create dialog (`TASK-0093`–`TASK-0099`)
- **EPIC-021** Knowledge workspace (added during M8; `STORY-0040`–`STORY-0053`)
  - Item page and Markdown editor, pictures, priority/difficulty, subjects/teachers, performance explorer, backups, profiles, and AI assistant

## M9 Documents (PDF)
See [M9-documents](M9-documents.md): EPIC-022, STORY-0054 and TASK-0109 to TASK-0122.

## M10 Usability and insight (0.3.0)
See [M10-usability-and-insight](M10-usability-and-insight.md), with the priority order in four waves: EPIC-023, STORY-0055 to STORY-0070, BUG-0001 and TASK-0126 to TASK-0184.
The diary (STORY-0068, TASK-0170 to TASK-0174) moved to M11 on 2026-11-03.

## M11 Diary, a calmer UI, writing and prompts (0.4.0 – 0.4.3)
See [M11-diary](M11-diary.md): EPIC-024 (STORY-0068, STORY-0073) and EPIC-026 (STORY-0074 to STORY-0079, BUG-0007, BUG-0008, TASK-0197 to TASK-0220) and EPIC-027 (STORY-0080, STORY-0081, TASK-0221 to TASK-0227). STORY-0082 (PDF export, TASK-0228 to TASK-0232) was added to EPIC-026 on 2026-11-04.
0.4.1–0.4.3 adds EPIC-031: STORY-0093 (details view notebook overhaul), STORY-0094 (create menu due date and priority), STORY-0095 (note creation modal expansion and write view), STORY-0099 (simplify vault switcher menu), STORY-0100 (move stack between parent stack and standalone), STORY-0101 (delete item from viewer and editor), and BUG-0011 to BUG-0015 (CSV/TSV importer auto-detection, multiline/comma recovery, escaped newlines, card title length, and rehearsal wrapping/scrolling).

## M12 External models, analytics & forecasting, exam mode, UI psychophysics, MCP, and CLI control protocol (0.5.0 – 0.6.0)

External model integrations, high-performance legible PDF reading, Python modding API, exam run mode, behavioral learning analytics & FSRS workload forecasting, rich active-recall formats, evidence-based UI/UX refinement, Model Context Protocol (MCP) server/client, and interactive CLI control protocol with `~/.local/` application files and logs.

See [M12-models-and-extensibility](M12-models-and-extensibility.md).

**Entry:** M11 exit met (0.4.0 – 0.4.3 released).

**Exit criteria:**
- External model API integration for Google Gemini and Deepseek functioning in the Assistant and Rehearsal Exam screens
- PDF viewer pages remain crisp and legible across all zoom settings and fit modes; rendering performance meets 60 fps target
- Python API exposed for StudyFrog, enabling modding plugins and automation via cron triggers, event listeners, or in-app console
- Exam run mode with strict one-way progression, mandatory written answers, semantic comparison, and percentage grading (`60%` pass threshold `D`/`4.0`, `5%` bands up to `95%–100%` `A+`/`1+`)
- Behavioral learning analytics (chronotype, session fatigue, leeches/interference, stability-tier survival, True Retention) and FSRS state-simulation forecasting (study minutes, Exam Deadline Pacer, CMRR)
- Inline Cloze deletions, Image Occlusion cards, Note-to-Card inline extraction, Contrastive drills, and top-bar Pomodoro focus timer
- Perceptual OKLCH color calibration, WCAG 3 APCA contrast verification, 60–75 cpl typographic measure, border de-cluttering, and Zen focus mode
- Model Context Protocol (MCP) server (`studyfrog-app --mcp`) and built-in Assistant MCP client host backed by a plain-data `McpRegistry`
- Interactive CLI control protocol (`studyfrog-app ctl` / `--control-stdio`) with full application control and `~/.local/share/studyfrog/` logs and configurations

**Work breakdown:**
- **EPIC-028** Extensibility, plugin modding, and Python API
  - **STORY-0083** Google Gemini in models for StudyFrog
  - **STORY-0084** Deepseek in models for StudyFrog
  - **STORY-0085** Performance optimization in StudyFrog pdf-viewer
  - **BUG-0010** PDF pages are illegible depending on zoom or page fit mode
- **EPIC-029** Expanded achievements and per-stack progression
  - **STORY-0086** Expanded achievement catalog and milestone tiers
  - **STORY-0087** Per-stack achievement UI and filtering
- **EPIC-030** Prompt expansion
  - **STORY-0088** Multi-level file explanation prompt
  - **STORY-0089** Interactive file examination and feedback prompt
  - **STORY-0090** Socratic dialogue and active inquiry prompt
  - **STORY-0091** Concept mapping and prerequisite analysis prompt
  - **STORY-0092** Prompt library categorization and parameterized execution UI
    - TASK-0233 Move prompt library to standalone left sidebar navigation
  - **STORY-0254** Generate a layman-interpretable analysis report from an Assistant prompt (added post-`1.4.0`, `done`)
- **EPIC-032** Item keys, colorization, and reporting export
  - **STORY-0096** Item keys for querying
  - **STORY-0097** Item colorization with color picker and viewer background styling
  - **STORY-0098** Reporting export as CSV
  - **STORY-0123** Colorization field for items influencing details and rehearsal view background
- **EPIC-033** Exam run mode with mandatory text entry, semantic comparison, and percentage grading
- **EPIC-034** Behavioral learning analytics, FSRS optimizer, and workload forecasting
  - **STORY-0102** Chronobiological hour-of-day and day-of-week performance telemetry
  - **STORY-0103** Within-session cognitive fatigue and pacing decay analysis
  - **STORY-0104** Leech diagnostics, interference detection, and confusion clusters
  - **STORY-0105** FSRS state-simulation forecasting, study-minute projection, and exam deadline pacer
  - **STORY-0106** Workload-versus-retention simulator and minimum recommended retention (CMRR)
  - **STORY-0107** Empirical forgetting curves, true retention, and stability-tier survival analysis
- **EPIC-035** Rich active-recall formats, inline note extraction, and focus workflows
  - **STORY-0108** Inline cloze deletions in flashcards and notes
  - **STORY-0109** Image occlusion cards for diagrams, slides, and PDF figures
  - **STORY-0110** Inline flashcard and question extraction from Markdown notes
  - **STORY-0111** Contrastive side-by-side drill for confused and interfering items
  - **STORY-0112** Pomodoro focus timer with automatic learning diary and session logging
- **EPIC-036** Evidence-based UI aesthetics, perceptual color science, and cognitive-load UX refinement
  - **STORY-0113** Perceptual OKLCH color palette calibration and WCAG 3 APCA contrast verification
  - **STORY-0114** Psychophysical typographic measure, modular hierarchy, and tabular numerals
  - **STORY-0115** Low-entropy surface elevation, border de-cluttering, and Gestalt proximity spacing
  - **STORY-0116** Distraction-free Zen focus mode and zero-layout-shift interaction polish
- **EPIC-037** State-of-the-art Model Context Protocol (MCP) server, client host, and extensible registry
  - **STORY-0117** Pure JSON-RPC 2.0 MCP protocol engine and extensible plain-data capability registry
  - **STORY-0118** StudyFrog MCP server resources and read-only search, analytics, and forecast tools
  - **STORY-0119** Annotated MCP authoring tools, human-in-the-loop staging, and parameterized MCP prompts
  - **STORY-0120** CLI stdio MCP server mode and localhost Streamable HTTP transport
  - **STORY-0121** Built-in Assistant MCP client host for external academic tool servers
- **EPIC-038** CLI control protocol for interactive AI agent application operation
  - **STORY-0122** StudyFrog application files in ~/.local/ with logs and configurations
  - **STORY-0124** Interactive CLI control protocol and console log streaming for AI agents

## M13 Linking, recall sampling, UX overhaul, timetable & scriptrunner (`0.6.1` – `0.7.0`)

Shipped across `v0.6.1` (`EPIC-039`–`EPIC-042`, 2026-11-10) and `v0.7.0` (`EPIC-043`–`EPIC-048`, 2026-11-10). Resolves the earlier M12/M13 placement of `EPIC-039`: `EPIC-039` was labelled `m12` when seeded, then shipped as Wave 1 of M13 (`0.6.1`).

- **EPIC-039** (`done`) Universal item linking between stacks, cards, questions, answers, and notes (`STORY-0135` item comments)
- **EPIC-040** (`done`) Intermittent typed active recall and flexible rehearsal presentation (`STORY-0136`)
- **EPIC-041** (`done`) Modularity: system-driven application architecture and decoupled background services
- **EPIC-042** (`done`) Interactive AI content generation and parameter-guided prompt workflows (`STORY-0137`)
- **EPIC-043** (`done`) Navigation, profile, and file management UX overhaul (`STORY-0138`–`STORY-0140`)
- **EPIC-044** (`done`) Timetable schedule planner and daily/weekly calendar views (`STORY-0141`, `STORY-0142`)
- **EPIC-045** (`done`) Macro library expansion and escaping syntax (`STORY-0143`, `STORY-0144`)
- **EPIC-046** (`done`) Markdown viewer list syntax enhancements (`STORY-0145`)
- **EPIC-047** (`done`) Brand mascot icon and consolidated navigation UX (`STORY-0146`, `STORY-0147`)
- **EPIC-048** (`done`) Scriptrunner environment and internal application automation API (`STORY-0148`)

## `0.7.1` – `0.8.0` Scripting & FrogScript

- **EPIC-049** (`done`, `v0.7.1` & `v0.8.0`, 2026-11-11) Expanded scripting environment, DSL, job scheduling, and execution logging (`STORY-0149`–`STORY-0152`: ScriptStudio & FrogScript DSL, ad-hoc/cron/event-driven jobs, stdout/stderr execution logging).

## `0.9.0` Spatial Canvas, Priority Queue, Match & Offline SLM

Shipped in `v0.9.0` (2026-11-16; [RELEASE_NOTES_0.9.0](../../../RELEASE_NOTES_0.9.0.md)):
- **EPIC-050** (`done`) FrogCanvas: 2D Spatial Mind-Map and Concept Board
- **EPIC-051** (`done`) PDF Precision Area Cropping and 1-Click Split Navigation
- **EPIC-052** (`done`) Continuous Priority Queue and Anti-Paralysis Slicing
- **EPIC-053** (`done`) Gamified and Multi-Modal Active Recall
- **EPIC-054** (`done`) FSRS Auto-Tuning and Inline Card Capture
- **EPIC-055** (`done`) Offline Local SLM Internal Assistant (`STORY-0206` Ollama setup assistant added in `1.0.0`)

## M14 Academic Workstation (`v1.0.0`)

Tagged `v1.0.0` (2026-11-25; [v1.0.0-roadmap](../../../v1.0.0-roadmap.md), [RELEASE_NOTES_1.0.0](../../../RELEASE_NOTES_1.0.0.md)).
- **EPIC-056** (`done`) Homework and Assignment Planner: Due Dates, Reminders, and Timetable Integration (`STORY-0165`–`0167`)
- **EPIC-057** (`done`) UI/UX Streamlining, Universal Import Hub, and Cognitive De-Cluttering (`STORY-0168`–`0170`, `0188`–`0189`)
- **EPIC-058** (`done`) In-GUI FrogScript Wiki and Interactive Documentation (`STORY-0171`, `0172`)
- **EPIC-059** (`done`) Memory Mode Rehearsal: Card-Flipping Pair Concentration Drill Against Time (`STORY-0173`–`0175`)
- **EPIC-060** (`done`) Persistent Cognitive Profiling, Interaction Telemetry, and User Modeling (`STORY-0176`–`0178`)
- **EPIC-061** (`done`) Scenario-Based Case Studies, Diagnostic Decision Matrices, and Semantic Verification (`STORY-0179`–`0181`, `0199`–`0200`)
- **EPIC-062** (`done`) Psychometric Formula Engine, Step-by-Step Calculation Drills, and Math Gamification (`STORY-0182`–`0184`)
- **EPIC-063** (`done`) Altklausur Lab: Simulated Mock Exams, Slide Extraction, and University Grade Scale (`STORY-0185`–`0187`, `STORY-0207`)
- **EPIC-064** (`done`) CLI control protocol coverage for the new features
- **EPIC-065** (`done`) Rehearsal view: item size, previous ratings and item colour
- **EPIC-066** (`done`) Learn-mode research platform: visual node-based technique editor (`STORY-0198`)
- **EPIC-068** (`done`) Classroom simulation: AI-driven lectures, simulated students, group tasks, and graded submissions (`STORY-0208`–`0211`)

## `v1.1.0` – `v1.4.0` Releases

- **`v1.1.0` & `v1.1.1` (2026-11-26):**
  - **EPIC-071** (`done`) In-house logging and debugging: `studyfrog-log` and `studyfrog-debug`, written without external crates (`STORY-0219`)
  - Initial implementation rollout for `EPIC-069` (first-run wizard), `EPIC-070` (dashboard redesign), `EPIC-072` (choice questions), and `EPIC-073` (violet-to-pink whole-app redesign); see [Current Phase Status & Open Items](#current-phase-status--open-items) for the remaining verification and defect-fix items. `v1.1.1` fixed the CI test linker configuration.
- **`v1.2.0` (2026-11-26):**
  - **EPIC-074** (`done`) Folders view redesign: Nautilus/Thunar-style file manager with view switcher, icon grid, detailed list, and sorting (`BUG-0057` Home three-column overflow fix)
- **`v1.3.0` (2026-11-26):**
  - **EPIC-075** (`done`) Make Match mode usable: source real front/back pairs from vault flashcards and questions with stack selection and playable tile layout (`STORY-0244`, `STORY-0245`), alongside `STORY-0243`, `STORY-0249`–`0251`, and `BUG-0058`–`0060`
- **`v1.4.0` (2026-11-26):**
  - **EPIC-076** (`done`) Exam scheduler: automatically schedule exam-linked stacks and items within a user-set or stats-proposed week window (`STORY-0246`–`0248`)
  - **EPIC-077** (`done`) Personalized item-complexity guardrails during authoring based on user retention history (`STORY-0252`)

## Post-1.4.0 (`[Unreleased]` Completed on `main`) & Future Epics

Shipped on `main` after `v1.4.0` (see [`CHANGELOG.md`](../../../../CHANGELOG.md) under `[Unreleased]` and [serious-games-strategy](serious-games-strategy.md)):
- **EPIC-078** (`done`) Bio recording: log when the user eats, drinks, or sleeps and report on it (`STORY-0253`)
- **EPIC-079** (`done`) More game modes for learning: make studying and active recall feel like a game
- **EPIC-080** (`done`) Rehearsal modes: initial learning (encoding) vs. active recall grounded in serious-games science (`ADR-0015`)
- **EPIC-081** (`done`) StudyFrog as Tamagotchi: companion frog, achievement-unlocked skins, and non-punitive gamification (`STORY-0255`)
- **EPIC-030 / `STORY-0254`** (`done`) Plain-language "My progress" analysis tab in the Assistant

- **EPIC-082** (`done`) Research into learner types (auditory, visual and others) and how StudyFrog could support them (`STORY-0258`–`STORY-0261` `done`)
- **EPIC-083 / `STORY-0262`** (`done`) Spike: local Whisper on the reference machine (`DEC-0009`: no-go for `candle`, `sherpa-onnx` candidate)
- **EPIC-084 / `STORY-0264`–`STORY-0266` & `BUG-0061`–`BUG-0063`** (`done`) PDF strokes sidecar (`name.pdf.ink.toml`), pinch zoom and one-finger pan, touch/pen Write mode, and follow-up UI/touch fixes (`DEC-0007`, `DEC-0008`, `DEC-0010`, `DEC-0011`)

Open & Future Epics (tracked in [Current Phase Status & Open Items](#current-phase-status--open-items)):
- **EPIC-067** (`ready`) Performance benchmarking and continuous improvement (`STORY-0203` `in_progress`)
- **EPIC-083** (`backlog`) Research into voice handling: local models for speech comprehension and emission (`STORY-0262` `done`; `STORY-0269`, `STORY-0272` `in_progress`; `STORY-0270`, `STORY-0271` `backlog`)
- **EPIC-084** (`backlog`) PDF editor with touch support: handwritten notes on PDFs, converted into Markdown notes (`STORY-0264`–`STORY-0266` `done`; `STORY-0263`, `STORY-0267` `review`; `STORY-0268` `backlog`)

