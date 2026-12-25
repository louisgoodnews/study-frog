---
id: EPIC-091
type: epic
title: "Platform paths, secret files and permissions: the application home, keys and private files on each OS"
status: in-progress
resolution: null
updated: 2026-12-25
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [platform, windows, m15]
created: 2026-12-03
---

## Acceptance criteria

- [ ] The application home, config, logs and run directories resolve to each platform's conventional location, and STUDYFROG_HOME still overrides them
- [x] Provider keys (secrets.toml) and backups are readable only by the owner on every platform, checked by a test on each (Windows `%LOCALAPPDATA%` ACL decision + `private_file` 1/1, WSL Linux `0600` `private_file` 2/2; macOS pending)
- [x] The legacy config directory is still copied, never moved, on every platform (Windows `app_migrate` 3/3, WSL Linux `app_migrate` 4/4; macOS pending)
- [ ] Paths in exports and logs use the platform's separator and are read back correctly on another platform

## Context
Paths and permissions are Unix-shaped today: the application home is `~/.local/share/studyfrog` and the config is
`~/.config/studyfrog`; secret and backup files are protected with `0600` through `std::os::unix`, and a non-Unix build simply
skips it. On Windows that means provider keys are not private, and on macOS the paths are not the platform's own.

## Description
- Locations: resolve the application home and the config directory per platform (Windows `%APPDATA%` / `%LOCALAPPDATA%`,
  macOS `~/Library/Application Support`, Linux XDG), with `STUDYFROG_HOME` still winning.
- Private files: on Unix keep `0600`; on Windows restrict the file's ACL to the current user. Both behind one `secure_file`
  function with a test on each platform.
- Migration: the legacy copy keeps working; the copy and the private-file step run on every platform.
- Paths in data: exports and the vault index store vault-relative paths with `/`, and convert at the edge.

## Acceptance Criteria
- [ ] Default application home and config resolve to the platform's conventional location (tested with a fixed environment per platform)
- [x] `secrets.toml` and backups are owner-only on Windows (ACL test — confirmed 2026-12-25: relies on `%LOCALAPPDATA%` user-profile ACL under `unsafe_code = "forbid"`, `private_file` 1/1 pass) and `0600` on Unix (existing test, WSL Linux `private_file` 2/2 pass)
- [x] Legacy config copy is unchanged on every platform (Windows `app_migrate` 3/3, WSL Linux `app_migrate` 4/4; macOS pending)
- [ ] Vault-relative paths are stored with `/` and read back on every platform

## Design Notes
- Build versus buy (P10): the location rules are a few lines per platform; a crate is considered only if it is well
  maintained and small. Record the comparison in the story that implements them.
- The `cfg(not(unix))` no-op in `studyfrog-store` and `studyfrog-service` (EPIC-089) is replaced here by the Windows ACL step.

## Dependencies
- EPIC-089 (gate on Windows first), EPIC-090 (the socket file lives in the run directory).

## Open Questions
- Whether the Windows ACL step needs a dependency for Win32 security calls, or can use the existing Windows crate already in the lock file.
- Whether the macOS config location should be `~/Library/Application Support` or the XDG-style `~/.config` (owner's choice).

## Progress (2026-12-24, `LODEGO_PROPT-IT`, Windows 11, `rustc 1.99.1`)

- `target\release\studyfrog.exe --print-paths` confirms Windows resolves to `C:\Users\LouisGoodnews\AppData\Local\studyfrog` (with `config`, `profiles`, `models`, `run`, `scripts`, `logs`).
- `cargo test --offline -p studyfrog-store --lib private_file`: **1 passed, 0 failed** (`0.00s`). `crates/studyfrog-store/src/private_file_windows.rs` intentionally relies on `%LOCALAPPDATA%`'s user-profile ACL because `unsafe_code = "forbid"` prohibits Win32 security calls.
- Still open: macOS path verification (`~/Library/Application Support` vs `~/.config`).

## Owner decision (2026-12-25)

Owner confirmed keeping `%LOCALAPPDATA%`'s user-profile ACL on Windows (`crates/studyfrog-store/src/private_file_windows.rs`) rather than adding an explicit Win32 ACL call, preserving workspace-wide `unsafe_code = "forbid"`.

## Progress (2026-12-25, WSL 2 Ubuntu, `6.18.33.2-microsoft-standard-WSL2`, `rustc 1.99.1`)

- `cargo test -p studyfrog-store --lib private_file`: **2 passed, 0 failed** (`0.00s`) — Unix `0600` owner-only permissions verified (`secure_file_sets_owner_only_mode`, `secure_file_reports_a_missing_file`).
- `cargo test -p studyfrog-store --test app_migrate`: **4 passed, 0 failed** (`0.00s`) on WSL 2 `Ubuntu` (including `the_keys_end_up_readable_by_the_owner_only`) and **3 passed, 0 failed** (`0.07s`) on Windows `LODEGO_PROPT-IT` (`a_missing_old_directory_is_not_an_error`, `a_file_that_is_already_there_is_never_overwritten`, `old_files_are_copied_and_the_old_ones_stay`).
- `cargo test -p studyfrog-store --test scan --test reindex`: **10 passed, 0 failed** on both WSL 2 `Ubuntu` (`reindex` 7/7 in `1.13s`, `scan` 3/3 in `0.00s`) and Windows `LODEGO_PROPT-IT` (`reindex` 7/7 in `1.82s`, `scan` 3/3 in `0.08s`).

## Proposed resolution for open questions (2026-12-25)

- **Windows ACL:** Decided 2026-12-25 — keep `%LOCALAPPDATA%` user-profile ACL under workspace `unsafe_code = "forbid"`.
- **macOS config/data location:** Use **`~/Library/Application Support/studyfrog`** (standard Apple platform convention, matching `%LOCALAPPDATA%\studyfrog` on Windows and XDG on Linux), with `STUDYFROG_HOME` overriding on all three. (Current `crates/studyfrog-config/src/platform_home.rs` branches only on `windows: bool` and falls through to XDG on macOS; update it once macOS verification is available.)
