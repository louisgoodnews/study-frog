---
id: EPIC-078
type: epic
title: "Bio recording: log when the user eats, drinks, or sleeps and report on it"
status: backlog
parents: []
labels: [m14, analytics, diary, service, store, ui]
acceptance_criteria:
  - 'Users can quickly record timestamped bio events for eating, drinking, and sleeping (e.g., meal/snack, hydration, sleep start/wake or duration) from StudyFrog'
  - 'Bio events are persisted locally per vault in SQLite (with optional notes/tags or amounts) and can be viewed, edited, or deleted'
  - 'Reports surface bio event timelines, daily/weekly summaries (last meal/drink, sleep windows/duration, hydration/meal cadence), and correlations with study/rehearsal performance'
  - 'Diary and Home/Rehearsal can optionally reference recent bio context without cluttering core study flows'
---

## Context
StudyFrog currently captures a subjective 1–5 `sleep` rating inside `DiaryEntry` (`studyfrog-core/src/diary.rs`) and correlates diary scales with review performance (`studyfrog-report/src/calibration.rs`), but it does not record **when** the user actually ate, drank, or slept. Because cognitive performance, focus, and recall depend heavily on sleep timing/duration, meal timing, and hydration, recording timestamped bio events enables both personal awareness and meaningful study-performance reporting.

## Description
Add local-first bio event recording and reporting across the stack:
1. **Domain Model & Local Persistence (`studyfrog-core`, `studyfrog-store`)**:
   - Define `BioKind` (`Eat`, `Drink`, `Sleep`) and `BioEvent` (timestamp / optional end timestamp for sleep windows, kind, optional label/amount such as meal type, ml/cups, or sleep quality, and optional note).
   - Store bio events in local SQLite (`vault.sqlite` migration) with indexed time-range queries (`list_bio_events`, `insert_bio_event`, `update_bio_event`, `delete_bio_event`).
2. **Service & Reporting Analytics (`studyfrog-report`, `studyfrog-service`)**:
   - Compute daily and rolling summaries: time since last meal/drink, daily meal/hydration counts, sleep duration and sleep/wake regularity, and correlation slices alongside rehearsal accuracy, latency, and diary ratings.
3. **Quick-Log UI & Reports Tab (`studyfrog-ui`)**:
   - Provide fast one-click / lightweight logging controls (e.g., quick-log action or Diary/Bio panel) to record "Ate", "Drank", or "Slept" with editable timestamp (defaulting to now) and optional details.
   - Add a **Bio** section/tab in Reports (and/or timeline alongside Diary) showing recent bio logs, daily/weekly patterns, and study-performance correlations.

## Acceptance Criteria
- [ ] Users can quickly record timestamped bio events for eating, drinking, and sleeping (e.g., meal/snack, hydration, sleep start/wake or duration) from StudyFrog
- [ ] Bio events are persisted locally per vault in SQLite (with optional notes/tags or amounts) and can be viewed, edited, or deleted
- [ ] Reports surface bio event timelines, daily/weekly summaries (last meal/drink, sleep windows/duration, hydration/meal cadence), and correlations with study/rehearsal performance
- [ ] Diary and Home/Rehearsal can optionally reference recent bio context without cluttering core study flows

## Design Notes
- Strictly local-first (Invariant P8): all bio events stay in the local vault SQLite database; no external sync or telemetry.
- Pure aggregation and correlation functions in `studyfrog-report` (Invariant P1); keep `.rs` files $\le 250$ LOC (Invariant P6) and no inherent `impl` blocks.
- Reuse existing `Diary` (`studyfrog-core/src/diary.rs`) and `Reports` (`studyfrog-report/src/calibration.rs`) patterns where helpful rather than duplicating time-series/correlation helpers.
- Child story: `STORY-0253` (mid-run / post-run bio check-in prompts during rehearsal).

## Dependencies
- Existing Diary and Calibration infrastructure (`studyfrog-core/src/diary.rs`, `studyfrog-report/src/calibration.rs`, `studyfrog-store`)

## Open Questions
- Should sleep be recorded as a single sleep/wake window (start + end timestamps) or also support quick "went to sleep" / "woke up" paired events?
- Which optional details are most useful without adding friction (e.g., water/caffeine/meal tags or simple presets vs free-form note)?
