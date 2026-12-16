//! Multi-tab ScriptStudio workbench and script manager for FrogScript and Python scripts.

pub mod wiki_panel;

mod files;
mod tabs;

use std::path::PathBuf;

pub use files::{discover_scripts, open_script, resolve_app_scripts, save_active_script};
pub use tabs::{
    active_tab, active_tab_mut, close_tab, new_tab, select_tab, set_active_code, studio_new,
    tab_new,
};

/// A script open in an editor tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptTab {
    /// Tab display title (e.g. `cram_session.frog`).
    pub name: String,
    /// Absolute or vault-relative path on disk if saved.
    pub path: Option<PathBuf>,
    /// Script source text.
    pub content: String,
    /// Unsaved modifications.
    pub dirty: bool,
}

/// Output log stream filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConsoleFilter {
    /// All entries.
    #[default]
    All,
    /// Stdout messages and user commands.
    Stdout,
    /// Diagnostic stderr traces and errors.
    Stderr,
    /// Lifecycle and application events.
    Events,
}

/// State of the ScriptStudio environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudioState {
    /// Open script tabs.
    pub tabs: Vec<ScriptTab>,
    /// Currently active tab index.
    pub active_tab: usize,
    /// Active log filter.
    pub filter: ConsoleFilter,
    /// Discovered script files from vault and app directories.
    pub available_scripts: Vec<PathBuf>,
    /// Whether ScriptStudio panel is expanded in console.
    pub expanded: bool,
    /// The FrogScript reference panel.
    pub wiki: crate::script_studio::wiki_panel::WikiView,
}

impl Default for StudioState {
    fn default() -> Self {
        studio_new()
    }
}
