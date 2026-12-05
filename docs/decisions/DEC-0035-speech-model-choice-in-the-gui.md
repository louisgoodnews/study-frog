# DEC-0035: The user chooses the speech-to-text model in the app, with Parakeet recommended

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the default-model analysis of 2026-12-05 (sources in DEC-0030, DEC-0034 and the two spike results)
- **Items affected:** DEC-0030, DEC-0034, STORY-0262, STORY-0271, STORY-0320
- **ADR:** none

## Decision

1. **Parakeet TDT v3 (int8) is the recommended speech-to-text model.** It is pre-selected in the app.
2. **Whisper small (int8) is the alternative**, and it is the fallback if Parakeet cannot load.
3. **The user chooses in the GUI.** The choice is shown with a plain explanation of the advantages and disadvantages
   of each model, before the user picks. The app does not choose silently.
4. The owner has not yet set a push-to-talk latency budget. The GUI text must not state one.

## Advantages and disadvantages to show the user

| | Parakeet TDT v3 (recommended) | Whisper small (alternative) |
|---|---|---|
| Answer time, 10 seconds of speech | About 1 to 2 seconds | About 5 seconds |
| Download | About 671 MB | About 375 MB |
| Accuracy on the test clips | Equal within the sample (German 4 errors, English 8) | Equal within the sample (German 3 errors, English 9) |
| Memory, German | About 1.4 GB | About 0.96 GB (Windows, different measurement) |
| Licence duty | Attribution to NVIDIA (CC-BY-4.0) | MIT code; attribution notice |

The accuracy line must say that the sample is small (about 6 clips), so the two are not distinguishable from it.

## Consequences

- The GUI needs a model chooser in first-start setup and in settings, showing the text above.
- The fallback applies only when the chosen model cannot load. It is not a silent switch between models.
- The Parakeet memory and Windows working-set figures are still unmeasured. The GUI text must not show a Parakeet
  memory number until measured. STORY-0320 tracks the work.
- The larger accuracy test (30 or more clips per language) can still change the recommendation. If it does, a new DEC
  revises it.
