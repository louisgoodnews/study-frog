---
id: GAP-013
type: gap
title: "The Piper German voice has conflicting licence statements (CC0 model card, MIT repository tag)"
status: open
resolution: null
priority: high
area: licensing
epic: EPIC-083
story: STORY-0270
milestone: null
blocked_by: []
blocks: [TASK-0337]
relates_to: [DEC-0030]
duplicate_of: null
references: [ATTRIBUTIONS.md, docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/decisions/DEC-0032-kokoro-voices-download-at-setup.md]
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

## Next steps

- Research the licence of the voice model and its training dataset from primary sources (research agent, 2026-12-05).
- Record the outcome in a DEC, and update ATTRIBUTIONS.md's Piper row and open items to match.

## Resolution

Open.
