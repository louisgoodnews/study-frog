//! The Settings tabs as a rail of buttons (STORY-0227).
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use eframe::egui;

use crate::app_settings_ui::{SHOWN, SettingsTab, SettingsTabMsg, tab_label};
use crate::msg::Msg;
use crate::view::help::tr;
use crate::view::rail;

/// Interns a dynamically translated label into a bounded static cache (capped at 256 entries).
fn intern_static(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}

/// One button per tab, in order; a click selects that tab.
pub fn buttons(ui: &mut egui::Ui, current: SettingsTab, out: &mut Vec<Msg>) {
    let hint: &'static str = intern_static(tr("ui-settings-tab-hint"));
    let items: Vec<rail::Item<SettingsTab>> = SHOWN
        .into_iter()
        .map(|tab| (tab, tab_label(tab), hint))
        .collect();
    if let Some(tab) = rail::buttons(ui, &items, current) {
        out.push(Msg::SettingsTab(SettingsTabMsg::Select(tab)));
    }
}
