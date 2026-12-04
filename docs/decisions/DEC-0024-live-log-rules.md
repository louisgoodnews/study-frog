# DEC-0024: Change log level rules of a running process through a shared lock

- **Status:** accepted
- **Date:** 2026-12-04
- **Decided by:** agent (Claude Code session on `merge/agentic-starter`), for owner review
- **Research:** `tracing-subscriber` reload module, read in the crate sources; no external comparison
- **Items affected:** GAP-002
- **ADR:** none

## Question

GAP-002: a developer cannot raise the level of one file in a running process. Which mechanism lets the
logging crate change the rules after start-up, and does the rule set stay the same for the console and
file layers?

## Options

1. **`tracing_subscriber::reload` around each layer's filter.** Each sink would need its own reload handle,
   and the handles must be kept in step on every change. Per-layer reload of filters is awkward with the
   layer stack used here, which builds one filter per sink.
2. **One `Arc<RwLock<ScopeFilter>>` shared by all layers and a `LogHandle`.** Every layer reads the same
   rules on each event; a change writes the rules once. Reads take a shared lock, which is cheap when there
   is no writer. Poisoning is ignored, so logging never panics.
3. **An atomic swap crate (`arc-swap`).** Lock-free reads, but one more dependency for a value that is
   written only by a developer command.

## Decision

Option 2. The handle is a plain value that `init` returns in `Guard`. The rules are the same ones `log parse`
describes, so the check and the change use one parser. The lock is measured nowhere yet; if the per-event
read shows up in a benchmark, option 3 is the next step.

## Consequences

- `studyfrog_logging::set_directives` changes the rules of the running subscriber; a bad directive leaves them as they were.
- The control channel the cli needs (GAP-002, the rest of it) is not built here. GAP-002 stays `in-progress`.
- `studyfrog-service` does not build on Windows (GAP-012), so the app crate was not checked here.
