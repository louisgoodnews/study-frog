---
id: GAP-011
type: gap
title: "Unit tests are inline instead of in each module's tests/ directory"
status: resolved
resolution: delivered
priority: low
area: tests
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0321]
duplicate_of: null
references: [docs/rules/rust.md]
commits: []
pull_requests: []
labels: [tooling]
created: 2026-12-03
updated: 2026-12-04
---

# GAP-011: Unit tests are inline instead of in each module's tests/ directory

## Current state

22 source files hold an inline `#[cfg(test)] mod tests { ... }` block, counted in the file's lines. The template's rules forbid inline test blocks.

## Desired state

Module tests live in the module's `tests/` directory and are pulled in with `#[cfg(test)] mod tests;` (docs/rules/rust.md, Modules and tests). No check enforces it yet.

## Impact

Inline tests make files longer (GAP-009) and mix two purposes in one file.

## Resolution

Resolved (2026-12-04). The 22 inline `mod tests` blocks moved to `<module>/tests/mod.rs` with the same module path, so `super::` is unchanged. No check enforces the rule yet; the baseline in `scripts/source/baseline.txt` is unchanged.
