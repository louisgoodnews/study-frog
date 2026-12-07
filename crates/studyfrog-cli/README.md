# studyfrog-cli

Operates the whole application from the command line, for debugging and development.

## Commands

| Command                              | Purpose                                                   |
|--------------------------------------|-----------------------------------------------------------|
| `version`                            | Print the version of this crate.                          |
| `app greet`                          | Print the application greeting (also the default).        |
| `config show`                        | Print the effective logging configuration.                |
| `config validate <file>`             | Check a JSON logging configuration file.                  |
| `log parse <directives>`             | Explain what a directive string does, one rule per line.  |
| `log tail <file> [-n <lines>]`       | Print the last lines of a log file.                       |
| `debug dump`                         | Print every registered state snapshot.                    |
| `debug check`                        | Run every health check. Exits 1 when one fails.           |
| `debug crashes [--dir <dir>]`        | List crash reports, oldest first.                         |
| `completions <bash\|zsh\|fish>`      | Print a shell completion script.                          |

Every command accepts `--format text` (the default) or `--format json`.

## Exit codes

| Code | Meaning                                          |
|------|--------------------------------------------------|
| 0    | The command succeeded.                           |
| 1    | The command ran and failed.                      |
| 2    | The command line was not valid.                  |

## Use it from another crate

```rust
fn main() {
    std::process::exit(studyfrog_cli::run(std::env::args()));
}
```

## Environment

- `STUDYFROG_LOG`: scope directives for logging, such as `info,my_crate::parser=debug`.

## Not included

- Changing log levels in a running process. See GAP-002.
- A run loop for the application. See GAP-008.
