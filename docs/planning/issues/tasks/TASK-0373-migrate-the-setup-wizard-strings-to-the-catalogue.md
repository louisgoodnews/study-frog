---
id: TASK-0373
type: task
title: "Migrate the first-run setup wizard and the window shell to catalogue keys, with English byte-identical"
status: backlog
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0370, TASK-0371, TASK-0372]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0051-translation-catalogue-format.md]
commits: []
pull_requests: []
labels: [localization, wizard]
created: 2026-12-07
updated: 2026-12-07
---

# TASK-0373: Migrate the first-run setup wizard and the window shell to catalogue keys, with English byte-identical

## Description

Phase 1 of the migration (research section 6.1). The first-run wizard is the first screen a user sees, so it goes
first. Scope: `crates/studyfrog-ui/src/view/setup*.rs`, `view/wizard*` and the window title and top navigation in the
`app` and `ui` root.

Rules for every literal moved (research section 6.5):

- the English catalogue value is byte-identical to the literal it replaces, including punctuation and case;
- keys are `<area>-<element>` (`wizard-speech-download-button`), named by role, not by text;
- a plural is a Fluent selector, never a Rust `if`;
- each `view/*.rs` file that receives keys stays at or under 150 lines, or is split in this task.

No existing test changes, except one that checks a key name. The accessibility audit (`tests/accessibility.rs`)
and the label queries in `crates/studyfrog-ui/tests` must pass unchanged.

## Definition of done

- [ ] Every literal in the listed modules is a key; `check_literals.py` count for those files is zero
- [ ] `en` catalogue text equals the removed literal for every key (a script diff over the commit, shown in the commit message)
- [ ] `cargo test -p studyfrog-ui` passes on Linux (clippy and tests need Linux, see the gate note in CLAUDE.md)
- [ ] Frame time of the wizard screen is measured before and after with `scripts/bench-frame-time.sh` on the reference
      machine (needs a person at the window); both numbers are recorded in the commit message, and the change is
      accepted only if the median stays inside the noise floor of docs/guides/BENCHMARKING.md
- [ ] `scripts/check.sh` passes
- [ ] CHANGELOG.md line under Unreleased names TASK-0373

## Resolution

When closed: the key count, the frame-time before and after, and any file split. When dropped: why.

## Notes

- Depends on the rails from TASK-0370 to TASK-0372. The `en` catalogue is the source of truth; the first language
  translation story (STORY-0274) starts only after this task and its key list is stable.
- The lookup cost is measured in TASK-0370. If the cache design in research section 8.3 is not in place, this task
  adds it, and records the cost with the change.
