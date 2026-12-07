# studyfrog-logging

Structured logging to the console and to rolling files, with levels that can be set per source file,
module, crate and application.

## Use it

```rust
use studyfrog_logging::{LogConfig, Redacted, info, init};

fn main() {
    let config = LogConfig::default();
    let _guard = init(&config).expect("logging starts once");
    info!(user = "alice", token = %Redacted("secret"), "signed in");
}
```

Keep the guard alive for the whole program. Dropping it flushes pending file events.

## Scopes

Directives are comma-separated. The most specific matching scope wins:

| Directive                | Scope       | Matches                                 |
|--------------------------|-------------|-----------------------------------------|
| `info`                   | application | every event                             |
| `my_crate=debug`         | crate       | events from `my_crate` and its modules  |
| `my_crate::parser=trace` | module      | the module and its children             |
| `file:src/parser/tokens.rs=trace` or `src/parser/tokens.rs=trace` | file | the source file, on a path boundary |

## Configuration

`LogConfig` is plain data: `level`, `directives`, `format` (`human` or `json`), `console`, and an
optional `file` section (`directory`, `prefix`, `rotation`, `keep`).

The environment variable `STUDYFROG_LOG` replaces the directives at start-up, when the binary uses
`studyfrog_cli`.

## Not included

- Size-based rotation. See GAP-001.
- Loading configuration from a file or from flags. See GAP-003.
- Changing levels in a running process. See GAP-002.
- Spans from this crate's API. See GAP-004.
- Redaction by field name. See GAP-007.

The base of this crate is `tracing`. See [DEC-0023](../../docs/decisions/DEC-0023-adopt-the-template-standard-crates.md).
