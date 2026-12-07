use crate::soft_check::check;

#[test]
fn check_returns_its_condition_and_never_panics() {
    assert!(check("debug-check", true, "fine"));
    assert!(!check(
        "debug-check",
        false,
        "expected to fail; this is logged at error"
    ));
}
