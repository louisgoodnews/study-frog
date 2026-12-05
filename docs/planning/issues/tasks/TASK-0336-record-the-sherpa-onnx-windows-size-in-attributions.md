---
id: TASK-0336
type: task
title: "Record the sherpa-onnx Windows size and the extracted-size gap in ATTRIBUTIONS.md"
status: done
resolution: completed
priority: medium
story: STORY-0271
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [ATTRIBUTIONS.md, docs/decisions/DEC-0030-speech-runtime-and-models.md]
commits: []
pull_requests: []
labels: [docs, speech, licence]
created: 2026-12-05
updated: 2026-12-05
---

# TASK-0336: Record the sherpa-onnx Windows size and the extracted-size gap in ATTRIBUTIONS.md

## Description

DEC-0030 requires the sherpa-onnx Windows binary size to be recorded before packaging. ATTRIBUTIONS.md still listed it
as an open item. Record the size of the v2.0.3 Windows x64 archive StudyFrog would download, and record that the
extracted size is unknown.

## Definition of done

- [x] Download size recorded in ATTRIBUTIONS.md (25.9 MB, GitHub's rounded figure, MD-Release archive)
- [x] Extracted size recorded as unknown
- [x] Open item removed from ATTRIBUTIONS.md

## Resolution

Recorded on branch `docs/sherpa-windows-size`. The MB figure is GitHub's rounded value for
`sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2`, read from the release page; it is not byte-exact. The
extracted size is not shown on GitHub and stays unknown until the archive is unpacked.

## Notes

The alternatives on the same release are MD-MinSizeRel (22.7 MB) and the no-tts variant (24.8 MB, no read-aloud).
