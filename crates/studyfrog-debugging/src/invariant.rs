//! Invariant checks. The `invariant!` macro is exported from the crate root.

/// Panics with `name` when `condition` is false.
///
/// The check runs in debug builds, and in release builds when the `invariants` feature is on.
/// Otherwise it expands to nothing, so the condition must be free of side effects.
///
/// ```
/// studyfrog_debugging::invariant!(1 + 1 == 2, "arithmetic holds");
/// ```
#[macro_export]
macro_rules! invariant {
    ($condition:expr, $name:literal $(,)?) => {
        if cfg!(any(debug_assertions, feature = "invariants")) && !($condition) {
            panic!("invariant violated: {}", $name);
        }
    };
}

#[cfg(test)]
mod tests;
