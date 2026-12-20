---
id: STORY-0268
type: story
title: "Opt-in cloud handwriting recognition under the provider rules"
status: wont-do
resolution: wont-do
priority: medium
epic: EPIC-084
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m14, pdf, slm, ui]
estimate: 3
created: 2026-12-01
updated: 2026-12-01
---

# STORY-0268: Opt-in cloud handwriting recognition under the provider rules

## User story

- Add a cloud recogniser as a second implementation of the recogniser from STORY-0267, using a provider named in
  `providers.toml` (no new key store).
- Add the consent step and the display of exactly what is sent.
- Add the timeout, the error message and the button-driven fallback to local recognition.
- Record the recogniser's name in the converted note.

## Acceptance criteria

- [ ] Off by default; the consent step names the data sent; needs a confirmation
- [ ] No request when off (test)
- [ ] ADR 0009 rules: named provider, timeout, error in words, no silent retry (tests)
- [ ] No key in the vault or the stroke file (test)
- [ ] Recogniser name recorded in the note's front matter
- [ ] Failure offers local recognition by a press only

## Resolution

Open.

## Notes

### Context

EPIC-084 requires local recognition by default, with any cloud recognition opt-in and under the assistant's provider rules.
ADR 0009 sets those rules for the assistant: providers are plain data in `providers.toml`, a remote provider is off until
the user turns it on and sees in words what is sent, every call has a timeout, and nothing is retried silently. This story
applies the same rules to handwriting.

### Design Notes

- The provider list and its protocols are those of `docs/specs/agent.md`. A cloud recogniser is only offered for a provider
  that the assistant already accepts for remote use; this story adds no new provider.
- A connection whose host is local (`localhost`, `127.0.0.1`, `::1`) needs no consent screen under ADR 0009. A local model
  server is therefore not "cloud" and this story does not change its behaviour; the owner's wording of "cloud" decides
  whether such a server counts (open question).
- Only the strokes of the selected page or selection are sent, never the PDF file or other pages.

### Dependencies

- STORY-0267 (review dialog and recogniser interface).
- ADR 0009 (provider rules) and `docs/specs/agent.md` (provider file).
- STORY-0263 (the list of cloud options and what each receives).

### Open Questions

- Which cloud recogniser, if any, is offered in the first release? Options: none (local only, this story is not built); one
  named provider chosen from the list in STORY-0263; the provider already configured for the assistant. Owner to decide.
- Does a local model server on localhost count as cloud for the consent screen? Options: no, it follows ADR 0009's local
  rule (default); yes, it always shows the consent screen. Owner to decide.
