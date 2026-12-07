# StudyFrog planned features

What is built and released is in **[FEATURES.md](FEATURES.md)**. This page lists what is still open, as of 2026-12-07, from the generated board **[BOARD.md](docs/planning/BOARD.md)**: 9 in progress, 1 ready, 75 in the backlog and 749 closed, out of 834 items. Issue IDs link to their files. Statuses change often, so the board is the source of truth.

## In progress

| Issue | What is open |
| :--- | :--- |
| [STORY-0322](docs/planning/issues/stories/STORY-0322-speech-to-text-integration-through-sherpa-onnx.md), [STORY-0324](docs/planning/issues/stories/STORY-0324-push-to-talk-button-and-transcript.md), [STORY-0325](docs/planning/issues/stories/STORY-0325-sherpa-onnx-runtime-download-and-windows-loading.md) | The code for speech-to-text dictation is merged. Still open: a timed 10-second answer on the reference machine, a German clip checked through the app, the Parakeet path on Windows, and a decision on how the Windows runtime libraries are found (DEC-0041). |
| [STORY-0323](docs/planning/issues/stories/STORY-0323-push-to-talk-microphone-recording.md) | The recorder is built and its format is tested. Still open: a spoken-words check, a short-release check, and a disabled-microphone check on the reference machine. |
| [STORY-0263](docs/planning/issues/stories/STORY-0263-research-stroke-format-and-recognition.md), [STORY-0267](docs/planning/issues/stories/STORY-0267-convert-handwriting-to-a-reviewed-note.md) | Handwriting on PDF pages. The stroke format is chosen. Still open: a comparison of recognition options (CPU time and German and English accuracy), then converting handwriting to a reviewed note. |
| [STORY-0203](docs/planning/issues/stories/STORY-0203-budgets-replaced-by-measured-baselines.md) | Performance budgets are replaced by measurements on the owner's machine. Still open: the run-to-run spread measurement there. |
| [EPIC-086](docs/planning/issues/epics/EPIC-086-make-state-cheap-to-pass-by-value.md), [TASK-0335](docs/planning/issues/tasks/TASK-0335-convert-the-51-functions-over-100kb-to-in-place-updates.md) | Internal work to reduce the stack the app needs in debug builds (BUG-0064). Part of it is done; the rest is listed in the task. Not user-visible. |

## Ready

- [EPIC-067](docs/planning/issues/epics/EPIC-067-performance-benchmarking-and-continuous-improvement.md): performance benchmarking and continuous improvement.

## Backlog

### Localization
- [EPIC-087](docs/planning/issues/epics/EPIC-087-localize-studyfrog-into-many-languages.md): all user-visible text comes from a translation catalogue, and each language ships once it is reviewed. The catalogue format must be recorded as a decision before any translation starts. There is no translation code yet.
- Language stories, one per language, all in the backlog: English ([STORY-0274](docs/planning/issues/stories/STORY-0274-localize-studyfrog-into-english.md)), German ([STORY-0275](docs/planning/issues/stories/STORY-0275-localize-studyfrog-into-german.md)), French, Spanish, Italian, Portuguese, Dutch, Polish, Czech, Slovak, Hungarian, Romanian, Bulgarian, Greek, Swedish, Danish, Norwegian, Finnish, Russian, Ukrainian, Turkish, Arabic, Hebrew, Persian, Hindi, Bengali, Urdu, Chinese (Simplified and Traditional), Japanese, Korean, Vietnamese, Thai, Indonesian, Malay, Filipino, Swahili, Croatian, Serbian, Slovenian, Lithuanian, Latvian, Estonian, Catalan and Icelandic (STORY-0274 to STORY-0318). Each needs a native-speaker review.

### Platforms and packaging
- [EPIC-089](docs/planning/issues/epics/EPIC-089-cross-platform-build-gate-and-ci.md): the same checks pass on Windows, macOS and Linux.
- [EPIC-090](docs/planning/issues/epics/EPIC-090-platform-neutral-ipc-and-process-control.md): control, IPC and child processes on each operating system.
- [EPIC-091](docs/planning/issues/epics/EPIC-091-platform-paths-secrets-and-permissions.md): paths, secret files and permissions on each operating system.
- [EPIC-092](docs/planning/issues/epics/EPIC-092-windows-and-macos-packaging-and-release.md): installable Windows and macOS builds beside the Linux AppImage and tarball.
- [TASK-0334](docs/planning/issues/tasks/TASK-0334-implement-a-hardware-survey-for-macos.md): the hardware survey for macOS.

### Voice and handwriting
- [EPIC-083](docs/planning/issues/epics/EPIC-083-research-voice-handling-local-speech-models.md): research into local models for speech understanding and speech output.
- [STORY-0270](docs/planning/issues/stories/STORY-0270-spike-german-piper-voice-through-sherpa-onnx.md): a German read-aloud voice through sherpa-onnx. Waiting on the owner's listening check; the licence question is settled by DEC-0047.
- [STORY-0268](docs/planning/issues/stories/STORY-0268-opt-in-cloud-handwriting-recognition.md): opt-in cloud handwriting recognition under the provider rules.
- [EPIC-084](docs/planning/issues/epics/EPIC-084-pdf-editor-touch-and-handwritten-notes.md): a PDF editor with touch support and handwritten notes converted into Markdown.

### Logging and quality
- [GAP-002](docs/planning/issues/gaps/GAP-002-runtime-log-level-changes.md): change log levels in a running process. The proposal (DEC-0048) is on branch `gap-002-runtime-log-control` and awaits the owner.
- [GAP-007](docs/planning/issues/gaps/GAP-007-redaction-by-name.md): redact log fields by name, not only by type.
- [GAP-009](docs/planning/issues/gaps/GAP-009-files-over-the-150-line-limit.md): source files over the 150-line limit.
- [GAP-010](docs/planning/issues/gaps/GAP-010-undocumented-top-level-items.md): top-level items without doc comments or source pages.

### Interface and small items
- [STORY-0273](docs/planning/issues/stories/STORY-0273-ask-to-keep-or-discard-when-cancelling-a-create-dialog.md): ask whether to keep or discard when a create dialog is cancelled.
- [STORY-0319](docs/planning/issues/stories/STORY-0319-explain-or-rename-the-achievements-filter-tabs.md): explain or rename the Achievements filter tabs.
- TASK-0325 to TASK-0333: make the Rehearse setup, Homework, Reports, Achievements, Prompts, Settings, Help and Home panels use the full width.
- [TASK-0327](docs/planning/issues/tasks/TASK-0327-errors-should-show-an-error-toast-notification.md): errors show a toast notification.
- [BUG-0067](docs/planning/issues/bugs/BUG-0067-hovering-the-focus-timer-shows-two-hints.md): hovering the focus timer shows two hints.
