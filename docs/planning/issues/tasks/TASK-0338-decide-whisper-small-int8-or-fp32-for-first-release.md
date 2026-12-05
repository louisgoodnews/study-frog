---
id: TASK-0338
type: task
title: "Decide Whisper small int8 or fp32 for the first release, from the int8 quality measurement"
status: done
resolution: completed
priority: high
story: STORY-0271
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0262, EPIC-083]
duplicate_of: null
references: [docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/adr/0016-speech-runtime.md, docs/benchmarks/whisper-int8-spike-2026-12-05/results.md]
commits: [3af1ddf5]
pull_requests: []
labels: [speech, benchmark, decision]
created: 2026-12-05
updated: 2026-12-05
---

# TASK-0338: Decide Whisper small int8 or fp32 for the first release, from the int8 quality measurement

## Description

DEC-0030 ships Whisper small but leaves the int8 or fp32 choice open. The owner asked for the int8 quality
measurement before deciding. The measurement is running on branch `measure/whisper-int8-2026-12-05`: WER and RTF for
int8 against the fp32 rows of ADR 0016, on the same clips and the same 5-run median method.

## Definition of done

- [x] Measurement results in `docs/benchmarks/whisper-int8-spike-2026-12-05/results.md` (WER, RTF, file sizes)
- [x] Owner chooses int8 or fp32 for the first release
- [x] The choice is recorded in a DEC (the ADR 0016 status update is on its own branch)

## Resolution

Decided in DEC-0034: the first release ships Whisper small as int8. Measurement in 3af1ddf5 (docs/benchmarks/whisper-int8-spike-2026-12-05/results.md).

## Notes

Installer cost from DEC-0030: Whisper small is about 374 MB as int8 and 969 MB as fp32.
