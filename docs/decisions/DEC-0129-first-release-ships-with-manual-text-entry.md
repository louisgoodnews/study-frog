# DEC-0129: The first release ships with manual text entry in the review dialog

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner, accepting the decision agent's proposal (brief: STORY-0263-decisions.md)
- **Research:** DEC-0007 Q3 option (e); DEC-0090 item 3; DEC-0103; DEC-0099
- **Items affected:** STORY-0263 (Open Question 3), STORY-0267 (Open Question 2)
- **ADR:** none

## Question

If no local recogniser is good enough on the reference machine, does the first release ship with conversion off, or with
manual text entry in the review dialog?

## Decision

1. The first release ships with manual text entry in the review dialog. Convert opens the review, and the user types the
   text when recognition is not available.
2. The review dialog is the only entry point for v1 (answers STORY-0267 Open Question 2).
3. Conversion stays available when the owner installs the approved model (DEC-0090).

## Consequences

- No new code is needed. The review, Save, Cancel and the no-model reading state already exist on main.
- The German model is estimated at 40 to 140 s per page against the 60 s budget (DEC-0103). That is unmeasured, so the
  fallback is the likely first-release outcome.
- The review's no-model message must say that the handwriting model is not installed and that the text can be typed.
