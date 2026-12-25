---
id: EPIC-092
type: epic
title: "Windows and macOS packaging and release: installable builds beside the Linux AppImage and tarball"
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

- [ ] A Windows build and a macOS build are produced by the release workflow for each tag, with the same version and changelog entry as the Linux artifacts
- [ ] Each build starts the real application and passes the same smoke checks as Linux (the --print-paths and logs commands)
- [x] Signing and notarisation decisions are recorded by the owner before any signed artifact is published (confirmed 2026-12-25: unsigned first Windows/macOS release with release notes)
- [ ] Release notes name the platforms and any platform limit that remains

## Context
Releases today produce an AppImage and a tarball for Linux. A platform-agnostic build means the same release is also
available on Windows and macOS, so users are not blocked on the platform they run.

## Description
- Release workflow: add Windows and macOS build jobs beside the Linux one, sharing the version and changelog source.
- Smoke checks: each artifact runs `studyfrog --print-paths` and `studyfrog logs` on its own platform in CI.
- Signing: unsigned builds are acceptable for a first release only if the release notes say so; code signing and notarisation
  need an owner decision and their secrets.
- Documentation: install steps per platform in the README and the release notes.

## Acceptance Criteria
- [ ] Release workflow produces Windows and macOS artifacts for a tag, from the same commit as the Linux artifacts
- [ ] Smoke checks pass on each platform in CI
- [x] Signing decision recorded by the owner (signed or unsigned first release — confirmed 2026-12-25: unsigned first release with release notes)
- [ ] Release notes and README name each platform and its install steps

## Design Notes
- The packaging for each platform is a separate story; this epic only sets the shape of the release workflow.
- Depends on the gate and the platform code being in place, so it starts after EPIC-089 to EPIC-091 have their first
  stories done.

- Packaging choice (AGT-259, proposed): Windows ships a zip, not an MSI: the zip needs no WiX toolchain, runs without
  install rights and meets the criteria; an MSI can follow once the owner wants Start-menu entries. macOS ships an unsigned
  `StudyFrog.app` in a dmg: `hdiutil` is on every runner and the dmg is the usual drag-to-Applications form; a bare zip was
  the alternative. Both are built from the same binary and notes as the Linux files.
- Limits recorded for the release notes: both packages are unsigned; the Windows `.exe` has no embedded icon yet (it needs a
  resource step in the app crate); the macOS icon has no 512 or 1024 px master in `packaging/`; the Windows and macOS jobs do not
  run the Linux gate (the `release` job still does, on the same commit); the macOS build is arm64 only.
- The bundle identifier `app.studyfrog.StudyFrog` and `LSMinimumSystemVersion` 11.0 in `packaging/macos/Info.plist.in` are
  assumptions for the owner to confirm.

## Dependencies
- EPIC-089, EPIC-090, EPIC-091.

## Open Questions
- Installer format on Windows (zip with an executable, or an MSI), and on macOS (zip, dmg, or a bundle).
- Whether the owner has a signing certificate and an Apple developer account, which decides whether the first release is unsigned.

## Progress (2026-12-24, `LODEGO_PROPT-IT`, Windows 11, `rustc 1.99.1`)

- Windows release smoke checks passed: `target\release\studyfrog.exe --print-paths` and `target\release\studyfrog.exe logs --tail 5` both exit `0`.
- Still open: CI release workflow artifact smoke checks on Windows and macOS, and final release notes/README install steps.

## Owner decision (2026-12-25)

Owner confirmed the first Windows and macOS releases ship unsigned, with that limit clearly stated in the release notes.

## Progress (2026-12-25, README)

- Updated `README.md` to list Linux (`AppImage` / `tar.gz`), Windows (`zip` + SHA-256 + SmartScreen note), and macOS (`dmg` + SHA-256 + Finder Open note) install steps, and removed the outdated "non-Linux platforms are not planned for now" statement.
- Verified `scripts/package-windows.ps1 -Binary target\release\studyfrog.exe -Version 1.5.0` end-to-end on Windows `LODEGO_PROPT-IT`: built `target\package\StudyFrog-1.5.0-windows-x86_64.zip` (SHA-256 `dee22d22be0fc82c80d295a95f28887ef7fe5135422f9dd1db28f54cbd1e1130`) containing `studyfrog.exe`, `studyfrog.ico` (`[16, 32, 48, 256]` px), `README.md`, `LICENSE`, `CHANGELOG.md`, and `RELEASE_NOTES.md`. Smoke-tested the extracted `studyfrog.exe` via `python scripts/ci/local_ci.py --smoke`: `smoke-print-paths` **PASS** (`0.47s`), `smoke-logs` **PASS** (`0.08s`).
- Caught and fixed zip root path in `README.md` and `.github/workflows/release.yml` (`CreateFromDirectory` places `studyfrog.exe` at the zip root, not in a versioned subfolder).
- Still open: macOS artifact smoke check and adding the platform list/limits to the next tagged `docs/RELEASE_NOTES_<version>.md`.

## Proposed resolution for open questions (2026-12-25)

- **Windows format:** Ship `.zip` (`scripts/package-windows.ps1`, verified end-to-end with SHA-256 and smoke-tested binary; no WiX toolchain or admin rights needed).
- **macOS format:** Ship unsigned `StudyFrog.app` inside `.dmg` (`scripts/package-macos.sh`, standard drag-to-Applications flow); confirmed `packaging/macos/Info.plist.in` already sets `CFBundleIdentifier = app.studyfrog.StudyFrog` and `LSMinimumSystemVersion = 11.0`.
- **Code signing:** Already decided 2026-12-25 — unsigned first Windows/macOS release with checksum + SmartScreen/Finder notes in `README.md` and release notes.
