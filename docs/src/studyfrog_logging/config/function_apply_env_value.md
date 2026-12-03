# `apply_env_value`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/config.rs:75`
- **Visibility:** `pub`

## Purpose

Returns a configuration with its directives replaced by an environment value, when one is given.

## Parameters or fields

- `base`: the configuration to change.
- `value`: the environment value, or `None`.

## Notes

Pure by design. The caller reads the environment, so this function can be tested without it.
