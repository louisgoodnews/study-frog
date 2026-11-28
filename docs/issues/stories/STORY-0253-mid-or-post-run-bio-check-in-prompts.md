---
id: STORY-0253
type: story
title: "Prompt for bio check-in (eat, drink, sleep) mid-run or post-run during rehearsal"
status: backlog
epic: EPIC-078
parents: ['EPIC-078']
estimate: 5
labels: [m14, diary, rehearsal, service, ui]
acceptance_criteria:
  - 'Users can configure or trigger lightweight bio check-in prompts (when they last ate, drank, or slept) either mid-run (e.g. during a break/pause or after N items) or post-run on the rehearsal summary screen'
  - 'Prompts are non-blocking, skippable with one click (or Escape), and never interrupt typing/answering an active card'
  - 'Responses save directly as timestamped BioEvent records in the active vault and can be skipped or snoozed without losing rehearsal progress'
  - 'Settings allow choosing prompt timing (off, mid-run, post-run, or both) and respecting recent logs so users are not re-asked when already logged recently'
  - 'Headless UI and service tests verify mid-run/post-run prompt visibility, skip/snooze behavior, and bio event persistence'
---

## Context
Asking the user when they last ate, drank, or slept works best when it is tied to natural study transitions rather than requiring them to remember to open a separate form. Prompting gently **mid-run** (e.g., at a pause/break checkpoint or after a configurable item/time interval) or **post-run** (in the rehearsal summary flow) captures accurate bio state right alongside the study session.

## Description
Integrate lightweight, optional bio check-in prompts into the rehearsal lifecycle:
1. **Timing & Cooldown Policy (`studyfrog-core` / `studyfrog-rehearsal` / `studyfrog-service`)**:
   - Add bio prompt timing preference (`Off`, `MidRun`, `PostRun`, `Both`) and cooldown/staleness threshold (e.g. skip asking about water/food/sleep if logged within the last N hours).
2. **Mid-Run & Post-Run Prompt UI (`studyfrog-ui`)**:
   - **Mid-run**: Surface a calm, skippable inline card or break prompt (e.g. on pause or between items once the interval/item threshold is reached, never mid-question) with quick relative-time chips (`Just now`, `30m ago`, `1h ago`, `2h+ ago`, or exact time) for Eat / Drink / Sleep.
   - **Post-run**: Include an optional compact bio check-in card on the rehearsal summary screen (alongside existing post-run reflection/diary entry) so users can log or skip in seconds.
3. **Persistence & Reporting Link**:
   - Persist submitted answers as `BioEvent` records linked with optional session context so Reports can correlate mid/post-run bio state with that run's accuracy and latency.

## Acceptance Criteria
- [ ] Users can configure or trigger lightweight bio check-in prompts (when they last ate, drank, or slept) either mid-run (e.g. during a break/pause or after N items) or post-run on the rehearsal summary screen
- [ ] Prompts are non-blocking, skippable with one click (or Escape), and never interrupt typing/answering an active card
- [ ] Responses save directly as timestamped `BioEvent` records in the active vault and can be skipped or snoozed without losing rehearsal progress
- [ ] Settings allow choosing prompt timing (`off`, `mid-run`, `post-run`, or `both`) and respecting recent logs so users are not re-asked when already logged recently
- [ ] Headless UI and service tests verify mid-run/post-run prompt visibility, skip/snooze behavior, and bio event persistence

## Design Notes
- Reuse existing post-run summary / diary prompt integration patterns in `studyfrog-ui` rather than building a separate modal system.
- Keep `.rs` files $\le 250$ LOC (Invariant P6) and zero inherent `impl` blocks (Invariant P1).

## Dependencies
- `EPIC-078`

## Open Questions
- For mid-run prompts, should the default trigger be a natural break (e.g. after 15–20 items / 15 minutes, or on Pause) rather than interrupting short runs?
- Should quick chips capture relative time ("30m ago", "2h ago") and convert to concrete timestamps automatically?
