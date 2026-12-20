# DEC-0103: The handwriting model is verified once per app start and loaded per Convert

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-243 (docs/research/story-0267-model-cache.md), at the owner's request that research agents decide.
- **Items affected:** STORY-0267 (Convert and the model gate); DEC-0090; DEC-0094
- **ADR:** none.

## Decision

Option (d). The approved hash is verified once per app start. The model weights are loaded on each Convert, and no model is kept in memory between Converts.

## Rules that go with it

- The gate and the loader read the weights file once. The verified bytes are the loaded bytes. The current code reads the file twice, so the two can differ. This is a defect to fix in every option.
- The hash check may be skipped on a later Convert only when the file fingerprint is unchanged (length, device, inode, modification and change times), the record is more than two seconds newer than the change time, and the stat is unchanged across the read. Any change re-verifies the bytes read. A mismatch is refused, and the record is cleared.
- Where the change time is not available (for example Windows), every Convert verifies the hash.

## Basis and measurement

Estimates only: about 4.5 GB peak during a Convert, about 1.5 s reload per Convert, and decoding at 40 to 140 s per 20-line page. The owner's measurement comes first. If the median hash takes under 0.5 s on the owner's machine, the decision reverts to option (a), with the single read kept.

## Consequences

- No model stays resident between Converts, so there is no memory-pressure handling to write.
- The change list in section 8 of docs/research/story-0267-model-cache.md applies.
