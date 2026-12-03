# `scope_of`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/directive.rs:42`
- **Visibility:** private

## Purpose

Classifies a target as a file, module or crate scope.

## Notes

A `file:` prefix, or a target that ends in `.rs` or contains a `/`, makes a file scope. A target that contains `::` makes a module scope. Anything else is a crate scope.
