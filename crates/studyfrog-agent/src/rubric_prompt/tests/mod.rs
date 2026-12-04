#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn the_prompt_names_the_choice_the_criteria_and_the_json_shape() {
    let sys = case_system(
        "A clinic screens for anxiety.",
        "Which instrument?",
        &["Short screen".to_owned(), "Interview".to_owned()],
        &["Short screen".to_owned()],
        &["addresses scoring speed".to_owned()],
    );
    for part in [
        "expected choice is: Short screen",
        "- addresses scoring speed",
        "criteria_results",
        "caveats",
    ] {
        assert!(sys.contains(part), "missing {part}: {sys}");
    }
}
