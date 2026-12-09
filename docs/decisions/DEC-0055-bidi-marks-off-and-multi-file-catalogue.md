# DEC-0055: The catalogue has no bidi isolation marks, and a language may have several `.ftl` files

- **Status:** accepted (decided while doing TASK-0373; the owner may review it with TASK-0374)
- **Date:** 2026-12-09
- **Decided by:** the TASK-0373 agent, within DEC-0052 (format) and the 300-line cap of `.ftl` files
- **Research:** `docs/research/fluent-catalogue-strategy.md` section 2.5 (bidi isolation marks) and section 6.5 (the English text must equal the removed literal)
- **Items affected:** TASK-0373 (the setup wizard and window shell), TASK-0374 (font and bidi spike, which revisits the mark choice for right-to-left languages)

## Question

Fluent wraps every placeable in Unicode isolation marks (U+2068 and U+2069) by default. Rendered text would then differ from
the removed literal (`Step 1 of 3` would contain invisible marks), which breaks the byte-identity rule of research 6.5, the
accessible names that the tests query, and the rule that the English catalogue value equals the removed literal. Separately,
the wizard and the window shell need more `.ftl` text than one 300-line file holds.

## Decision

1. **No isolation marks.** `studyfrog-i18n` builds each bundle with `use_isolating` off. A translator who needs a placeable
   isolated from a right-to-left run must add the marks in the message. TASK-0374 decides whether right-to-left languages need
   them as a default; the decision then changes in one place (`bundle.rs`).
2. **Several files per language.** `SOURCES` joins the `.ftl` files of a language with `concat!(include_str!(..), ...)`, so one
   bundle holds the whole language. Each file stays under 300 lines (`check_catalogue.py`), a key defined in two files of the
   same language is an error, and the scripts read every file of a tag.
3. **Registry in parts.** The key registry is one table joined at compile time from parts in `registry/`, one part per file
   of at most about 30 entries, so each `.rs` file stays under 150 lines.

## Consequences

- Text on screen equals the catalogue value; the byte-identity check of TASK-0373 compares them directly.
- Plural and argument rules are unchanged: a plural is a Fluent selector, and arguments are named.
- A right-to-left language is not enabled by this decision (TASK-0374 gates it).
