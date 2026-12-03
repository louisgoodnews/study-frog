---
id: STORY-0149
type: story
title: "Rename ScriptRunner across application and documentation to avoid trademark conflicts"
status: done
resolution: completed
priority: medium
epic: EPIC-049
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, ext, console]
estimate: 2
created: 2026-11-10
updated: 2026-11-13
---

# STORY-0149: Rename ScriptRunner across application and documentation to avoid trademark conflicts

## User story

Perform a complete naming migration across UI, codebase, and documentation:
1. Select a proprietary name (recommended: **FrogScript** or **ScriptStudio**) that aligns with StudyFrog's persona and technical architecture.
2. Update UI component labels, buttons (`"Run FrogScript"`, `"Hide FrogScript"`), headers, and burger menu entries.
3. Migrate internal IDs and element salts (`scriptrunner-code-buffer`, `scriptrunner-multiline-text`) gracefully.
4. Update markdown documentation, release notes, research papers, and specifications.

## Acceptance criteria

- [x] All occurrences of 'ScriptRunner' in UI labels, headers, buttons, and tooltips are renamed to a trademark-safe brand name
- [x] Documentation, research papers, specifications, and help files are updated to use the new naming convention
- [x] Internal identifier tokens, element IDs, and CSS/layout keys are migrated without breaking user configuration

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Adaptavist holds registered trademarks on "ScriptRunner" in the software automation and development ecosystem. To eliminate trademark infringement risks and establish an authentic brand identity for StudyFrog's built-in developer tooling, all references to "ScriptRunner" must be systematically replaced with a unique, trademark-safe name (such as **FrogScript** or **ScriptStudio**).

### Design Notes

- Touchpoints: `crates/studyfrog-ui/src/view/console.rs`, `crates/studyfrog-ui/src/view/burger_menu.rs`, `docs/specs/scripting.md`, `docs/research/`.
- Guardrails: P1 (no inherent `impl` blocks) and P2 (≤ 250 lines per `.rs` file).

### Dependencies

- EPIC-049 (Expanded scripting environment, DSL, job scheduling, and execution logging).

### Open Questions

- Final name preference: "FrogScript Studio" vs. "ScriptStudio" vs. "FrogScript".
