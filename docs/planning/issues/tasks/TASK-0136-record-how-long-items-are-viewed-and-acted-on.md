---
id: TASK-0136
type: task
title: "Record how long items are viewed and acted on"
status: done
resolution: completed
priority: medium
story: STORY-0058
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f062b95b]
pull_requests: []
labels: [m10, store, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0136: Record how long items are viewed and acted on

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add view and action events to the store with a migration, and emit them from the item page and the rehearsal screen.

## Definition of done

- [x] Opening and closing an item page records a view with its duration, and idle time is not counted
- [x] Editing and answering record action time
- [x] Stored events are included in backups and can be switched off in Settings

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Idle time (no input for a minute) must not count. The tracking stays on the user's machine like all other data.
Done as `view_time.rs` (a pure tracker over `state.now`, input signalled by `Msg::Activity`, at most 5 s per tick so a suspended computer adds nothing, visits under 1 s dropped), table `item_view` (migration 13), `Effect::RecordView` and the `track_views` setting in `app.toml`. An `edit` event is written beside the `view` when the item was changed or saved during the visit. Answering time is not duplicated: it is derived from the timestamps of `run_event`, which the rehearsal already stores. A visit that is open when the app is closed is lost.

### Dependencies

The specification task of this story.
