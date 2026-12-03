# `specificity`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/scope.rs:42`
- **Visibility:** `pub`

## Purpose

Ranks a scope. A larger value is more specific.

## Returns

A pair that orders file over module over crate over application, and longer names over shorter ones.
