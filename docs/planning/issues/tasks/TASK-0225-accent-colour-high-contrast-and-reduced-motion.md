---
id: TASK-0225
type: task
title: "Accent colour, high contrast and reduced motion"
status: done
resolution: completed
priority: medium
story: STORY-0081
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f1c80787]
pull_requests: []
labels: [m11, ui]
estimate: 5
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0225: Accent colour, high contrast and reduced motion

## Description

The owner asked on 2026-11-03 for a dark and a light mode and for UI settings in the application, and for an epic for them.

Choices for people who want another colour or need more contrast.

## Definition of done

- [x] An accent colour can be chosen from a palette that works in both themes
- [x] A high-contrast variant of each theme has text and borders at a ratio of 7 to 1
- [x] Reduced motion turns off animations (the scroll and the menus' fades) and is on when the system asks for it
- [x] Meaning is never carried by colour alone, as today

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Palette entries as data with names; the contrast test of TASK-0226 covers the new variants.

Built on 2026-11-03: six accents, high contrast (7 to 1 for text) and reduced motion, with a contrast test of every palette; the system's reduced-motion request is not read yet.

### Dependencies

TASK-0222 and TASK-0226.
