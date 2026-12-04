---
id: GAP-003
type: gap
title: "Logging configuration cannot be loaded from a file or from cli flags"
status: resolved
resolution: delivered
priority: medium
area: logging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-002]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [crate-logging]
created: 2026-12-03
updated: 2026-12-04
---

# GAP-003: Logging configuration cannot be loaded from a file or from cli flags

## Current state

Logging configuration loads from the `STUDYFROG_LOG` environment variable only. `LogConfig` serialises to JSON, but nothing reads a configuration file at start-up.

## Desired state

The prompt asks for configuration from a file, from environment variables and from the cli flags, in that order of precedence.

## Impact

Each project must pass its logging setup through code or the environment. Reviewing a setup means reading source rather than a file.

## Resolution

Resolved (2026-12-04). `crates/cli/src/logging_config.rs` loads a JSON logging file (`--log-config PATH`) and applies the `STUDYFROG_LOG` environment value and the `--log-level` and `--log-directives` flags. Precedence used: flags over environment over file over defaults (the prompt lists file, environment, flags, which reads as the reverse; the owner should confirm). The `studyfrog` app binary still starts logging from the environment only; that is part of GAP-008. Tested in `logging_config/tests/mod.rs`.
