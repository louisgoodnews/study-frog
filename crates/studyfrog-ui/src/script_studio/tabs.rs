//! The open ScriptStudio tabs: creating, selecting, closing and editing them.

use std::path::PathBuf;

use super::{ConsoleFilter, ScriptTab, StudioState};

/// The FrogScript recipe a new studio opens with: a short example that lists cards and logs them.
const DEFAULT_RECIPE: &str = "# FrogScript Study Automation
cards = from stack * | where type \"card\"
log_info(\"Inspecting items\")
cards | where familiarity < 0.7 | set priority \"high\"
";

/// Create a new tab with given name, content, and optional path.
pub fn tab_new(
    name: impl Into<String>,
    content: impl Into<String>,
    path: Option<PathBuf>,
) -> ScriptTab {
    ScriptTab {
        name: name.into(),
        content: content.into(),
        path,
        dirty: false,
    }
}

/// Create a default StudioState with one initial draft recipe tab.
pub fn studio_new() -> StudioState {
    StudioState {
        tabs: vec![tab_new("quickstart.frog", DEFAULT_RECIPE, None)],
        active_tab: 0,
        filter: ConsoleFilter::All,
        available_scripts: Vec::new(),
        expanded: false,
        wiki: Default::default(),
    }
}

/// Currently active tab reference.
pub fn active_tab(s: &StudioState) -> Option<&ScriptTab> {
    s.tabs.get(s.active_tab)
}

/// Currently active tab mutable reference.
pub fn active_tab_mut(s: &mut StudioState) -> Option<&mut ScriptTab> {
    s.tabs.get_mut(s.active_tab)
}

/// Switch active tab index.
pub fn select_tab(s: &mut StudioState, idx: usize) {
    if idx < s.tabs.len() {
        s.active_tab = idx;
    }
}

/// Close tab by index, maintaining a valid active tab.
pub fn close_tab(s: &mut StudioState, idx: usize) {
    if idx < s.tabs.len() {
        s.tabs.remove(idx);
        if s.tabs.is_empty() {
            s.tabs.push(tab_new("untitled.frog", "", None));
            s.active_tab = 0;
        } else if s.active_tab >= s.tabs.len() {
            s.active_tab = s.tabs.len().saturating_sub(1);
        }
    }
}

/// Open a new empty tab.
pub fn new_tab(s: &mut StudioState, name: Option<&str>) {
    let title = name.unwrap_or("untitled.frog");
    s.tabs.push(tab_new(title, "", None));
    s.active_tab = s.tabs.len().saturating_sub(1);
}

/// Update source text of currently active tab.
pub fn set_active_code(s: &mut StudioState, code: String) {
    if let Some(tab) = active_tab_mut(s)
        && tab.content != code
    {
        tab.content = code;
        tab.dirty = true;
    }
}
