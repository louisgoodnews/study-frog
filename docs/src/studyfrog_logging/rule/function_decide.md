# `decide`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/rule.rs:21`
- **Visibility:** `pub`

## Purpose

Returns the level that applies to an event at a site.

## Parameters or fields

- `rules`: the rules, in the order written.
- `default`: the level when no rule matches.
- `site`: where the event was emitted.

## Returns

The level of the most specific matching rule, or `default` when none matches.

## Notes

When two matching rules are equally specific, the one written later wins.
