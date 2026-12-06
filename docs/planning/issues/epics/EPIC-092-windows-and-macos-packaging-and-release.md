---
id: EPIC-092
type: epic
title: "Windows and macOS packaging and release: installable builds beside the Linux AppImage and tarball"
status: backlog
resolution: null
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
updated: 2026-12-06
---

## Acceptance criteria

- [ ] A Windows build and a macOS build are produced by the release workflow for each tag, with the same version and changelog entry as the Linux artifacts
- [ ] Each build starts the real application and passes the same smoke checks as Linux (the --print-paths and logs commands)
- [ ] Signing and notarisation decisions are recorded by the owner before any signed artifact is published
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
- [ ] Signing decision recorded by the owner (signed or unsigned first release)
- [ ] Release notes and README name each platform and its install steps

## Design Notes
- The packaging for each platform is a separate story; this epic only sets the shape of the release workflow.
- Depends on the gate and the platform code being in place, so it starts after EPIC-089 to EPIC-091 have their first
  stories done.

## Dependencies
- EPIC-089, EPIC-090, EPIC-091.

## Open Questions
- Installer format on Windows (zip with an executable, or an MSI), and on macOS (zip, dmg, or a bundle).
- Whether the owner has a signing certificate and an Apple developer account, which decides whether the first release is unsigned.
