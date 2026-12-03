---
id: TASK-0006
type: task
title: "impl-block scan for P1"
status: done
resolution: completed
priority: medium
story: STORY-0002
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m0, tooling]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0006: impl-block scan for P1

## Description

Part of STORY-0002.

impl-block scan for P1.

## Definition of done

- [x] `scripts/check-impls.sh` flags inherent impl blocks
- [x] Trait impls pass; `// allow-impl: reason` exempts one block

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Implemented with syn in `tools/repo-lint` (v1 was a line-based awk scan; replaced 2026-10-30). Detects inherent impls anywhere in the AST and in macro bodies (heuristic: `impl` token without `for`). Exemption marker: `// allow-impl: reason` on the line above.

### Dependencies

Parent story STORY-0002.

### Open Questions

Macro detection is token-level and heuristic; revisit if a macro-heavy crate appears.
