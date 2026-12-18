# DEC-0078: The creation menu suggests the other format when the content is too long (threshold for owner)

- **Status:** proposed (agent decision, awaiting owner review)
- **Date:** 2026-12-18
- **Decided by:** agent on STORY-0329 (criterion 6), for owner review
- **Items affected:** STORY-0329
- **ADR:** none

## Question

STORY-0329 criterion 6 says the creation menu suggests a better-fit format "when the content is too long for the chosen
one". The owner's decision of 2026-12-16 places the suggestion in the creation menu, but nothing defines "too long" for
a card or a question, and the codebase has no limit for either.

## Options

1. **Count characters.** A card or question whose answer (the back, or the reference answer of a question) exceeds a
   fixed number of characters suggests the other format. The number is not chosen here. A question with a long
   reference is hard to type; a card with a long back is a candidate for a question's typed recall, or the reverse.
2. **Count words or lines.** Same shape, a different unit.
3. **Leave it to the user's own choice of limit in Settings.** Adds a setting; needs a settings item.

## Decision

Not decided. The criterion needs the owner to choose the direction (which format is suggested for which long
content) and the limit. Until then the criterion stays open on STORY-0329. No suggestion is shown in the creation
menu.

## Consequences

- Criterion 6 stays open. The owner's answer should name the direction, the unit and the number.
