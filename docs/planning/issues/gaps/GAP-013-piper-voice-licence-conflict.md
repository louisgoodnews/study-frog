---
id: GAP-013
type: gap
title: "The Piper German voice has conflicting licence statements (CC0 model card, MIT repository tag)"
status: resolved
resolution: delivered
priority: high
area: licensing
epic: EPIC-083
story: STORY-0270
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [ATTRIBUTIONS.md, docs/decisions/DEC-0033-piper-voice-licence-and-credit-notice.md, docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/decisions/DEC-0032-kokoro-voices-download-at-setup.md]
commits: []
pull_requests: []
labels: [licence, speech, german]
created: 2026-12-05
updated: 2026-12-05
---

# GAP-013: The Piper German voice has conflicting licence statements (CC0 model card, MIT repository tag)

## Description

The Piper voice `de_DE-thorsten-medium` is to be downloaded at first-start setup from upstream, never shipped
(DEC-0030, DEC-0032). Its licence must be shown to the user before the download. Two upstream statements disagree:

- The voice's model card on Hugging Face (`rhasspy/piper-voices`) states CC0.
- The Piper repository's tag or licence states MIT.

The voice was also trained on a dataset by Thorsten Müller, whose own licence terms may bind a model trained from
it. Until the conflict is settled, the German download screen cannot ship, and ATTRIBUTIONS.md records the licence as
unresolved.

## Impact

- The German read-aloud voice (STORY-0270) cannot be shipped or offered for download.
- The download screen must show a licence string, and this one is not settled.

## Resolution

Research (2026-12-05) found the conflict is mostly a misreading: CC0 is the licence of the training dataset, and MIT
is the repository's licence for the code. Recorded in DEC-0033: the voice's per-file licence is unknown, and the app
shows a credit notice (Thorsten Müller, CC0-1.0; Piper, MIT) before the download. ATTRIBUTIONS.md is updated to match.
The per-file licence stays unknown until the upstream maintainer states one.
