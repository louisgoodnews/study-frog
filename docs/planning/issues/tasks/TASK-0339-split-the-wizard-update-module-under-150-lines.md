---
id: TASK-0339
type: task
title: "Split the wizard update module under 150 lines, with no behaviour change"
status: done
resolution: completed
priority: medium
story: STORY-0321
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0321, STORY-0212, TASK-0299]
duplicate_of: null
references: [scripts/source/baseline.txt, docs/rules/code.md]
commits: [d720ee61, 922d186c]
pull_requests: []
labels: [wizard, refactor, source-limits]
created: 2026-12-06
updated: 2026-12-06
---

# TASK-0339: Split the wizard update module under 150 lines, with no behaviour change

## Description

`crates/studyfrog-ui/src/view/wizard/update.rs` is 177 lines, over the 150-line limit, and its baseline ceiling
(177) may only shrink. STORY-0321 added the speech downloads to the wizard, so the module grew past the limit.

The split separates the message dispatch from opening and closing the wizard, moves between steps, and the MiniLM
download. Public paths (`update::update`, `update::first_boot`) stay the same.

## Definition of done

- [ ] Every module under `wizard/update/` and `update.rs` is 150 lines or fewer
- [ ] No behaviour change: the messages and effects are the same
- [ ] The `update.rs` baseline entries (lines, doc and page) are removed; no ceiling is raised
- [ ] `docs/src/` pages exist for every new top-level item

## Resolution

Pending.

## Notes

Split into `update/lifecycle.rs`, `update/navigate.rs` and `update/minilm.rs`, with `update.rs` as the dispatch.
