//! The grading and peer prompts: that they carry the task, the rubric and the answer.

use studyfrog_agent::lecture_grade::grade_messages;
use studyfrog_agent::lecture_peer::peer_messages;
use studyfrog_agent::lecture_prompt::PromptRole;

use super::rubric;

#[test]
fn the_grading_prompt_carries_the_task_rubric_and_answer() {
    let messages = grade_messages(
        "Dr Lin",
        "Cell walls",
        "Say what a cell wall does.",
        &rubric(),
        "It protects the cell.",
    );
    assert_eq!(messages[0].role, PromptRole::System);
    let system = &messages[0].content;
    assert!(system.contains("Dr Lin"));
    assert!(system.contains("Cell walls"));
    assert!(system.contains("- Names the function"));
    assert!(system.contains("- Gives an example"));
    assert!(system.contains("\"criteria\""), "the reply shape is named");
    assert_eq!(messages[1].role, PromptRole::User);
    assert!(messages[1].content.contains("It protects the cell."));
}

#[test]
fn the_peer_prompt_names_the_group_and_the_rubric() {
    let messages = peer_messages(
        "Cell walls",
        "Say what a cell wall does.",
        &rubric(),
        &["Ada", "Ben"],
    );
    let system = &messages[0].content;
    assert!(system.contains("Ada and Ben"));
    assert!(system.contains("\"Cell walls\""));
    assert!(system.contains("- Gives an example"));
    assert_eq!(messages[1].role, PromptRole::User);
}
