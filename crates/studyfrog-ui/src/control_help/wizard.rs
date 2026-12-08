//! The command table rows of the setup wizard (STORY-0212, DEC-0053): its status, its steps, and the starts, downloads
//! and speech choice that the wizard's own buttons do. A download starts only from its own word.

use crate::control_help::Row;

/// Rows for the setup wizard.
pub const ROWS: &[Row] = &[
    (
        "wizard | wizard status",
        "Setup wizard: whether it is open, its current step (local_model, remote_provider, minilm, summary), each step's status, the speech items (index, title, installed, downloading, error), the chosen speech model, and the MiniLM and Ollama downloads",
        "read",
    ),
    (
        "wizard start | wizard finish",
        "Setup wizard: open it at its first optional step, or close it (the summary's Finish)",
        "write",
    ),
    (
        "wizard step next | previous | skip",
        "Setup wizard: go to the next or previous step, or skip the current one; a step starts no download",
        "write",
    ),
    (
        "wizard step goto <step>",
        "Setup wizard: show this step (local_model, remote_provider, minilm, summary)",
        "write",
    ),
    (
        "wizard minilm download",
        "Setup wizard: start the MiniLM download (the MiniLM step's button); the answer comes when it has finished",
        "write",
    ),
    (
        "wizard ollama pull",
        "Setup wizard: pull the suggested Ollama model into the local Ollama service (the local model step's button)",
        "write",
    ),
    (
        "wizard speech choose parakeet|whisper",
        "Setup wizard: save the speech model the user chose (the same as the speech chooser)",
        "write",
    ),
    (
        "wizard speech download <index>",
        "Setup wizard: download the speech item at this index from wizard status (the item's own download button)",
        "write",
    ),
];
