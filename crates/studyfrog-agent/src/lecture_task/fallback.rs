//! The fixed task used when the teacher's reply does not parse.

use super::{GeneratedTask, TaskMode};

/// A fixed task about `topic`, used when the model's reply does not parse. Same input, same task.
pub fn fallback_task(topic: &str, mode: TaskMode) -> GeneratedTask {
    let topic = match topic.trim() {
        "" => "this lecture",
        named => named,
    };
    let prompt = match mode {
        TaskMode::Solo => format!(
            "In your own words, explain the main idea of {topic}. Give one example from the material."
        ),
        TaskMode::Group => format!(
            "Together, explain the main idea of {topic}. Give one example from the material and say \
             how each member's part fits in."
        ),
    };
    GeneratedTask {
        title: format!("Explain {topic}"),
        prompt,
        rubric: [
            "States the main idea correctly",
            "Gives one example from the material",
            "Explains why the idea matters",
        ]
        .iter()
        .map(|point| (*point).to_owned())
        .collect(),
        mode,
    }
}
