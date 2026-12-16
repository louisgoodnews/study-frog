//! The answers of the screens that had only `nav`: the achievements, the graph, the assistant, the
//! settings sections, match mode, the folders, the PDF viewer, and a deleted stack. Pure.
//!
//! This module picks the answer for a screen command; the answers live in the submodules.

mod folders;
mod pdf_stack;
mod screen_json;

use serde_json::Value;

use crate::control_cmd::screens::{FoldersCmd, ScreenCmd};
use crate::state::State;

pub use pdf_stack::stack_deleted;

/// The answer of a screen command once its work has settled.
pub fn answer(state: &State, cmd: &ScreenCmd) -> Result<Value, String> {
    Ok(match cmd {
        ScreenCmd::Achievements(_) => screen_json::achievements_json(state),
        ScreenCmd::Graph => screen_json::graph_json(state)?,
        ScreenCmd::Assistant(_) => screen_json::assistant_json(state),
        ScreenCmd::Settings(_) => screen_json::settings_json(state),
        ScreenCmd::Match(_) => screen_json::match_json(state),
        ScreenCmd::Folders(FoldersCmd::List) => folders::folders_json(state),
        ScreenCmd::Folders(FoldersCmd::Open(path)) => folders::folder_opened(state, path)?,
        ScreenCmd::PdfOpen(_) => pdf_stack::pdf_opened(state)?,
    })
}
