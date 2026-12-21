# DEC-0127: The eSpeak-ng data is accepted as Apache-2.0 for the German Piper spike

- **Status:** reversed (2026-12-21, DEC-0126): the eSpeak-ng data is GPL-3.0-or-later, so the German path is a no-go.
- **Date:** 2026-12-07
- **Renumbered:** from DEC-0043 on 2026-12-21, to resolve the duplicate number
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the eSpeak NG project's README and COPYING files (https://github.com/espeak-ng/espeak-ng). The project states the program is GPL-3.0 or later. Its component licences include Apache-2.0 (COPYING.APACHE) and BSD-2-Clause (the getopt compatibility code). The search did not find a separate licence for the language data.
- **Items affected:** STORY-0270 (acceptance criterion 2), EPIC-083, DEC-0014, DEC-0015
- **ADR:** none

## Question

STORY-0270 requires the licence of the eSpeak-ng data that the German Piper path loads to be recorded before any German voice file is downloaded. A GPL-3.0 or unclear result means no-go, and the owner decides.

## Decision

1. The eSpeak-ng data that the German path loads is accepted as **Apache-2.0**.
2. This is the owner's reading. It is recorded as a decision, not as a finding from the source: the project's own statement names GPL-3.0 or later for the program, and the Apache-2.0 and BSD-2-Clause licences found belong to components.
3. The German spike may now proceed to the voice-file step of STORY-0270. The voice-data licence and the remaining criteria still need checking.

## Consequences

- STORY-0270 criterion 2 is met by this decision. The owner recorded the reading, and the story stays `backlog` until its work is done.
- If the owner later finds the data is GPL-3.0, the German path becomes a no-go and this decision is reversed.
