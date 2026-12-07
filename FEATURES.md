# StudyFrog Features

StudyFrog is an offline-first desktop learning environment built in Rust. It stores all of your learning material as plain, human-readable Markdown files inside a folder on disk (your **vault**) while maintaining a fast local SQLite index (`.studyfrog/index.sqlite`) for spaced-repetition scheduling, search, analytics, and graph visualization.

The current release is **1.4.0** (2026-11-26). Linux builds ship as an AppImage and a tarball. Windows builds run from source; a packaged Windows release is planned.

> Sections 1 to 9 describe the product as a whole. Sections 10 to 13 list what each release added, and section 14 lists changes not yet released. Looking for upcoming roadmap items? See **[PLANNED_FEATURES.md](PLANNED_FEATURES.md)**.

---

## 1. Plain-Text Vault & Knowledge Organization

### Vaults & Multi-Vault Switcher
- **Folder-Backed Vaults:** Any directory on your filesystem can be opened as a vault. Notes, flashcards, questions, stacks, and diary entries live as standard `.md` files with YAML-like front-matter that remain readable and editable in any text editor.
- **Jira-Inspired Vault Switcher:** Switch between recently opened vaults from the top bar using clean, borderless selectable rows that display the folder basename, disambiguate duplicate names with muted ancestor path hints, and reveal full paths on hover.
- **Live Change Detection:** StudyFrog polls the vault directory and incrementally reindexes only modified or renamed files while preserving item identities via 26-character ULIDs.

### Item Kinds
- **Stacks (`kind: stack`):** Folders containing a `_stack.md` file. Stacks organize items into courses, modules, or topics, and can be nested arbitrarily into sub-stacks.
- **Flashcards (`kind: card`):** Two-sided prompt/answer cards separated by `???`, with optional reversible direction (`reversible: true`).
- **Questions (`kind: question`):** Free-response prompts evaluated against a reference answer, optional accepted synonyms (`accepted`), a grading rubric (`rubric`), and a minimum passing score (`min_score`).
- **Notes (`kind: note`):** Rich long-form Markdown documents with optional title-rehearsal support (`rehearse_title: true`).
- **Diary Entries (`kind: diary`):** Structured learning reflections with 1–5 self-assessment scales linked to rehearsal runs, stacks, items, and exams.

### Stack Hierarchy & Cross-Stack References
- **Flexible Stack Hierarchy:** Create standalone top-level stacks or nested sub-stacks. Move any stack under a parent stack or promote a sub-stack to a standalone top-level stack at any time from the stack page (`More actions → Move stack…`) or the stack's `Properties` tab while keeping all item schedules intact.
- **Multi-Stack Membership (`referenced_by`):** An item lives physically in its primary stack folder but can be referenced by any number of additional stacks without duplicating the file.
- **Independent Memory per Stack:** Each stack maintains its own independent FSRS-6 or SM-2 memory state, retention target, familiarity score, and review history for every item it holds or references.

---

## 2. Browsing: Folders View, Items View & Stack Workspace

### Obsidian-Style Folders View
- **Interactive File Tree:** Navigate the vault's directory hierarchy with expand/collapse controls, kind badges, sort options, inline creation (`+Note`, `+Folder`), `F2` rename with automatic Markdown link and image path rewriting, drag-and-drop moving, and undoable deletion.
- **Stack Conversion:** Turn any normal folder into a stack (or unmark a stack back into a normal folder) with a confirmation dialog and one-click undo.

### Structured Items Library & Query Language
- **Sortable, Customizable Table:** Browse all items in the vault, the Inbox, or a specific stack with toggleable columns (`Title`, `Type`, `Status`, `Priority`, `Difficulty`, `Familiarity`, `Due`, `Reviews`, `Stack`, `Also in`, `Subjects`, `Tags`, `Path`).
- **Standard & Query Search:** Filter by text, kind, status, priority, difficulty, or tags, or switch to the structured query language (`kind:card status:learning tag:exam priority:high ORDER BY due ASC`) with live autocomplete.
- **Saved Filters & Bulk Operations:** Save frequent queries as named filters. Select multiple items to bulk-update status, priority, difficulty, tags, primary stack, or stack references, export to PDF, or delete with full undo (`Undo last change`).

