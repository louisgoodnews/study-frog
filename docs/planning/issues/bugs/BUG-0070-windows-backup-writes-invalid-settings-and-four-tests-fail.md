---
id: BUG-0070
type: bug
title: "On Windows, backup writes settings with unescaped backslashes, and four service tests fail"
status: fixed
resolution: fixed
priority: high
area: windows
epic: null
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0069, BUG-0068]
duplicate_of: null
references: [crates/studyfrog-service]
commits: [ad1f8b05]
pull_requests: []
labels: [windows, backup, tests]
severity: major
created: 2026-12-06
updated: 2026-12-06
---

# BUG-0070: On Windows, backup writes settings with unescaped backslashes, and four service tests fail

## Behaviour

- Backup writes the settings file as TOML, and on Windows a vault path such as `C:\Users\...` is written with its
  backslashes unescaped. The file is then not valid TOML, so the settings cannot be read back from the backup.
- Four `studyfrog-service` tests fail on Windows and pass on Linux: `backup`, `folder_ops`, `pdf_export_safety`,
  `xfer_discover`. They were seen on the BUG-0068 branch (fix/bug-0068-windows-fit-probe-2), outside that change.

## Expected

- Paths are written as valid TOML strings on every platform, and a backup restores to the same settings.
- The four tests pass on Windows, with their cause fixed and no assertion weakened.

## Steps to reproduce

1. On Windows, create a backup of a vault whose path contains a backslash.
2. Open the written settings file: the path is not a valid TOML string.
3. Run `cargo test -p studyfrog-service` on Windows: the four tests above fail.

## Notes

- The backup failure is a data-safety problem and comes first. Escape or write paths with a TOML serializer, not string
  concatenation.
- Investigate each of the four tests separately; they may share a cause with BUG-0069 (Windows paths in tests).

## Resolution

Fixed in ad1f8b05 on `fix/bug-0070-windows-backup`. The settings writer already escapes paths (`toml_string`); the backup test fixture did not, and is fixed, with a new round-trip test (`tests/backup_settings_paths.rs`). The four tests failed on real Windows defects: PDF export checked a `/` prefix (`pdf_export_exec.rs`), vault file lists used `\` so link rewrites were skipped (`folder_ops_walk.rs`), the Obsidian fixture wrote unescaped paths, and the XDG test used `/data`. The whole `studyfrog-service` crate passes on Windows; the Linux gate (CI run 47641376820) passes.

## GUI check (2026-12-07)

Not completed. The backup round-trip through the real Windows app is not verified; the status stays `fixed`
because the service-level round-trip test (`tests/backup_settings_paths.rs`) passes. The check was blocked by the
Windows session, see step 5.

Method: a debug build of `studyfrog-app` in a scratch target directory, a scratch `STUDYFROG_HOME`, a test vault
with one stack, one note and one card, and UI Automation (with `SendKeys` into the native folder dialog) to drive
the windowed app.

Per step:

1. Build: passed. `cargo build -p studyfrog-app` into `CARGO_TARGET_DIR=C:/Users/LouisGoodnews/cargo-target-studyfrog`
   waited more than 20 minutes on the cargo lock, which other sessions held in the shared target directory. It was
   rebuilt in a scratch target directory instead (finished in 25 minutes, exit 0).
2. Scratch home and vault: passed. The vault path contains backslashes (`...\scratchpad\bug0070-vault`).
3. Open vault: passed. The app reopened the vault at startup. Its own `config/app.toml`, written after the vault
   opened, has backslash-escaped `vault` and `recent` values and parses with `tomllib`.
4. Settings > Data: passed. The Data tab opened (screenshot in the scratchpad).
5. Back up: not completed. "Back up now" opened the native folder dialog (German Windows UI, title
   "Choose your vault folder"). Setting its folder edit through UI Automation timed out, and a second attempt with
   `SendKeys` was interrupted when the session went to the Windows lock screen ("Ich versuche, Sie zu erkennen").
   `LogonUI` was still running at the end of the session, so the app window read as blank and no archive was written.
6. Restore: not attempted (no archive).
7. Log scan: not meaningful. `home/logs/studyfrog.log` and `console.jsonl` were last written 2026-12-05, so the
   runs of this session wrote nothing to scan, so nothing from this session was checked.

Could not verify: the backup archive's `config/app.toml`, the restore, and the log scan for this session. Next step:
rerun the same steps with the session unlocked (driver and notes in the scratchpad).
