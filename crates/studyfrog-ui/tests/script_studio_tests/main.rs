#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests for ScriptStudio multi-tab environment, FrogScript pipeline execution, and console streams.

use studyfrog_core::plan::ItemKind;
use studyfrog_core::settings::vault_settings_default;
use studyfrog_core::uid::Uid;
use studyfrog_store::overview::ItemRow;
use studyfrog_ui::console_ui::{ConsoleMsg, EntryKind};
use studyfrog_ui::script_studio::{
    ConsoleFilter, active_tab, close_tab, new_tab, select_tab, tab_new,
};
use studyfrog_ui::script_studio_exec::{apply_studio_msg, execute_studio_script};
use studyfrog_ui::state::State;

mod sample_state;
mod script_saving_to_vault_scripts_directory;
#[allow(unused_imports)]
use script_saving_to_vault_scripts_directory::*;

use sample_state::*;