### Nine-Tab Stack Workspace
Opening a stack presents a dedicated workspace with nine specialized tabs (remembered per stack):
1. **Summary:** 7-day activity counters, status/priority/type breakdowns, recent item activity, and sub-stack progress bars.
2. **List:** Searchable, filterable item table scoped to the stack, due-date controls, child stack links, and attached PDFs.
3. **Backlog:** Drag-and-drop prioritization and status triage for items in the stack.
4. **Roadmap:** Interactive timeline of stack deadlines, exam dates, and scheduled milestones with zoom controls.
5. **Board:** Status-column Kanban view (`New`, `Learning`, `Review`, `Mastered`, `Paused`) for dragging items across learning stages.
6. **Calendar:** Stack-scoped calendar showing planned study sessions, deadlines, and scheduled reviews.
7. **Reports:** Stack-scoped retention, latency, forecast, and familiarity analytics.
8. **Sub-stacks:** Hierarchical tree of nested sub-stacks with completion and familiarity roll-ups.
9. **Goals:** Editable Markdown learning goals and syllabus checklist stored directly in the stack.

---

## 3. Rich Markdown Editor & Notebook Details View

### Distraction-Free & Split Markdown Editor
- **Write, Preview, and Split Modes:** Edit notes, cards, questions, and stacks with live side-by-side CommonMark + extension preview (`Write`, `Preview`, `Split`).
- **Rich Formatting & Extensions:** Supports pipe tables with column alignment, fenced code blocks with syntax highlighting, `[[Wikilinks]]` with `#heading` and `|label` syntax, underline (`<u>`), palette text colors (`<span style="color:...">`), `[TOC]` table of contents generation, smart list continuation on `Enter`, and customizable text macros.
- **Conflict-Safe Auto-Save:** Automatically saves changes as you type, detects external file edits via content hashing (`Keep mine` / `Reload from disk`), and provides one-click `Revert` and `Delete item…` actions with undo support.

### Four-Tab Details Notebook
The right-hand column of the item editor organizes metadata into a four-tab notebook:
1. **Properties:** Item kind badge, comma-separated tags, subjects and teachers, inline priority and difficulty chips, status selector, parent stack selector (for stacks), PDF source link, and creation/update timestamps.
2. **Schedule:** Current scheduler state (stability, difficulty, interval, due date, review count) and direct due-date / deadline picker.
3. **Relations:** Primary stack and cross-stack reference manager (`Add to stack…` / `Remove`), outbound `[[Wikilinks]]`, and inbound backlinks (`Linked from`).
4. **Learning:** Familiarity curve over time, per-stack familiarity and schedule breakdown, and review history.

---

## 4. Spaced Repetition & Rehearsal Engine

### Dual Scheduling Algorithms (FSRS-6 & SM-2)
- **Per-Stack Scheduler Configuration:** Choose between **FSRS-6** (modern memory-stability and retrievability model with configurable desired retention, e.g. `0.90`) and classic **SM-2** on a per-stack or vault-wide basis.
- **Familiarity Model (`0.0` – `1.0`):** Combines review accuracy, recency, latency, difficulty marks, and exam proximity into a continuous familiarity score that highlights items needing attention and tempers scheduling intervals.

### Flexible Rehearsal Runs
- **Run Modes:**
  - **Flip cards:** Read the prompt, reveal the answer (`Space`), and rate recall (`1` Again, `2` Hard, `3` Good, `4` Easy).
  - **Write answers:** Type your answer before revealing the reference; StudyFrog compares your text offline and suggests a rating.
- **Queue Orders & Presets:** Due first, Lowest recall / familiarity, Newest, Oldest, Hardest, Sequential, or Shuffled, with practice-only drill presets that rehearse without altering the schedule.
- **Pacing & Timing:** Free run, Countdown timer, or Count-up stopwatch, with pause/resume (`P`), difficulty marking (`E` Easy, `M` Medium, `D` Difficult), and reading-speed baseline tracking.
- **Offline Semantic Answer Comparison:** Evaluates typed answers using an optional local embedding model (`all-MiniLM-L6-v2` via `studyfrog-candle`) or fast token/word-overlap similarity when no model is installed.
- **Post-Run Review & Rerate:** Scrollable run summary showing rating distributions, median answer latency, per-item review cards with `Suggested rating` and reading pace (`words in s`), one-click rerating, and an inline learning diary prompt.

---

## 5. Planning, Calendar, Kanban Board & Diary

