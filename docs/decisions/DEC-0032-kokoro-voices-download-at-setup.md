# DEC-0032: Kokoro voices are downloaded at setup when the upstream allows it

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the Kokoro voice-file research of 2026-12-05 (the voices are one `voices.bin` file; see DEC-0030)
- **Items affected:** STORY-0272, DEC-0030, DEC-0031, EPIC-083
- **ADR:** none

## Decision

Kokoro's model files, including the voice file, are downloaded by the first-start setup, like the other models. They
are not shipped in the installer. Where a file cannot be fetched from upstream on its own, that file ships with the
application instead.

## Consequences

- The Kokoro voice file (`voices.bin`, holding every voice, including `af_heart`) is a setup download step. The
  download wizard (EPIC-083 follow-up 7) must list it with the other models.
- The `espeak-ng-data` folder inside the Kokoro archive is excluded from the download (DEC-0031).
- The installer size drops by the Kokoro share of the model weights (about 336 MB; DEC-0030).
- If a future upstream removes the separate file, this decision is revisited and the file ships with the app.
