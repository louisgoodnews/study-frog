# StudyFrog 1.5.0

Prompt builder, trash, hints, a new icon, and a licence change.

## Added

- **Prompt graph builder (`EPIC-095`):** build a prompt as a graph of triggers, actions, conditions and tasks, save it
  as a named prompt, open, rename, delete and export it as Markdown, and run it from the Prompts tab or the assistant.
- **Trash with restore and 30-day expiry (`STORY-0327`):** deleted items go to a vault trash folder. You can restore
  them, or empty the trash after 30 days or on demand. The assistant's delete tool uses the same trash (`DEC-0130`).
- **Hint field on cards and questions (`STORY-0326`):** an optional hint, shown on request during review.
- **Format suggestion at the end of a run (`STORY-0329`, `DEC-0135`):** when converted items are more accurate in
  their new format, with familiarity not explaining the gap, the summary suggests that format. Latency is not used.
- **Windows and macOS packages (`EPIC-092`):** scripts and release jobs for a Windows zip and a macOS disk image.

## Changed

- **Licence:** StudyFrog is licensed under GPL-3.0-or-later (`LICENSE`). The earlier MIT and Apache-2.0 texts are
  removed (`DEC-0133`).
- **Icon and favicon:** a new kawaii frog with glasses and a study book is used for the app icon, the window icon,
  the favicon and the navbar mark (`STORY-0331`, `DEC-0132`, `DEC-0134`).
- **Layouts:** the Homework, Achievements, Prompts, Settings and Help screens use the full window width
  (`TASK-0326`, `TASK-0329`, `TASK-0330`, `TASK-0331`, `TASK-0332`).

## Fixed

- The top bar no longer overlaps at 800 px wide (`GAP-014`).
- The Windows build compiles: the daemon's signal handler is Unix-only (`GAP-008`).
- Repo lint no longer walks other git worktrees.

## Install

Download the file for your system from this release and verify it against `SHA256SUMS.txt`.

- **Linux:** `StudyFrog-1.5.0-x86_64.AppImage` (or `StudyFrog-1.5.0-x86_64.tar.gz`). Run `chmod +x` on the AppImage and launch it from a desktop session.
- **Windows:** `StudyFrog-1.5.0-windows-x86_64.msi` (installer, with a Start menu entry and an uninstaller), or `StudyFrog-1.5.0-windows-x86_64.exe` to run without installing. **Neither file is code-signed.** Windows SmartScreen will warn about an unknown publisher; choose "More info" and then "Run anyway" only if you trust this download. Signing needs a code-signing certificate, which the owner has not yet provided.

The Windows files are cross-compiled on Linux and have not yet been run on Windows. Please report problems on the issue tracker.

## Upgrading from 1.4.0

Drop-in upgrade: existing vaults, settings and databases open without manual migration. The licence change does not
affect your data. If you package StudyFrog, note that the licence is now GPL-3.0-or-later.
