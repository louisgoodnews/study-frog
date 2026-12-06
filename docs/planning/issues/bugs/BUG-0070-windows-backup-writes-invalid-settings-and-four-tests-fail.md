---
id: BUG-0070
type: bug
title: "On Windows, backup writes settings with unescaped backslashes, and four service tests fail"
status: in-progress
resolution: null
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
commits: []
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

Open.
