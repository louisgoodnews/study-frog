# studyfrog-debugging

A debugging toolkit: crash reports, invariant checks, timing, state snapshots and health checks.
Nothing here changes behaviour while it is switched off.

## Use it

```rust
use studyfrog_debugging::{HookSettings, invariant, install, time_it};

fn main() {
    install(HookSettings {
        report_dir: "crash-reports".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        arguments: std::env::args().collect(),
    });
    let total = time_it("sum", || (1..=10).sum::<u32>());
    invariant!(total == 55, "the sum of 1..=10 is 55");
}
```

## Parts

- **Crash reports.** `install` writes a report on every panic, logs an error through
  `studyfrog-logging`, and then runs the previous hook.
- **Invariants.** `invariant!` checks in debug builds, and in release builds with the `invariants`
  feature. Otherwise it expands to nothing.
- **Timing.** `time_it` logs how long an operation took at debug level.
- **Snapshots.** A `Registry` holds providers that return plain data. It is passed explicitly, with no
  global state.
- **Health checks.** `Check` values run with `run_checks`. `all_passed` summarises them.

## Not included

- Recent log lines and the redacted configuration in reports. See GAP-006.
- Spans for timed operations. See GAP-005.
