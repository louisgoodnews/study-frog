use crate::counts::{count, counts};

#[test]
fn counts_are_sorted_by_name_and_add_up() {
    count("debug-zeta");
    count("debug-alpha");
    count("debug-alpha");

    let ours: Vec<(String, u64)> = counts()
        .into_iter()
        .filter(|(name, _)| name.starts_with("debug-"))
        .collect();
    assert_eq!(
        ours,
        vec![
            ("debug-alpha".to_string(), 2),
            ("debug-zeta".to_string(), 1)
        ]
    );
    assert!(counts().windows(2).all(|pair| pair[0].0 < pair[1].0));
}
