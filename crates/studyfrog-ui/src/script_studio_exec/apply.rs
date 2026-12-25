//! Applies ScriptStudio messages to the state: tabs, script files, the log filter and running a script.

use std::path::Path;

use studyfrog_script::log_stream::StreamKind;

use crate::console_ui::{ConsoleMsg, EntryKind};
use crate::model::ui_language::label_args;
use crate::script_studio::{
    close_tab, discover_scripts, new_tab, open_script, save_active_script, select_tab,
    set_active_code,
};
use crate::state::State;

use super::exec::execute_studio_script;
use super::push_entry;

/// Dispatch ScriptStudio messages to update editor tabs, run scripts, or filter output.
pub fn apply_studio_msg(state: &mut State, msg: ConsoleMsg) {
    match msg {
        ConsoleMsg::StudioSelectTab(i) => select_tab(&mut state.console.studio, i),
        ConsoleMsg::StudioCloseTab(i) => close_tab(&mut state.console.studio, i),
        ConsoleMsg::StudioNewTab => new_tab(&mut state.console.studio, None),
        ConsoleMsg::StudioEditCode(code) => set_active_code(&mut state.console.studio, code),
        ConsoleMsg::StudioSetFilter(f) => state.console.studio.filter = f,
        ConsoleMsg::StudioToggleExpanded => {
            state.console.studio.expanded = !state.console.studio.expanded;
        }
        ConsoleMsg::StudioRefreshList => {
            let vault_root = state.vault.as_ref().map(|v| Path::new(&v.root));
            let app_scripts = crate::script_studio::resolve_app_scripts();
            let app_ref = app_scripts
                .as_deref()
                .unwrap_or_else(|| Path::new("scripts"));
            state.console.studio.available_scripts = discover_scripts(vault_root, app_ref);
        }
        ConsoleMsg::StudioOpenScript(path) => match std::fs::read_to_string(&path) {
            Ok(src) => {
                open_script(&mut state.console.studio, &path, &src);
                let p = path.display().to_string();
                let msg = label_args(&state.lang, "ui-misc-studio-opened", &[("path", &p)]);
                push_entry(state, EntryKind::Answer, msg);
            }
            Err(e) => {
                let (p, err) = (path.display().to_string(), e.to_string());
                let msg = label_args(
                    &state.lang,
                    "ui-misc-studio-open-failed",
                    &[("path", &p), ("error", &err)],
                );
                push_entry(state, EntryKind::Error, msg);
            }
        },
        ConsoleMsg::StudioSaveScript(name_opt) => {
            if let Some(name) = name_opt
                && let Some(tab) = crate::script_studio::active_tab_mut(&mut state.console.studio)
            {
                tab.name = name;
            }
            let vault_root = state.vault.as_ref().map(|v| Path::new(&v.root));
            match save_active_script(&mut state.console.studio, vault_root) {
                Ok(path) => {
                    let p = path.display().to_string();
                    let msg = label_args(&state.lang, "ui-misc-studio-saved", &[("path", &p)]);
                    push_entry(state, EntryKind::Answer, msg);
                }
                Err(e) => {
                    let err = e.to_string();
                    let msg = label_args(
                        &state.lang,
                        "ui-misc-studio-save-failed",
                        &[("error", &err)],
                    );
                    push_entry(state, EntryKind::Error, msg);
                }
            }
        }
        ConsoleMsg::StudioRunScript => {
            let (result, logs) = execute_studio_script(&state.console.studio, state);
            for entry in logs {
                let kind = match entry.stream {
                    StreamKind::Stdout => EntryKind::Stdout,
                    StreamKind::Stderr => EntryKind::Stderr,
                };
                push_entry(state, kind, format!("[{}] {}", entry.level, entry.message));
            }
            match result {
                Ok(val) => {
                    let v = val.to_string();
                    let msg = label_args(&state.lang, "ui-misc-studio-result", &[("value", &v)]);
                    push_entry(state, EntryKind::Script, msg);
                    push_entry(
                        state,
                        EntryKind::Event,
                        "script_finished {\"ok\": true}".to_string(),
                    );
                }
                Err(err) => {
                    let msg = label_args(&state.lang, "ui-misc-studio-error", &[("error", &err)]);
                    push_entry(state, EntryKind::Error, msg);
                    push_entry(
                        state,
                        EntryKind::Event,
                        "script_finished {\"ok\": false}".to_string(),
                    );
                }
            }
        }
        _ => {}
    }
}
