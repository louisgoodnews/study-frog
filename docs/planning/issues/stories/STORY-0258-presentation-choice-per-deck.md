---
id: STORY-0258
type: story
title: "Presentation choice per deck"
status: done
resolution: completed
priority: medium
epic: EPIC-082
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [02a44c8f, 93b71e7e]
pull_requests: []
labels: [m14, ui, app]
estimate: 3
created: 2026-11-29
updated: 2026-11-30
---

# STORY-0258: Presentation choice per deck

## User story

The user picks the presentation of each deck: text-first, text with a diagram, or (later) audio.

## Acceptance criteria

- [x] The choice persists per deck
- [x] The default is the current behaviour
- [x] No code path assigns a learner type
- [x] A test covers the default

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Follow-up from EPIC-082 (learner types). The evidence review found no support for matching instruction to a learner type,
and supports retrieval practice and the modality effect for system-paced narration. See
[learner-types-report](../../../research/learner-types-report.md), section 5.

### Design Notes

- Presentation only. The choice is a user setting, never inferred from the user.
- Storage: `presentation = "text"` or `"text-diagram"` in the deck's `_stack.toml` (ADR 0007). No key means text first.
  The value reaches the index through the `stack_config` column added by migration V37 and the `stack_setting` view.
- Setting it: the stack page's "More actions" menu has a Presentation submenu. The service rewrites only that line
  (`with_setting_line`), keeping comments and other keys, then reindexes.
- The diagram variant, honestly: "Text with a diagram" is stored and shown as the choice. The card view has no diagram
  rendering path (the only diagram code is the Mermaid text template macro `{graph:...}`, which inserts text and renders
  nothing), so cards look the same under both choices. Nothing was built for diagrams; no diagram engine was added.
- Audio is not part of this story.
- No learner type: nothing reads a learner type or derives the presentation from other data. Checks: the unit tests
  in `studyfrog-config/tests/presentation.rs` (default, round trip, unknown word) and a text scan of all workspace
  sources for learner-type identifiers and of the presentation files for the word "learner". The scan is weak by design:
  it cannot see a logic path that infers a value from other data, so review remains the check for that.

### Dependencies

- EPIC-082 (reopened for these follow-ups, 2026-11-29).

### Open Questions

- None recorded for this story; the owner's EPIC-082 open questions apply.
