# DEC-0058: Start TASK-0344 on the Linux frame sizes, before TASK-0342's Windows measurement

- **Status:** accepted
- **Date:** 2026-12-09
- **Decided by:** the owner (Louis), in the chat: asked whether TASK-0344 may start on the Linux numbers, the owner
  answered "Yes do that".
- **Items affected:** TASK-0344 (blocked by TASK-0342), TASK-0342 (deferred), EPIC-086, BUG-0064
- **ADR:** none.

## Question

TASK-0344 (convert the four largest frames to in-place updates) is blocked by TASK-0342 (the frame-size script).
The script is committed (e9c766fb), but TASK-0342 stays open until its Windows measurement is run. Can TASK-0344
start now, measuring with the script on Linux?

## Options

1. **Wait for the Windows measurement.** TASK-0344 waits until the owner runs the script on Windows.
2. **Start on the Linux figures.** The script on the Linux debug rlib gives `hooks::around` 123,928,
   `update::step` 13,944 and `update::update` 13,896 bytes, within about 1 percent of the Windows figures in
   `docs/research/state-size-options.md` (122,768, 13,840, 13,800).

## Decision

Option 2. TASK-0344's `blocked_by` drops TASK-0342, and its before and after frame sizes are measured with the
TASK-0342 script on the Linux debug rlib.

## Consequences

- TASK-0344's acceptance figures (10,000 bytes per converted function, the planner chain dropping by at least
  150,000 bytes) are checked on Linux. The Windows 1 MB stack target of BUG-0064 is still confirmed on Windows later
  (TASK-0343).
- TASK-0342 stays `in-progress` until its Windows measurement; it no longer blocks TASK-0344.
- Later the same day the owner deferred TASK-0342 ("TASK-0342 is deferred for now"): it goes back to `backlog` with its
  script committed; the Windows measurement waits until the owner picks it up again.
