---
id: TASK-0371
type: task
title: "Choose the UI language in app.toml, with an OS-locale default and a Settings picker"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0370]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0051-translation-catalogue-format.md]
commits: []
pull_requests: []
labels: [localization]
created: 2026-12-07
updated: 2026-12-07
---

# TASK-0371: Choose the UI language in app.toml, with an OS-locale default and a Settings picker

## Description

Phase 0 (research section 4.4). Add a `language` key, default `"auto"`, to `app.toml` (crate `studyfrog-config`, which
owns `app.toml`). `"auto"` reads the operating system locale and maps it through language negotiation to a catalogue
language, falling back to English. A value such as `"de"` selects German when a German catalogue exists.

The picker in Settings lists the languages in the catalogue table. With only English in the table after this task,
the picker shows English only, and selecting it changes nothing visible. The change must take effect without a
restart, because `Catalogue` is rebuilt or swapped on change (research section 8.3).

Two choices are open and must be made in this task with a note in its Notes section: which crate reads the OS
locale (the workspace forbids `unsafe`, so a Win32 call written in our code is not allowed without an ADR; the
candidates are `sys-locale` and a small existing crate already in `Cargo.lock`), and whether negotiation uses
`fluent-langneg` 0.13.1 (already in the lock through fluent-bundle).

## Definition of done

- [ ] `app.toml` accepts `language = "auto"` and `language = "en"`; an unknown value is a config error that names the key
      (unit test in `studyfrog-config`)
- [ ] With `LANG`-style locale set to `de-DE` on the test machine and no German catalogue, `auto` resolves to English
      (unit test with the locale passed in as a value, not from the environment: `std::env::set_var` is denied by clippy.toml)
- [ ] Changing the language in Settings takes effect on the next frame, measured by a `studyfrog-ui` test that switches
      the language and reads a label (`crates/studyfrog-ui/tests`)
- [ ] The crate chosen for the OS locale and its licence are recorded in the Notes section and in a DEC file (owner to accept)
- [ ] `scripts/check-deps.sh` passes with any new edge recorded
- [ ] CHANGELOG.md line under Unreleased names TASK-0371

## Resolution

When closed: the key name, the locale crate chosen, and the Settings behaviour. When dropped: why.

## Notes

- The decision to record the locale crate goes in `docs/decisions/` as a DEC file, per the project rule (owner decision
  6 in the research document).
- Negotiation details (tag fallback from `de-AT` to `de`) are part of the unit tests above.
