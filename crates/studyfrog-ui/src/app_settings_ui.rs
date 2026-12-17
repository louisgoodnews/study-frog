//! The tabs of the settings screen and the remembered tab, kept in `app.toml` (one file per profile). Pure.
use crate::effect::EffectVault;

use studyfrog_core::settings::AppSettings;

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

/// A tab of the settings screen, one per domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    /// Vault-wide and application-wide basics.
    General,
    /// Theme and layout.
    Appearance,
    /// Scheduler, retention and intervals.
    Study,
    /// Reading speed and run behaviour.
    Rehearsal,
    /// Answer comparison and the assistant.
    Answers,
    /// Notification behaviour.
    Notifications,
    /// Backups, restore and the vault's files.
    Data,
    /// Teachers and subjects.
    Subjects,
    /// Diary self-assessment scales and hints.
    Diary,
}

/// The tabs that have settings today, in order. A tab joins this list when its first setting arrives.
pub const SHOWN: [SettingsTab; 7] = [
    SettingsTab::Study,
    SettingsTab::Appearance,
    SettingsTab::Rehearsal,
    SettingsTab::Answers,
    SettingsTab::Diary,
    SettingsTab::Data,
    SettingsTab::Subjects,
];

/// The settings tabs, each with its tab, its stored key and its label.
const KEYS: [(SettingsTab, &str, &str); 9] = [
    (SettingsTab::General, "general", "General"),
    (SettingsTab::Appearance, "appearance", "Appearance"),
    (SettingsTab::Study, "study", "Study and scheduling"),
    (SettingsTab::Rehearsal, "rehearsal", "Rehearsal"),
    (SettingsTab::Answers, "answers", "Answers and AI"),
    (SettingsTab::Diary, "diary", "Diary and reflections"),
    (SettingsTab::Notifications, "notifications", "Notifications"),
    (SettingsTab::Data, "data", "Data"),
    (SettingsTab::Subjects, "subjects", "Subjects and teachers"),
];

/// Returns the stored key and the label of a settings tab, or empty strings when the tab is unknown.
fn entry(tab: SettingsTab) -> (&'static str, &'static str) {
    KEYS.iter()
        .find(|(t, _, _)| *t == tab)
        .map_or(("", ""), |(_, key, label)| (key, label))
}

/// The stable key written to `app.toml`.
pub fn tab_key(tab: SettingsTab) -> &'static str {
    entry(tab).0
}

/// The name shown on the tab.
pub fn tab_label(tab: SettingsTab) -> &'static str {
    entry(tab).1
}

/// The tab for a stored key.
pub fn tab_from_key(key: &str) -> Option<SettingsTab> {
    KEYS.iter().find(|(_, k, _)| *k == key).map(|(t, _, _)| *t)
}

/// The tab to show: the remembered one if it has settings, else the first.
pub fn current_tab(app: &AppSettings) -> SettingsTab {
    app.settings_tab
        .as_deref()
        .and_then(tab_from_key)
        .filter(|t| SHOWN.contains(t))
        .unwrap_or(SHOWN[0])
}

/// Messages of the tab bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTabMsg {
    /// A tab was chosen.
    Select(SettingsTab),
    /// Move to the next (1) or previous (-1) tab, wrapping around.
    Step(i32),
    /// Say during a run when an answer takes far longer than usual, or not.
    SlowAnswerNotice(bool),
}

/// `state` with one app setting changed by `edit`, and the app settings saved to `app.toml`.
fn change(state: &mut State, edit: impl FnOnce(&mut AppSettings)) -> Vec<Effect> {
    edit(&mut state.app);
    vec![Effect::Vault(EffectVault::SaveAppSettings(
        state.app.clone(),
    ))]
}

/// Selects a settings tab and stores it as the open tab, unless it is already selected.
fn select(state: &mut State, tab: SettingsTab) -> Vec<Effect> {
    if current_tab(&state.app) == tab {
        return Vec::new();
    }
    change(state, |app| {
        app.settings_tab = Some(tab_key(tab).to_owned())
    })
}

/// Handle a tab message.
pub fn update(state: &mut State, msg: SettingsTabMsg) -> Vec<Effect> {
    match msg {
        SettingsTabMsg::Select(tab) => select(state, tab),
        SettingsTabMsg::SlowAnswerNotice(on) => {
            change(state, |app| app.slow_answer_notice_off = !on)
        }
        SettingsTabMsg::Step(by) => {
            let at = SHOWN.iter().position(|t| *t == current_tab(&state.app));
            let n = SHOWN.len() as i32;
            let next = (at.unwrap_or(0) as i32 + by).rem_euclid(n) as usize;
            select(state, SHOWN[next])
        }
    }
}

/// Switch the recording of item views on or off.
pub fn set_track_views(state: &mut State, on: bool) -> Vec<Effect> {
    change(state, |app| app.views_untracked = !on)
}

/// A touch reached the app for the first time: store it, so later launches start in the touch layout (BUG-0063).
pub fn touch_seen(state: &mut State) -> Vec<Effect> {
    change(state, |app| app.touch_seen = true)
}

/// The result of storing `app.toml`: a failure is reported, success changes nothing.
pub fn saved(state: &mut State, result: Result<(), String>) -> Vec<Effect> {
    if let Err(e) = result {
        state.notice = Some(Notice {
            kind: NoticeKind::Error,
            text: format!("Could not remember the vault: {e}"),
        });
    }
    Vec::new()
}

/// Messages of the vault's scheduling switches.
#[derive(Debug, Clone, PartialEq)]
pub enum SrsMsg {
    /// The calibrated starting difficulty was switched on or off.
    CalibratedStart(bool),
    /// The switch was written: the refreshed vault, or why it could not be.
    CalibratedStartApplied(Result<Box<crate::state::VaultInfo>, String>),
}

/// Ask for the switch to be written, and keep the refreshed vault (or say why it failed).
pub fn srs(state: &mut State, msg: SrsMsg) -> Vec<Effect> {
    match msg {
        SrsMsg::CalibratedStart(on) => vec![Effect::Vault(EffectVault::SetCalibratedStart(on))],
        SrsMsg::CalibratedStartApplied(Ok(info)) => {
            state.vault = Some(*info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: "The starting difficulty setting was saved; new cards use it from their first answer."
                    .to_owned(),
            });
            Vec::new()
        }
        SrsMsg::CalibratedStartApplied(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not save the starting difficulty setting: {e}"),
            });
            Vec::new()
        }
    }
}
