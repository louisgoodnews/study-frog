//! The per-area executors: one function per effect area, each performing its own effects.
//! Split out of `execute` to keep it under the line cap; behaviour is unchanged.

use super::{Worker, open, preview, save_settings, search};
use crate::effect::{
    EffectBackup, EffectBrowse, EffectEditor, EffectImport, EffectPlanner, EffectRehearsal,
    EffectReports, EffectVault,
};
use crate::msg::{Msg, MsgVault};
use crate::{exec_backup, exec_doc, exec_import, exec_plan, exec_profile, exec_run};
use studyfrog_service::track::create_card_tracked;

mod vault;
mod editor;

pub use vault::*;
pub use editor::*;
