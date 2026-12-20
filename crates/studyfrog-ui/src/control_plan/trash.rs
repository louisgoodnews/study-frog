//! The clicks `trash ...` stands for: the section reads the trash, restores or deletes one entry, or
//! empties it. Pure: a named entry must be one the section last listed, once it has been read.

use crate::control_cmd::TrashCmd;
use crate::control_plan::Plan;
use crate::msg::Msg;
use crate::state::State;
use crate::trash_ui::TrashMsg;

/// The plan for a trash command; an entry id the last listing did not show is refused.
pub fn plan(state: &State, cmd: &TrashCmd) -> Result<Plan, String> {
    let known = |id: &str| -> Result<(), String> {
        match &state.trash.rows {
            Some(rows) if !rows.iter().any(|r| r.id == id) => {
                Err(format!("no trashed entry {id} (trash list shows them)"))
            }
            _ => Ok(()),
        }
    };
    let one = |m: TrashMsg| Ok(vec![vec![Msg::Trash(m)]]);
    match cmd {
        TrashCmd::List => one(TrashMsg::Refresh),
        TrashCmd::Restore(id) => {
            known(id.as_str())?;
            one(TrashMsg::Restore(id.clone()))
        }
        TrashCmd::DeleteForever(id) => {
            known(id.as_str())?;
            one(TrashMsg::DeleteForever(id.clone()))
        }
        TrashCmd::Empty => one(TrashMsg::Empty),
    }
}
