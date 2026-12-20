# DEC-0104: Inline pictures decode on one worker thread

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the implementing agent AGT-247, under the budget of DEC-0102. The coordinator records it.
- **Items affected:** EPIC-093 (inline images); DEC-0102
- **ADR:** none.

## Decision

Picture decoding runs on one spawned worker thread with a job queue, following the pattern of `runtime.rs`. The UI thread
only uploads the pixels and inserts the texture into the 64 MiB cache. Pictures that are still queued show the
`picture-loading` placeholder.

## Reasons

- One thread, not one per picture, so a preview with many pictures never holds several decode buffers at once.
- No new crate is needed.
- The DEC-0102 budget is unchanged: decode-to-fit, the 24 Mpx refusal, the 32 MiB card cap, and the cache.

## Consequences

- The first-frame upload cost is unmeasured. The owner's measurement on the reference machine (DEC-0096) confirms it.