### Calendar & Review Forecasting
- **Month & Week Views:** Displays planned study sessions, stack deadlines, exam dates, and projected spaced-repetition review loads.
- **Interactive Rescheduling:** Drag scheduled reviews or study sessions to another day, configure recurring study sessions, and set reminder lead times.

### Scrum / Kanban Board
- **Customizable Columns & WIP Limits:** Manage study tasks and cards across board columns with Work-In-Progress (WIP) limits, story point estimates, stack links, drag-and-drop ordering, and full keyboard accessibility.

### Learning Diary & Calibration
- **Structured Self-Assessment:** Log daily or post-rehearsal diary entries using 13 built-in 1–5 scales (such as *Focus & Attention*, *Energy Level*, *Satisfaction & Retention*, *Understanding*, *Confidence*) plus custom user-defined scales.
- **Calibration Analytics:** The Reports screen compares subjective diary ratings against objective review accuracy and familiarity to surface overconfidence or underconfidence trends.

---

## 6. Analytics, Reports, Graph & Achievements

- **Reports & Performance Explorer:** Inspect retention rates, answer-time distributions, 30-day review forecasts, lowest-familiarity items (`Needs attention`), per-stack mastery, and self-assessment calibration.
- **Interactive Link Graph:** Pan, zoom, filter, and click through the vault's `[[Wikilink]]` network (`5,000` nodes rendered in ~4 ms per frame with zero per-frame heap allocations).
- **Achievements:** Unlock global and per-stack milestones for streaks, review volume, mastery percentages, and study consistency, customizable via `achievements.toml`.

---

## 7. PDF Reader, Annotations & Markdown-to-PDF Export

### Built-In PDF Workspace
- **Read & Search:** View PDF documents inside the vault with page thumbnails, zoom, full-text search across all indexed vault PDFs, and page rearranging.
- **Highlights, Notes & Flashcard Extraction:** Highlight passages, attach margin notes, extract regions/images, and turn PDF selections directly into linked StudyFrog notes or flashcards (`source: file.pdf#page=N`).

### Native Markdown-to-PDF Export
- **Pure Rust Layout & Writer:** Export any single item, multi-item library selection, or entire stack (including sub-stacks) to a formatted PDF document with configurable page size (`A4`, `Letter`), margins, font size, title page, clickable table of contents, syntax-highlighted code blocks, tables, embedded images, and live preview.

---

## 8. Import, Export, AI Assistant & Prompt Library

### Versatile Import & Export
- **CSV & TSV with Smart Recovery:** Auto-detects delimiters (`,`, `\t`, `;`, `|`), encodings (UTF-8, Latin-1), headers, and column mappings. Automatically reconstructs unquoted commas and unquoted multiline fields in AI-generated CSV exports and unescapes `\n` / `<br>` line breaks.
- **Anki (`.apkg`) & Obsidian Import:** Import decks, notes, media attachments, and review histories from Anki packages and Obsidian vaults, with automatic discovery of files in common folders.
- **Structured Export:** Export stacks or selections to **Markdown**, **CSV**, **JSON**, **TOML**, or **RON** (with optional scheduling and review history).

### Built-In Prompt Library & Optional AI Assistant
- **Ready-Made Prompt Library:** Six built-in, importer-verified prompts (`Flashcards`, `Questions`, `Whole Stack`, `Notes`, `Summary`, and `Critique`) that instruct any external LLM (Gemini, ChatGPT, Claude) or connected assistant to produce valid StudyFrog CSV batches from attached study material, with one-click clipboard copy and Markdown export.
- **Human-in-the-Loop Assistant:** Optional support for local (`Ollama`) or remote (`OpenAI`-compatible, `Anthropic`) LLM endpoints. The assistant never modifies your vault directly; all proposed notes, cards, and edits are staged for explicit preview and approval.

---

## 9. Appearance, Accessibility & Guardrails

- **Customizable Appearance:** Dark, Light, or System theme, UI scale, text size, layout density, accent color palette, high-contrast mode, and reduced motion, all applied live.
- **Keyboard & Screen-Reader Accessible:** Every interactive control carries an AccessKit role and accessible name (verified in CI by headless `egui_kittest` audits), with keyboard navigation (`Alt+Left` / `Alt+Right` history, `F1` in-app Help & tutorial, keyboard rehearsal).
- **Automated Backups & Profiles:** Create and restore timestamped `.tar.gz` vault backups and switch between user profiles.

