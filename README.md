# StudyFrog

![Release](https://img.shields.io/badge/release-v1.6.0-blue)
![License](https://img.shields.io/badge/license-GPL--3.0--or--later-green)
![Rust](https://img.shields.io/badge/rust-1.99%2B-orange)
![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-informational)
![Languages](https://img.shields.io/badge/languages-45-blueviolet)
![Offline--first](https://img.shields.io/badge/offline--first-yes-brightgreen)

A cross-platform desktop learning app (Linux, Windows, and macOS). Your notes, flashcards, questions, and learning diary entries are plain Markdown
files in a folder (the *vault*); StudyFrog adds the learning system on top: spaced-repetition scheduling, timed
rehearsal, a planning calendar, Kanban boards, a learning diary, PDF reading and export, reports, and an optional AI
assistant with a parameterized prompt library. Everything works offline and your files stay readable without it.

Written in Rust as a functional, data-oriented Cargo workspace (no OOP idioms).

For a complete guide to everything StudyFrog offers today, see **[FEATURES.md](FEATURES.md)**. For upcoming roadmap epics and stories, see **[PLANNED_FEATURES.md](PLANNED_FEATURES.md)**.

## What it does
- **Vault of Markdown** with links between notes (`[[wikilinks]]`), a link graph, cards, questions, notes, diary
  entries, standalone and nested stacks (`Move stack…` between parent and top-level), cross-stack references
  (`referenced_by`), tags, priorities, difficulties, statuses, and a compact Jira-inspired Vaults switcher.
- **Folders & Items views**: an Obsidian-style folder tree (create, inline `F2` rename with link rewriting, drag &
  drop, convert folder to/from stack) alongside a sortable library table with standard search, a SQL-like query
  language, saved filters, and bulk edits with undo. Each stack opens a nine-tab workspace: Summary, List, Backlog,
  Roadmap, Board, Calendar, Reports, Sub-stacks, and Goals.
- **Rich Editor & Details Notebook**: distraction-free Write, Preview, and Split Markdown editing (tables, syntax-highlighted
  code, underline, palette colors, `[TOC]`, smart lists, text macros, conflict-safe auto-save, and item deletion with
  undo) paired with a four-tab Details notebook (`Properties`, `Schedule`, `Relations`, `Learning`).
- **Rehearsal** in any order, with a free run, a countdown or a count-up; independent FSRS-6 or SM-2 scheduling per
  stack; typed answers compared offline (a small language model if installed, else word matching); a scrollable
  post-run review with suggested ratings and an inline diary prompt.
- **Familiarity** (`0.0` to `1.0` per item and stack) that shows what needs attention, steers the queue, and tempers
  the schedule.
- **Learning Diary & Calibration** with 13 standard 1–5 self-assessment scales, custom scales, list and calendar views,
  and calibration reports comparing subjective ratings against measured retention.
- **Calendar**, **Board**, **Achievements**, and **Reports** on retention, answer times, forecast, familiarity,
  self-assessment calibration, and runs.
- **PDFs** you can read, search, highlight, rearrange, and turn into notes and cards—plus native **Markdown-to-PDF
  export** for single items, selections, and full stacks with live preview.
- **Import and export** as Markdown, CSV, TSV, JSON, TOML, or RON (with smart recovery for unquoted commas, multiline
  fields, and escaped newlines in AI-generated CSVs); import from Anki packages (`.apkg`) and Obsidian vaults.
- **Prompt Library & Assistant**: ready-made AI prompts (Flashcards, Questions, Whole Stack, Notes, Summary, Critique)
  with one-click copy, Markdown export, or optional assistant execution where all proposed changes require explicit
  approval.
- **Appearance & Help**: dark, light or system theme, UI/text scaling, density, accent colours, high contrast, reduced
  motion, and built-in Help (`F1`) with how-to guides, FAQ, and an interactive tutorial.

## Status
- **Released: 1.6.0** (2026-12-26, tag `v1.6.0`): cross-platform local Python CI runner, 45-language catalogue parity, Prompt Builder Delete/Export, and startup/layout fixes. Notes: [docs/RELEASE_NOTES_1.6.0.md](docs/RELEASE_NOTES_1.6.0.md). Earlier releases: 1.5.0 (2026-12-21, [notes](docs/RELEASE_NOTES_1.5.0.md)), 1.4.0 (2026-11-26, [notes](docs/RELEASE_NOTES_1.4.0.md)),
  [1.3.0](docs/RELEASE_NOTES_1.3.0.md), [1.2.0](docs/RELEASE_NOTES_1.2.0.md), [1.1.1](docs/RELEASE_NOTES_1.1.1.md), [1.1.0](docs/RELEASE_NOTES_1.1.0.md), [1.0.0](docs/RELEASE_NOTES_1.0.0.md), [0.9.0](docs/RELEASE_NOTES_0.9.0.md), [0.8.0](docs/RELEASE_NOTES_0.8.0.md), [0.7.1](docs/RELEASE_NOTES_0.7.1.md), [0.7.0](docs/RELEASE_NOTES_0.7.0.md), [0.6.1](docs/RELEASE_NOTES_0.6.1.md), [0.6.0](docs/RELEASE_NOTES_0.6.0.md), [0.5.0](docs/RELEASE_NOTES_0.5.0.md), [0.4.3](docs/RELEASE_NOTES_0.4.3.md),
  [0.4.2](docs/RELEASE_NOTES_0.4.2.md), [0.4.1](docs/RELEASE_NOTES_0.4.1.md), [0.4.0](docs/RELEASE_NOTES_0.4.0.md),
  [0.3.1](docs/RELEASE_NOTES_0.3.1.md), [0.3.0](docs/RELEASE_NOTES_0.3.0.md), [0.2.0](docs/RELEASE_NOTES_0.2.0.md), and [0.1.0](docs/RELEASE_NOTES_0.1.0.md).
- **Open points** — see **[PLANNED_FEATURES.md](PLANNED_FEATURES.md)** and the generated [BOARD.md](docs/planning/BOARD.md) for open work, and [STATUS.md](STATUS.md) for the active items. Some items are built but not yet checked in an interactive window, and some source files are still over the 150-line limit.
- **Verification:** `scripts/ci/local_ci.py` (cross-platform Python runner) and `scripts/check.sh` run the full local gate: formatting, `repo-lint`, `clippy`, unit/integration/UI tests, doc-tests, the 150-line file limit, crate layering, the no-inherent-`impl` scan, issue lint, and `BOARD.md` sync. OCR for scanned PDFs and cloud sync are not planned for now.

Live work: [BOARD.md](docs/planning/BOARD.md) and [PRIORITY-LIST.md](docs/planning/PRIORITY-LIST.md). Feature reference:
[FEATURES.md](FEATURES.md) and [PLANNED_FEATURES.md](PLANNED_FEATURES.md). Where the project stands: [STATUS.md](STATUS.md). History:
[CHANGELOG.md](CHANGELOG.md). Docs: [docs/README.md](docs/README.md).

## Install
Download the package for your platform from the
[releases](https://github.com/louisgoodnews/study-frog/releases):

### Linux (`x86_64`)
Requires OpenGL and X11 or Wayland. File dialogs need an XDG desktop portal.

```sh
# AppImage: one file
sha256sum -c StudyFrog-1.6.0-x86_64.AppImage.sha256
chmod +x StudyFrog-1.6.0-x86_64.AppImage && ./StudyFrog-1.6.0-x86_64.AppImage

# or the tarball
sha256sum -c StudyFrog-1.6.0-x86_64.tar.gz.sha256
tar -xzf StudyFrog-1.6.0-x86_64.tar.gz && ./StudyFrog-1.6.0/bin/studyfrog
```

### Windows (`x86_64`)
Download `StudyFrog-1.6.0-windows-x86_64.zip` and its `.sha256` file:

```powershell
# Verify checksum
Get-FileHash -Algorithm SHA256 StudyFrog-1.6.0-windows-x86_64.zip
Get-Content StudyFrog-1.6.0-windows-x86_64.zip.sha256

# Unzip and run
Expand-Archive StudyFrog-1.6.0-windows-x86_64.zip -DestinationPath .\StudyFrog
.\StudyFrog\studyfrog.exe
```

> **Note:** The first Windows release is **unsigned**. Windows SmartScreen may show a warning on first launch; click **More info → Run anyway** after verifying the SHA-256 checksum.

### macOS (`arm64`)
Download `StudyFrog-1.6.0-macos-arm64.dmg` and its `.sha256` file:

```sh
shasum -a 256 -c StudyFrog-1.6.0-macos-arm64.dmg.sha256
```
Open the `.dmg` and drag `StudyFrog.app` to **Applications**.

> **Note:** The first macOS release is **unsigned and not notarised**. On first launch, right-click `StudyFrog.app` in Finder and choose **Open** after verifying the SHA-256 checksum.

### Build from source
The release notes have the full steps (menu entry, per-user install, removing it). To build from source:
```sh
cargo run -p studyfrog-app --release          # opens the window
```

## Layout
- `crates/` workspace members (`studyfrog-*`), `examples/` an example extension
- `docs/` vision, architecture, ADRs, roadmap, specs, help pages, issues
- `scripts/` guardrail scripts (`check.sh`, `package-appimage.sh`), `scripts/planning/planning.py` (planning views)

## Dependency direction
`studyfrog-app → studyfrog-ui → studyfrog-service → domain crates → studyfrog-core`. Domain crates never depend on
the UI; only `studyfrog-net` links an HTTP library and only the app links `studyfrog-net` (`scripts/check-deps.sh`).

## Develop
```sh
python scripts/ci/local_ci.py --fast              # cross-platform fast gate (static, policies, Python checks)
scripts/check.sh                                  # the full gate: fmt, clippy, tests, size, layering, issues
cargo run -p studyfrog-app -- --smoke-frames 30   # draws 30 frames and exits (CI, under xvfb-run)
cargo run -p studyfrog-app -- --screenshot home.png --screen home   # a PNG of a screen of the real app
```
Read [WELCOME.md](WELCOME.md) and [CONTRIBUTING.md](CONTRIBUTING.md) first. Releasing:
[docs/guides/RELEASING.md](docs/guides/RELEASING.md).

## License
Licensed under GPL-3.0-or-later ([LICENSE](LICENSE)).
