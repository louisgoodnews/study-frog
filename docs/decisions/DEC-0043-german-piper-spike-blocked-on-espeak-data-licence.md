# DEC-0043: German Piper spike is blocked, not a go, until the owner settles the eSpeak-ng data licence

- **Status:** accepted
- **Date:** 2026-12-06
- **Decided by:** the coordinator, for the owner's review (STORY-0270 gate)
- **Research:** `docs/benchmarks/speech-spike-2026-12-06-piper-de/results.md` (sources in that file)
- **Items affected:** STORY-0270, DEC-0030, DEC-0031, DEC-0033, ADR 0016
- **ADR:** none

## Question

STORY-0270 criterion 2 says an unclear eSpeak-ng data licence is a no-go for the German path, and the question goes
to the owner. The data licence is unstated upstream (DEC-0031). Does the spike proceed to a German voice download?

## Decision

1. The spike records the German result as **blocked**. Its gate for the eSpeak-ng data licence is not passed, because
   the data licence is unstated, and the story says that is a no-go for the owner to decide.
2. No German voice file is downloaded. The voice's metadata (file names, sizes, SHA-256 digests, revision) is recorded
   from primary sources, which does not download the model.
3. The German download plan is added to `crates/studyfrog-net` (`piper_plan.rs`). It is not in the wizard's offers, and
   `german_piper_offers` returns it only when the DEC-0033 credit notice is shown.
4. No measurement (real-time factor, peak memory, listening check) is taken. These wait for the owner's decisions.

## Consequences

- German speech output stays unshipped. The owner must decide the eSpeak-ng data licence (DEC-0031) and the Piper
  voice's offline-use licence (DEC-0033, unknown per file) before the spike can produce a go or no-go.
- The plan lists the voice's two files only. Running the voice also needs `espeak-ng-data`, which DEC-0031 keeps as a
  separate download.
- The sherpa-onnx v2.0.3 runtime is the same release as the app's Windows runtime (STORY-0262, STORY-0269).