---

## 10. Added in 0.5.0

- **Application home & logs:** StudyFrog keeps its settings, provider keys, models and logs in `~/.local/share/studyfrog` (or `$STUDYFROG_HOME`); the old `~/.config/studyfrog` is copied in once and left in place. Every notice goes to `logs/studyfrog.log` and `logs/console.jsonl` (rotated at 5 MB). `studyfrog --print-paths` and `studyfrog logs [--tail N] [--follow] [--json]` show them; Settings > Data lists the paths.
- **Model Context Protocol server:** `studyfrog --mcp [--vault PATH]` serves the vault to AI tools over standard input and output, read-only: a vault summary, stacks, items as Markdown, and a search that uses the query language. "Copy MCP server config" in the Assistant's connections gives the settings block for Claude Desktop, Cursor or Zed. Tools and resources are plain data entries in a registry, and a policy gates tools that write.
- **More assistant providers:** Google Gemini and DeepSeek, with suggested models as buttons.
- **Prompt library:** ten standard prompts (explain at three levels, oral exam, Socratic dialogue and concept map added), grouped in categories, searchable, with options such as the depth of an explanation; a **Prompts** screen in the sidebar.
- **Achievements:** 32 built-in tiers (streaks to 365 days, runs, ratings, mastery, and four tiers per stack), a filter for all, global or one stack, groups by category and stack, and a summary on each stack's page.
- **Reports as CSV:** **Export as CSV** on the Reports screen writes one table to `exports/` in the vault.
- **PDF viewer:** pages stay sharp after the thumbnails were drawn, and full-size pages and thumbnails are cached apart.

---

## 11. Added in 0.6.0

- **Exam mode:** every card and question once, answered in writing, no skipping or going back, scored by the semantic comparison, graded on a combined `A+ / 1+` to `F / 5.0` scale with a pass at 60 %; results in Reports > Runs.
- **Item keys and colours:** `STACK_1`, `FLASHCARD_12` and so on, searchable and copyable; a colour per item that tints the item page, Details, the rehearsal card and the Library row.
- **Learning analytics:** Habits (hour and weekday, fatigue within a run), Leeches and look-alike pairs with a drill, Workload (simulated reviews and study minutes, exam pacer, workload against desired retention), true retention and forgetting curves.
- **Active-recall formats:** cloze deletions, image occlusion, cards extracted from notes, a contrastive side-by-side drill, and a focus timer that logs blocks and offers a diary entry.
- **Control protocol and scripting:** `studyfrog --control-stdio`, `run/control.sock` and `studyfrog ctl`; a standard-library Python client in `python/studyfrog/`; scripts run on a cron schedule or on lifecycle events with their own access level; a Console screen.
- **More MCP:** reports, diary, schedules, the due queue, analytics and PDF pages; staged authoring tools and prompts; undoable structural tools; a localhost HTTP transport with a token; and a client so the Assistant can use external tool servers with your approval.
- **Appearance:** OKLCH palettes with an APCA contrast test, a four-size type scale, tonal surfaces and one primary button per view, and Zen mode (Ctrl+Shift+F, F11).
- **PDF viewer:** sharp at every zoom (including 400 % on a high-density display), caches dropped by last use, measured frame times.
- **Other:** "Test connection" for each provider, per-stack numbers in the CSV export, "Open logs folder", worker events in the log.

---

## 12. Added in 0.7.0 to 0.9.0

- **Linking and comments:** wikilink expansions, a Comments notebook tab, and search filters (0.7.0).
- **Typed active recall in intermittent sessions:** a setup sampling ratio and card views that switch dynamically (0.7.0).
- **Timetable and calendar:** weekly recurring lectures and lessons projected onto the calendar, with daily and weekly schedule views (0.7.0).
- **Editing:** extended macro tokens with `{#...}` escaping, and `-`, `*`, numbered, and `a)` / `b.` list markers (0.7.0).
- **Navigation and profiles:** overhauled profile and vault switchers, a file navigator dialog, and an in-rehearsal comments drawer; a floating burger navigation menu (0.7.0).
- **Mascot:** the Breviceps Macrops rain-frog icon, drawn as vector art across themes (0.7.0).
- **FrogScript:** a domain-specific scripting language (0.8.0), with a ScriptStudio multi-tab workbench and an in-app run console. Scripts run from the console; standard output and standard error are separate streams with filtering. Lifecycle events feed the scripts (0.8.0).
- **FrogCanvas:** a 2D spatial mind map and concept board (0.9.0).
- **PDF cropping:** precision area crops and one-click split navigation (0.9.0).
- **Priority queue:** a continuous priority queue with anti-paralysis slicing of large queues (0.9.0).
- **Match mode and distractor exams:** gamified active recall (0.9.0).
- **FSRS tuning and inline cards:** FSRS parameters tuned automatically from review history, and cards written inline in notes (0.9.0).
- **Offline local assistant:** an internal SLM assistant that runs on this computer (0.9.0).
- **Prompt library in German:** the prompt library's German translations (0.9.0).
- **Transfer and import:** one universal transfer and import dialog (0.9.0).

