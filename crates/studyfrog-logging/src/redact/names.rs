//! The list of sensitive field names, and the test that matches a field against it.

/// Returns true when `field` is one of `names`. Matching ignores ASCII case.
#[must_use]
pub(crate) fn is_listed(names: &[String], field: &str) -> bool {
    names.iter().any(|name| name.eq_ignore_ascii_case(field))
}
