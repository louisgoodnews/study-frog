# `directives_check`

- **Kind:** function
- **Crate:** `studyfrog_cli`
- **Source:** `src/commands/config.rs:62`
- **Visibility:** `pub`

## Purpose

The `log-directives` health check: parses the directives in the `STUDYFROG_LOG` environment variable.

## Returns

`Ok(())` when the variable is unset, or when its directives parse.

## Notes

Reads the environment, so it is the one function in the command groups that depends on process state.
