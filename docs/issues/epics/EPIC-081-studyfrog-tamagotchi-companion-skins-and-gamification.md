---
id: EPIC-081
type: epic
title: "StudyFrog as Tamagotchi: companion frog, achievement-unlocked skins, and non-punitive gamification"
status: backlog
parents: []
labels: [m14, achieve, service, store, ui]
acceptance_criteria:
  - 'StudyFrog features a living companion frog avatar (header/Home/Profile or companion widget) whose mood/activity reflects recent study care without punitive "death" or guilt spirals (resting/napping calmly when idle)'
  - 'Existing and new Achievements (studyfrog-achieve) unlock cosmetic rewards for the frog (skins, hats/accessories, pond/lilypad props, color palettes, or growth/evolution stages)'
  - 'Users can browse unlocked vs. locked cosmetics, see which achievement unlocks each item, and equip/customize their StudyFrog companion locally'
  - 'Companion mechanics stay lightweight and non-intrusive so study, rehearsal, and recall remain the primary focus'
---

## Context
Research on **Pet-like Learning Companion Systems (P-LCSs)** and the **Tamagotchi effect** in education shows that virtual companions outperform plain point-and-leaderboard gamification over the long term by reframing study habits as caregiving and fostering emotional attachment and ownership. However, empirical studies also highlight two critical pitfalls to avoid:
1. **Death / Neglect Anxiety**: Harsh penalties (pet dying or losing progress after missed days) trigger counterproductive anxiety and app abandonment. Companions should transition into calm **"sleeping / resting"** states during breaks and perk up immediately when the user returns.
2. **Pedagogical Friction**: Pet maintenance must never overshadow the actual learning task; study sessions, streaks, and mastery should *automatically* nourish the companion rather than adding tedious chore loops.
3. **Cosmetic Rewards as Identity & Milestone Markers**: Skins, accessories, and habitat props unlocked via achievements provide non-competitive status markers and creative personalization, sustaining engagement after initial novelty fades.

## Description
Turn StudyFrog's existing frog mascot and `studyfrog-achieve` system into a cohesive, calm companion ecosystem:
1. **Companion Frog State (`studyfrog-achieve` / `studyfrog-core`, `studyfrog-store`)**:
   - Track companion state (`Mood`: `Thriving`, `Happy`, `Focused`, `Resting/Sleepy`, `Excited` on unlock) derived from recent reviews, streaks, and bio/study care—never punitive or "dead".
   - Persist equipped cosmetics (`skin_id`, `hat_id`, `accessory_id`, `habitat_id`) in local vault/app settings (`vault.sqlite` or settings).
2. **Achievement-to-Cosmetic Unlock Catalog (`studyfrog-achieve`)**:
   - Map `studyfrog-achieve` rules/tiers (streak milestones, review counts, stack mastery, Match/Exam/Game achievements) to unlockable vector/SVG frog skins (e.g., *Scholar Frog*, *Astronaut Frog*, *Wizard Frog*, *Sleepy Pajama Frog*, *Golden Crown*) and habitat props.
3. **Companion & Wardrobe UI (`studyfrog-ui`)**:
   - Interactive animated vector frog companion in Home/Header/Achievements with hover status ("Feeling rested — ready for 10 cards!") and a **Wardrobe / Skins** tab or drawer showing unlocked cosmetics and how to unlock locked ones.
   - Pair with `STORY-0255` for celebratory achievement-unlocked animations when new tiers or skins are earned.

## Acceptance Criteria
- [ ] StudyFrog features a living companion frog avatar (header/Home/Profile or companion widget) whose mood/activity reflects recent study care without punitive "death" or guilt spirals (resting/napping calmly when idle)
- [ ] Existing and new Achievements (`studyfrog-achieve`) unlock cosmetic rewards for the frog (skins, hats/accessories, pond/lilypad props, color palettes, or growth/evolution stages)
- [ ] Users can browse unlocked vs. locked cosmetics, see which achievement unlocks each item, and equip/customize their StudyFrog companion locally
- [ ] Companion mechanics stay lightweight and non-intrusive so study, rehearsal, and recall remain the primary focus

## Design Notes
- Strictly local-first (Invariant P8), pure catalog/state rules in `studyfrog-achieve` (Invariant P1, $\le 250$ LOC per file).
- Vector-drawn cosmetics in `egui` (`studyfrog-ui`) so skins scale crisply at any DPI and respect dark/light themes (`palette_of(ui)`).
- Child story: `STORY-0255` (achievement unlocked animation).

## Dependencies
- `studyfrog-achieve` (`achieve.rs`, `catalog.rs`)
- `studyfrog-ui` vector mascot/icon rendering (`icons.rs` / `achievements`)

## Open Questions
- Should the companion frog's equipped skin also appear in the top bar logo (`🐸 StudyFrog`) or primarily on Home, Achievements, and Rehearsal summary?
- Should companion skins be global per user profile (`AppSettings`) or per vault?
