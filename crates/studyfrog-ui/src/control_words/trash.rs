//! The words of `trash ...`: `trash list`, `trash restore <id>`, `trash delete <id>`, `trash empty`.

use crate::control_cmd::TrashCmd;
use crate::control_words_items::need;

/// The trash command the words after `trash` stand for. An entry id is the one `trash list` gives.
pub fn parse(words: &[String]) -> Result<TrashCmd, String> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    Ok(match need(&words, 0, "trash operation")? {
        "list" => TrashCmd::List,
        "restore" => TrashCmd::Restore(need(&words, 1, "entry id")?.to_owned()),
        "delete" => TrashCmd::DeleteForever(need(&words, 1, "entry id")?.to_owned()),
        "empty" => TrashCmd::Empty,
        other => {
            return Err(format!(
                "unknown trash operation {other} (list, restore, delete, empty)"
            ));
        }
    })
}
