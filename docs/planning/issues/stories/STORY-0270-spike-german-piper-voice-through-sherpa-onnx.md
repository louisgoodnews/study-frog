---
id: STORY-0270
type: story
title: "Spike: German Piper voice through sherpa-onnx"
status: blocked
resolution: null
priority: medium
epic: EPIC-083
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [aa5c454a, c27ec515, 537ecaf2, 62af1419, a7490941]
pull_requests: []
labels: [m14, docs, slm]
estimate: 3
created: 2026-12-02
updated: 2026-12-06
---

# STORY-0270: Spike: German Piper voice through sherpa-onnx

## User story

- Check the licence of the eSpeak-ng data first, from its source, and record it as found with the URL of its licence text.
  Stop and go to the owner if it is GPL-3.0 or unclear. No German voice file is downloaded before this check passes.
- Pick one named German Piper voice from the de_DE voices listed in DEC-0014 (rhasspy/piper-voices), record the reason for
  the choice, and check and record its voice-data licence as found, with the URL of the licence text.
- Run it through sherpa-onnx on a fixed German text, the same runtime as STORY-0262 and STORY-0269, so the ADR (STORY-0271)
  compares one runtime.
- Measure real-time factor (synthesis time divided by audio duration) and peak memory on the reference machine, and have the
  owner listen to each of five sentences.
- Write a go or no-go for German speech output on the reference machine: licence and speed only. Choosing the product voice
  is an owner decision.

## Acceptance criteria

- [x] One named German Piper voice is recorded with its voice id, model version, source URL and SHA-256 of each file, and the licence of its voice data is recorded as found, with the URL of the licence text
- [x] The licence of the eSpeak-ng data that the German path loads is recorded as found, with the URL of its licence text, before any German voice file is downloaded; if that data is GPL-3.0 or the licence is unclear, the result is a no-go and the question goes to the owner, not decided by the spike
- [x] The Piper engine (GPL-3.0) is not linked into the product: the results file records that only the ONNX voice files run through sherpa-onnx (Apache-2.0), and `cargo tree` shows no Piper engine crate in the dependency graph
- [ ] The recorded voice-data licence permits offline local use in the product; if it does not, or is unclear, the result is a no-go and the question goes to the owner, not decided by the spike
- [ ] Real-time factor is recorded as a median over 5 runs for a fixed German text (five sentences of 10 to 15 words, written into the results file), with the range and the 1-minute load before each run, measured in the quiet batch (every run started at a 1-minute load of 2.0 or less)
- [ ] Peak resident memory of each run is recorded in KiB from the child process
- [ ] The generated WAV files are written outside git, and their sample rate, channel count and duration are recorded
- [ ] A listening check by the owner is recorded as pass or fail for each of the five sentences; no automatic quality score is reported as a result
- [x] The runtime is the same sherpa-onnx release as STORY-0262 and STORY-0269, or the results file records why it is not, and a no-go is written if the Piper voice does not run on it
- [x] The time to first audio for a card is not claimed: the results file states it is not measured, and the read-aloud budget is left to STORY-0272

## Resolution

Blocked (2026-12-06, DEC-0043). Gate result: no-go until the owner decides. The eSpeak-ng data licence is unstated
upstream (the program is GPL-3.0 or later), so criterion 2 treats it as unclear. No German voice was downloaded.
Done: voice metadata and digests from primary sources, the download plan in `crates/studyfrog-net/src/piper_plan.rs`
(not offered without the credit notice, 5 tests pass), and the results file
`docs/benchmarks/speech-spike-2026-12-06-piper-de/results.md`. Not done: the voice's offline-use licence (unknown per
file, criterion 4), and every measurement and the owner's listening check (criteria 5 to 8).

## Notes

### Context

EPIC-083 follow-up 3, rescoped by DEC-0015 (option b, accepted 2026-12-02). The original story was a spike for one
German Kokoro voice. DEC-0014 found that the official Kokoro v1.0 release has no German voice, and that the community German
fine-tunes have a training-data provenance question the owner has not decided. DEC-0014 accepted English-only read-aloud now
(STORY-0272) and a German Piper spike later, after the eSpeak-ng data licence is checked. This story is that spike.

The Kokoro criteria of the earlier version (one Kokoro German voice, its fine-tune's licence) are withdrawn by DEC-0014 and
DEC-0015. The story was `blocked` on that point and moves to `backlog` on the owner's acceptance of DEC-0015. Its ticked
criterion (time to first audio) was unticked: it holds only as a statement that the work is not done.

The research note (`docs/research/voice-local-models-report.md`) recommends Piper not as the default, because its engine is
GPL-3.0 and its upstream repository is archived. The spike runs only the ONNX voice files through sherpa-onnx, which is
Apache-2.0, so the GPL engine is not linked. Whether the eSpeak-ng data that Piper uses is GPL is unverified (DEC-0014,
Option B) and is the first check.

### Design Notes

- Benchmark plan (`docs/guides/BENCHMARKING.md`): the same batch rules as STORY-0269: machine identity from
  `scripts/bench-machine.sh` before the batch, the quiet gate before every run, 5 runs, the load and busy count in each header,
  medians with ranges, results under `docs/benchmarks/speech-spike-<date>-piper-de/`. The text is fixed so that runs are
  comparable; the duration of the output is the denominator, so a longer output does not make a run look faster.
- Speech output has no budget in BENCHMARKING.md yet. This spike records figures; it sets none.
- The listening check is recorded as a file in the results folder (one pass or fail line per sentence, with the owner's name
  or handle as given). It is not claimed in the story or in a commit message without that file.
- Model files and WAV output stay outside git, as the spike clips do.

### Dependencies

- EPIC-083 (research note and privacy position).
- STORY-0262 (the sherpa-onnx runtime, the quiet-batch method and the machine rules). STORY-0262 is `done`.
- STORY-0269 (the same sherpa-onnx release and the same batch rules).
- DEC-0014 (German speech output voice: English now, German Piper spike later) and DEC-0015 (this re-scope).
- EPIC-067 (reference machine and benchmark rules).
- Precondition: the eSpeak-ng data licence check (criterion 2). It comes before any download, and a GPL-3.0 or unclear result stops the story.
- Feeds STORY-0271 (ADR: speech runtime), which depends on this story and STORY-0269.

### Open Questions

- Is the eSpeak-ng data licence GPL-3.0, or permissive? This is unverified (DEC-0014, Option B). If it is GPL-3.0 or unclear,
  the German path is a no-go and the question is an owner or lawyer question; the spike does not decide it.
- Does the owner accept the voice-data licence of the chosen German voice for offline use in the product? If unclear, it is
  an owner question.
