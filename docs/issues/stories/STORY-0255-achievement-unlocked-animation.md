---
id: STORY-0255
type: story
title: "Animate newly unlocked achievements (and companion rewards) with a celebratory reveal"
status: backlog
epic: EPIC-081
parents: ['EPIC-081']
estimate: 3
labels: [m14, achieve, ui]
acceptance_criteria:
  - 'When one or more achievements (or companion skins/tiers) unlock after a review, run, exam, or import, StudyFrog displays a celebratory unlocked animation/banner instead of a plain text notice'
  - 'The animation highlights the achievement badge, title, tier, and any unlocked companion reward/skin, and queues cleanly if multiple achievements unlock at once'
  - 'The reveal is non-blocking (or cleanly dismissible with click/Escape), auto-settles after a short duration, and respects accessibility/reduced-motion preferences'
  - 'Headless UI tests verify unlock queue ordering, animation/toast rendering, dismissal, and accessible widget names'
---

## Context
Currently, unlocking an achievement in `studyfrog-achieve` updates the Achievements screen silently or via a plain status notice. As StudyFrog adds Tamagotchi companion skins (`EPIC-081`) and game modes (`EPIC-079`), celebrating newly earned achievements with a dedicated, joyful **achievement unlocked animation** makes milestones feel rewarding and surfaces newly unlocked frog skins right when they are earned.

## Description
Build a smooth, non-intrusive achievement-unlock celebration component in `studyfrog-ui`:
1. **Unlock Queue & Trigger (`studyfrog-ui`)**:
   - Queue newly unlocked achievement IDs (`Vec<UnlockedToast>`) whenever `studyfrog-achieve` reports new unlocks (post-review, post-run summary, exam completion, or milestone check).
   - Display one celebratory card/toast at a time (e.g. slide-in + badge pop/sparkle ring rendered via `egui` painter + `ctx.request_repaint()` while animating).
2. **Celebration Content & Companion Link**:
   - Show the achievement icon/badge, name, tier, brief description, and—when linked to `EPIC-081`—a preview/callout of the unlocked StudyFrog skin or accessory (with a quick **"Equip"** or **"View"** action).
3. **Polish & Accessibility**:
   - Auto-dismiss after a few seconds (pausing on hover), dismiss immediately on click/`Dismiss`, and provide an instant static reveal when reduced motion is enabled.

## Acceptance Criteria
- [ ] When one or more achievements (or companion skins/tiers) unlock after a review, run, exam, or import, StudyFrog displays a celebratory unlocked animation/banner instead of a plain text notice
- [ ] The animation highlights the achievement badge, title, tier, and any unlocked companion reward/skin, and queues cleanly if multiple achievements unlock at once
- [ ] The reveal is non-blocking (or cleanly dismissible with click/Escape), auto-settles after a short duration, and respects accessibility/reduced-motion preferences
- [ ] Headless UI tests verify unlock queue ordering, animation/toast rendering, dismissal, and accessible widget names

## Design Notes
- Use `egui::Painter` shapes/rings with `palette_of(ui)` accent/success tokens and bounded animation duration (`~0.6s` entrance + `~4s` hold) so it never loops infinitely in `egui_kittest`.
- Keep `.rs` files $\le 250$ LOC (Invariant P6) and zero inherent `impl` blocks (Invariant P1).

## Dependencies
- `EPIC-081`, `studyfrog-achieve`

## Open Questions
- Should the unlock animation appear as a top-right/bottom-center floating celebration banner so it never blocks active typing, or a centered pop-in on post-run summary screens?