---

## 13. Added in 1.0.0 to 1.4.0

### 1.0.0
- **Classroom simulation:** a Classroom screen with a simulated AI teacher and students, lecture chat, saved sessions with Markdown export, solo and group assignments with rubric points, turn-in, and teacher grading with a keyword fallback.
- **Mock exams:** a format-selection dialog with six formats, interactive answering, deterministic objective grading, a pass mark setting, a German grade scale, mock exams from notes or from a lecture PDF, and grading by a selected local model.
- **Case studies:** vignette, decision, options, and rubric; scored in runs and by a local model.
- **Math drill:** standard-error problems with optional working rows, hints, and standard scores.
- **Memory game:** a card-matching game with a stopwatch or countdown mode and saved best times.
- **Learn modes:** a canvas to build, check, save, and run custom learning graphs, with a report per mode.
- **Cognitive profile:** item difficulty estimates, learning velocity, answer-time distribution, and consolidation charts.
- **Homework planner:** a Homework screen with tabs, deadlines, reminders, and timetable filtering.
- **Ollama setup assistant:** a hardware audit, local Ollama status, suggested models, and a confirmed model download in the setup wizard.
- **Control protocol:** the widget tree, and commands for the board, diary, reports, calendar, homework, PDF, and stack operations (`studyfrog ctl`).
- **Other:** a FrogScript reference and cookbook in ScriptStudio, hover explanations for every text button, and scheduled and event-bound jobs in the Console.

### 1.1.0 and 1.1.1
- **Redesign:** the whole app moved to the new card, rail, and gradient-headline style, with a violet default accent.
- **Gate fix:** the release CI builds its test binaries without debug info (CI only).

### 1.2.0
- **Folders view:** a file-manager layout with back, forward, and up history, a breadcrumb path bar, a filter field, and grid or list views.

### 1.3.0
- **Match mode:** loads real card and question pairs from the vault.
- **Rehearse setup:** the active preset is highlighted, and run item-limit chips (No limit, 10, 20) are offered.
- **Import and export:** question answer types survive JSON, TOML, RON, and CSV round trips.

### 1.4.0
- **Exam scheduler:** links exams to items and adapts the preparation window from your statistics.
- **Complexity warnings:** a personal warning when a work-in-progress item is more complex than your baseline.

---

## 14. Unreleased (after 1.4.0)

- **Speech-to-text dictation:** hold the push-to-talk button beside a card's answer field to record your voice; release it to transcribe. The transcript fills the answer field, and the model in use is shown. German cards are transcribed in German. Two models are offered in the setup wizard and in Settings > Answers: Parakeet TDT v3 (recommended) and Whisper small. Models download with their size and licence shown, and are checked against SHA-256 before use. Transcription runs in a child process, off the UI thread.
- **Speech runtime on Windows:** the setup wizard downloads the sherpa-onnx runtime, checks it, and loads its libraries on Windows. A failed start says why.
- **Read aloud:** a Read aloud button under English cards reads the prompt with a local voice; the Stop button ends it. German or unset-language cards show "Read aloud is English only for now" and keep their text.
- **Logging:** log configuration can come from a file and from flags (`--log-config`, `--log-level`, `--log-directives`); span helpers carry an ID into every event in a request or command; crash reports include the effective logging configuration and the last 200 log lines.
- **Windows fixes:** the backup archive's settings are valid TOML, creating items works, and the test suite passes on Windows.
- **Performance:** rehearsal, reports, and several screens update their state in place, which cuts the stack memory the debug build needs (BUG-0064, in progress).

