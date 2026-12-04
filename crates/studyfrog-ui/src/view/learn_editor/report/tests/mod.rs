use super::summary_line;

#[test]
fn nouns_agree_with_their_counts() {
    assert_eq!(summary_line(1, 1, 1), "1 run (1 finished), 1 item reached.");
    assert_eq!(
        summary_line(2, 0, 0),
        "2 runs (0 finished), 0 items reached."
    );
}
