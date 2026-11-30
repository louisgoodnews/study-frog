---
id: STORY-0258
type: story
title: "Presentation choice per deck"
status: done
epic: EPIC-082
parents: ['EPIC-082']
estimate: 3
labels: [m14, ui, app]
acceptance_criteria:
  - "The choice persists per deck"
  - "The default is the current behaviour"
  - "No code path assigns a learner type"
  - "A test covers the default"
---

## Context
Follow-up from EPIC-082 (learner types). The evidence review found no support for matching instruction to a learner type,
and supports retrieval practice and the modality effect for system-paced narration. See
[learner-types-report](../../research/learner-types-report.md), section 5.

## Description
The user picks the presentation of each deck: text-first, text with a diagram, or (later) audio.

## Acceptance Criteria
- [x] The choice persists per deck
- [x] The default is the current behaviour
- [x] No code path assigns a learner type
- [x] A test covers the default

## Design Notes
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

## Dependencies
- EPIC-082 (reopened for these follow-ups, 2026-11-29).

## Open Questions
- None recorded for this story; the owner's EPIC-082 open questions apply.
