# DEC-0089: Size rotation uses a 5 MiB named limit and the existing keep count

- **Status:** accepted (2026-12-20, chosen by AGT-208 under the coordinator's brief; pending owner review)
- **Date:** 2026-12-20
- **Decided by:** AGT-208, for GAP-001
- **Items affected:** GAP-001
- **ADR:** none

## Question

GAP-001 asks for log files to roll over by size as well as by time. It leaves open the size limit and how many
files are kept.

## Decision

- **Rotation mode.** `Rotation::Size` is added next to the time rotations. The writer is in-house
  (`crates/studyfrog-logging/src/sink/size.rs`), because `tracing-appender` rolls by time only.
- **Size limit.** `SIZE_LIMIT_BYTES` is 5 MiB, the same limit the application log uses
  (`studyfrog-service/src/logging.rs`, `MAX_LOG_BYTES`). It is a fixed constant, not a config field, so the config
  shape does not change.
- **Files kept.** The existing `FileConfig::keep` counts the files, the current one included, as it does for the
  time rotations. The default is the caller's choice.
- **Names.** The current file is `<prefix>.log`; rotated copies are `<prefix>.log.1` and so on.

## Consequences

- A file that is already larger than the limit when it is opened is rotated on its next write.
- A single write larger than the limit goes into a fresh file in one piece; a line is never split across files.
- Rotation is measured, not timed: no measurements were taken (no build in this wave, DEC-0087).
