use super::*;

#[test]
pub(super) fn the_tabs_say_what_they_show_without_a_hover() {
    let mut h = harness(loaded());
    h.run();
    assert!(
        h.query_by_label(
            "All shows every achievement. Vault-wide shows those outside any stack. A stack tab shows that stack's achievements."
        )
        .is_some(),
        "the explanation under the tabs is missing"
    );
}
