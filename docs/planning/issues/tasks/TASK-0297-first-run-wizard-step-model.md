---
id: TASK-0297
type: task
title: "Wizard step model: pure state of the optional steps from settings and installed models"
status: done
resolution: completed
priority: medium
story: STORY-0212
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [16f047d6, 0ce03159]
pull_requests: []
labels: [m14, ui, tooling]
estimate: 3
created: 2026-11-25
updated: 2026-11-25
---

# TASK-0297: Wizard step model: pure state of the optional steps from settings and installed models

## Description

STORY-0212 needs one place that decides which step is next, so the screen and the control protocol agree.

Add the step model in a pure module (no inherent `impl` blocks, files under 250 lines).

## Definition of done

- [x] Pure transitions for next, previous, skip and done
- [x] Steps and satisfied state derived from settings and installed models
- [x] Unit tests for every transition

## Resolution

### Verification note

Done 2026-11-25. `crates/studyfrog-config/src/wizard.rs` holds the pure step model; `crates/studyfrog-config/tests/wizard.rs` has 10 tests covering every transition, skip, revisit and the status precedence. The step status reads an `Installed` value that the caller fills from settings and the installed models; that wiring belongs to TASK-0299. `scripts/check.sh` passed on the tree before this commit.

## Notes

### Design Notes

Keep the step list data-only so the control protocol can print it.

### Dependencies

- STORY-0212.
