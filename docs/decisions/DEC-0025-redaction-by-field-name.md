# DEC-0025: Redact sensitive fields by name before they reach a sink

- **Status:** accepted. Accepted by the owner 2026-12-07 (implementation tracked in GAP-007)
- **Date:** 2026-12-04
- **Decided by:** agent (Claude Code session on `merge/agentic-starter`), pending owner acceptance
- **Research:** the current `Redacted<T>` wrapper in `crates/logging/src/redact.rs`; `tracing`'s
  `Visit` and `FormatFields` extension points, read in the crate sources
- **Items affected:** GAP-007
- **ADR:** none

## Question

GAP-007: a value logged under a sensitive name such as `token` is written in full unless the caller
wraps it in `Redacted<T>`. How should field names be redacted before any sink writes them?

## Options

1. **Wrapper only (status quo).** Callers wrap every secret. Cheap, but a forgotten wrapper leaks.
2. **Name list in `LogConfig`, applied by a custom field formatter.** The config holds names such as
   `token`, `password`, `api_key`. A formatter used by the human and JSON sinks replaces the value of any
   field with a listed name by `PLACEHOLDER`. Matching is exact and case-insensitive. The formatter is
   the only place that renders values, so no sink can skip it.
3. **A `Layer` that rewrites events.** Tracing events are immutable, so this would mean rebuilding
   events, which the crate cannot do cleanly.

## Proposed decision

Option 2. Its cost is one field formatter per sink (the two formats already exist in `fmt`) and one
list in the configuration file, which GAP-003 now loads. The list is empty by default, so existing
behaviour does not change until a name is added. Exact names only, not patterns, so the rule is easy
to read in a config file.

## Consequences

- A value is redacted only when its field name is listed. Values under other names still need `Redacted<T>`.
- The redaction applies to the console, the file and the recent-lines buffer used by crash reports
  (GAP-006), so a crash report cannot leak a listed field.
- Building this needs a custom `FormatFields` for both sink formats. That is a separate piece of work
  and is not started. GAP-007 stays open until the owner accepts this decision.
