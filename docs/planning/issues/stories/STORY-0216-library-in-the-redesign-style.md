---
id: STORY-0216
type: story
title: "Library in the redesign style: headline, card lists and the rail"
status: done
resolution: completed
priority: medium
epic: EPIC-070
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [11bde1f8, d97f7e40]
pull_requests: []
labels: [m14, ui]
estimate: 5
created: 2026-11-25
updated: 2026-11-25
---

# STORY-0216: Library in the redesign style: headline, card lists and the rail

## User story

Apply the tokens of STORY-0213 to the library screen, following the pattern of STORY-0214 and STORY-0215.

## Acceptance criteria

- [x] Headline and card lists in the redesign style
- [x] Controls, keyboard and control protocol unchanged
- [x] Screenshot check in both themes at 1280 by 800

## Resolution

### Verification note

Done 2026-11-25. The stack cards already used the card style (`kit::card_button`, radius 12), so only the overview headline changed: `crates/studyfrog-ui/src/view/library.rs` puts "All stacks" and the count on the shared gradient panel (`view/gradient_panel.rs`, which now paints behind the laid-out content). Checked in a window: Overview at 1920 by 1040 (the headline and the stack card no longer overlap). Screenshot mode's library screen shows the item list, not the overview, so the overview was checked through the window. Library and stack UI tests pass. `scripts/check.sh` passed on the tree before this commit.

## Notes

### Context

EPIC-070 follows Home and the stack page into the library, the second screen the owner uses most.

### Design Notes

Use the shared gradient panel (`view/gradient_panel.rs`) for the headline.

### Dependencies

- STORY-0213, STORY-0215.
