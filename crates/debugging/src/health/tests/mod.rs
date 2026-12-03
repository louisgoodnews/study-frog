use crate::health::{Check, all_passed, run_checks};

fn healthy() -> Result<(), String> {
    Ok(())
}

fn broken() -> Result<(), String> {
    Err("disk is full".to_string())
}

#[test]
fn passing_and_failing_checks_report_their_reason() {
    let outcomes = run_checks(&[
        Check {
            name: "good",
            run: healthy,
        },
        Check {
            name: "bad",
            run: broken,
        },
    ]);
    assert!(outcomes[0].passed);
    assert_eq!(outcomes[0].reason, None);
    assert!(!outcomes[1].passed);
    assert_eq!(outcomes[1].reason.as_deref(), Some("disk is full"));
}

#[test]
fn all_passed_is_true_for_no_checks_and_false_when_one_fails() {
    assert!(all_passed(&run_checks(&[])));
    assert!(!all_passed(&run_checks(&[Check {
        name: "bad",
        run: broken
    }])));
}
