# DEC-0045: Read aloud is English only; German and unset-language cards are disabled

- **Status:** accepted-by-default
- **Date:** 2026-12-07
- **Decided by:** coordinator under the owner's delegation. The owner may revisit this decision.
- **Research:** none; the rule follows from DEC-0014 (English-only read-aloud now) and the open item of STORY-0272
- **Items affected:** STORY-0272, crates/studyfrog-speech, crates/studyfrog-service, crates/studyfrog-ui
- **Commit:** d608354f (`feat/story-0272-german-rule`)
- **ADR:** none

## Question

The read-aloud control of STORY-0272 shows on every card, and the English voice reads whatever text the card holds. A German
card is therefore read with the English voice. What rule decides when the control is enabled?

## Decision

1. Read-aloud is enabled only for an item whose front-matter `language` key names English (`en`, `en-GB`, `en_US` or
   `English`, in any case).
2. An item whose `language` is another value (such as `de`) is disabled.
3. An item whose `language` is not set is disabled. The words of the text are never used to guess the language.
4. A disabled control shows the message "Read aloud is English only for now". The card keeps its text, and no error dialog is
   raised. The check for the English voice runs after this rule.

## Consequences

- The signal is an existing kind of front-matter key (a one-line value kept verbatim by the format), not a typed field. Cards
  that should be read aloud need `language: en` added. Cards without the key are not read until they have it.
- German cards stay silent until the German path (STORY-0270) is decided. This rule does not decide German speech.
- The audible check on a real audio device stays open for the owner, as before.
