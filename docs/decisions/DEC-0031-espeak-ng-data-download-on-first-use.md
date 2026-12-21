# DEC-0031: espeak-ng data is downloaded on first use, not redistributed

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the espeak-ng-data licence research of 2026-12-05 (no primary statement of the data licence exists; see ATTRIBUTIONS.md)
- **Items affected:** STORY-0270, STORY-0272, DEC-0030, EPIC-083
- **ADR:** none

## Decision

StudyFrog does not ship `espeak-ng-data` in the installer and does not redistribute it. The app fetches it from
its upstream on first use, shows its licence to the user before the download, and keeps it in the app's data folder.

## Consequences

- The sherpa-onnx Kokoro archive contains `espeak-ng-data`. The model download must exclude that folder, or fetch the
  data separately, so the installer and the app never hold a redistributed copy. This is a requirement for the
  model-download wizard (EPIC-083 follow-up 7).
- English read-aloud (Kokoro) and the planned German voice (Piper) both need the download. Each feature is usable only
  after the user accepts the licence and the download completes.
- Until the download and licence screen exist, English and German speech output stay unshipped.
- The licence of the data itself remains unstated upstream. The app shows the GPL-3.0-or-later reading that the
  eSpeak-ng project's program licence implies, and says that the data's own licence is not stated.

## Note (2026-12-21)

The licence of the eSpeak-ng data is recorded in DEC-0126: the owner decided GPL-3.0-or-later, and the German Piper path is a no-go. The earlier Apache reading (DEC-0127, renumbered from DEC-0043 on 2026-12-21) is reversed. DEC-0043 (6 December) records the German spike as blocked on this licence.
