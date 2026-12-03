#[test]
fn a_true_condition_does_not_panic() {
    crate::invariant!(2 > 1, "two is greater than one");
}

#[test]
#[should_panic(expected = "invariant violated: two is less than one")]
fn a_false_condition_panics_with_its_name() {
    crate::invariant!(2 < 1, "two is less than one");
}
