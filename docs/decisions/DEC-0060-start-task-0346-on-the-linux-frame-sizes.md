# DEC-0060: Start TASK-0346 on the Linux frame sizes, while TASK-0342 is deferred

- **Status:** accepted
- **Date:** 2026-12-09
- **Decided by:** the owner (Louis), in the chat: offered TASK-0346 with the same exception as TASK-0344, the owner
  answered "Deploy agents and go".
- **Items affected:** TASK-0346 (blocked by TASK-0342), TASK-0342 (deferred), EPIC-086, BUG-0064
- **ADR:** none.

## Question

TASK-0346 (convert the remaining by-value functions over 100 KB to in-place updates) is blocked by TASK-0342, which
the owner deferred (DEC-0058). Can TASK-0346 start, measuring with the committed TASK-0342 script on Linux?

## Decision

Yes, on the same terms as DEC-0058 for TASK-0344: TASK-0346's `blocked_by` drops TASK-0342, and its frame sizes are
measured with the TASK-0342 script on the Linux debug rlib.

## Consequences

- TASK-0346's 10,000-byte and 100,000-byte criteria are checked on Linux. The Windows 1 MB stack target of BUG-0064
  is confirmed on Windows later (TASK-0343).
- As the callees become in-place, the `update::bridge::in_place` calls that reach them (DEC-0059, TASK-0345) can be
  replaced by direct in-place calls, removing their cost from the chains.
