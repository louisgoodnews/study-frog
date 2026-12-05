//! The achievements screen's update logic. Pure.
use crate::effect::{Effect, EffectReports, EffectVault};

use studyfrog_achieve::companion::cosmetic_for_rule;
use studyfrog_core::achievement::Metric;
use studyfrog_core::settings::AppSettings;
use studyfrog_service::achievements::{AchievementReport, Entry};

use crate::state::{Notice, NoticeKind, State};

/// One queued celebratory achievement unlock reveal (`STORY-0255`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlockReveal {
    /// Rule identifier.
    pub rule: String,
    /// Achievement title.
    pub title: String,
    /// Achievement description / stack context.
    pub detail: String,
    /// Optional companion skin/accessory unlocked by this achievement.
    pub cosmetic_id: Option<&'static str>,
    /// Optional companion skin/accessory display name.
    pub cosmetic_name: Option<&'static str>,
}

/// Queue of post-run / non-run achievement unlock reveals (`STORY-0255`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UnlockQueue {
    /// Queued reveals waiting behind `active`.
    pub pending: Vec<UnlockReveal>,
    /// Currently visible celebratory reveal, if any.
    pub active: Option<UnlockReveal>,
}

/// Which achievements the screen lists.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Filter {
    /// Everything.
    #[default]
    All,
    /// The achievements of the whole vault.
    Global,
    /// The achievements of one stack, by its key.
    Stack(String),
}

/// What the user did with the achievements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AchievementsMsg {
    /// List these achievements.
    Filter(Filter),
    /// A view needs the report (the stack page shows a summary); measure it once.
    Wanted,
    /// Equip a companion skin or accessory (`EPIC-081`).
    EquipSkin(Option<String>),
    /// Show or hide the companion frog surfaces (`EPIC-081`, Guardrail G1).
    ToggleCompanion(bool),
    /// Dismiss the active celebratory unlock reveal and promote the next queued one (`STORY-0255`).
    DismissUnlock,
}

/// Handle the achievements messages, applied in place by [`apply`].
pub fn update(state: State, msg: AchievementsMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = apply(&mut state, msg);
    (state, fx)
}

/// Applies an achievements message to the state and returns its effects.
fn apply(state: &mut State, msg: AchievementsMsg) -> Vec<Effect> {
    match msg {
        AchievementsMsg::Filter(achievements_filter) => {
            state.achievements_filter = achievements_filter;
            Vec::new()
        }
        AchievementsMsg::Wanted if state.achievements.is_none() && !state.achievements_wanted => {
            state.achievements_wanted = true;
            vec![Effect::Reports(EffectReports::CheckAchievements)]
        }
        AchievementsMsg::Wanted => Vec::new(),
        AchievementsMsg::EquipSkin(skin) => {
            let app = AppSettings {
                companion_skin: skin,
                ..state.app.clone()
            };
            let fx = vec![Effect::Vault(EffectVault::SaveAppSettings(app.clone()))];
            state.app = app;
            fx
        }
        AchievementsMsg::ToggleCompanion(on) => {
            let app = AppSettings {
                companion_off: !on,
                ..state.app.clone()
            };
            let fx = vec![Effect::Vault(EffectVault::SaveAppSettings(app.clone()))];
            state.app = app;
            fx
        }
        AchievementsMsg::DismissUnlock => {
            let unlock_queue = &mut state.unlock_queue;
            unlock_queue.active = if unlock_queue.pending.is_empty() {
                None
            } else {
                Some(unlock_queue.pending.remove(0))
            };
            Vec::new()
        }
    }
}

/// The entries the filter lets through, in the order of the rules.
pub fn visible<'a>(entries: &'a [Entry], filter: &Filter) -> Vec<&'a Entry> {
    entries
        .iter()
        .filter(|e| match filter {
            Filter::All => true,
            Filter::Global => e.key.is_empty(),
            Filter::Stack(key) => e.key == *key,
        })
        .collect()
}

/// The stacks that have achievements as (key, title), once each, in the order they first appear.
pub fn stacks_of(entries: &[Entry]) -> Vec<(&str, &str)> {
    let mut stacks: Vec<(&str, &str)> = Vec::new();
    for e in entries.iter().filter(|e| !e.key.is_empty()) {
        if !stacks.iter().any(|(key, _)| *key == e.key) {
            stacks.push((&e.key, e.stack.as_deref().unwrap_or(&e.key)));
        }
    }
    stacks
}

/// How many of a stack's achievements are unlocked, and how many it has.
pub fn stack_counts(entries: &[Entry], key: &str) -> (usize, usize) {
    let own: Vec<&Entry> = entries.iter().filter(|e| e.key == key).collect();
    (
        own.iter().filter(|e| e.unlocked.is_some()).count(),
        own.len(),
    )
}

/// The heading for what a rule measures.
pub fn category(metric: Metric) -> &'static str {
    match metric {
        Metric::StreakDays => "Streaks",
        Metric::RunsFinished => "Runs",
        Metric::ItemsRated | Metric::EasyRatings => "Ratings",
        Metric::ItemsLearned => "Cards",
        Metric::ItemsMastered => "Mastery",
    }
}

const CATEGORY_ORDER: [&str; 5] = ["Streaks", "Runs", "Ratings", "Cards", "Mastery"];

/// The entries under their headings: the vault's categories first, then one group per stack. The
/// unlocked ones come first within a group.
pub fn groups<'a>(entries: &[&'a Entry]) -> Vec<(String, Vec<&'a Entry>)> {
    let mut groups: Vec<(String, Vec<&'a Entry>)> = Vec::new();
    for e in entries {
        let label = match &e.stack {
            Some(title) => title.clone(),
            None => category(e.metric).to_owned(),
        };
        match groups.iter_mut().find(|(l, _)| *l == label) {
            Some((_, list)) => list.push(e),
            None => groups.push((label, vec![e])),
        }
    }
    let rank = |label: &str| CATEGORY_ORDER.iter().position(|c| *c == label);
    groups.sort_by_key(|(label, _)| rank(label).unwrap_or(CATEGORY_ORDER.len()));
    for (_, list) in &mut groups {
        list.sort_by_key(|e| e.unlocked.is_none());
    }
    groups
}

/// A message announcing what just unlocked, if anything.
pub fn unlock_text(report: &AchievementReport) -> Option<String> {
    if report.new.is_empty() {
        return None;
    }
    let names: Vec<String> = report
        .new
        .iter()
        .map(|e| match &e.stack {
            Some(stack) => format!("{} ({stack})", e.title),
            None => e.title.clone(),
        })
        .collect();
    Some(format!("Achievement unlocked: {}", names.join(", ")))
}

/// Keep the report; announce new unlocks. A failed check is reported but never interrupts anything.
pub fn checked(state: State, result: Result<AchievementReport, String>) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = checked_apply(&mut state, result);
    (state, fx)
}

/// Applies an achievement check to the state: queues an unlock reveal per new entry, shows the unlock text
/// as info, and stores the report. An error becomes an error notice.
fn checked_apply(state: &mut State, result: Result<AchievementReport, String>) -> Vec<Effect> {
    match result {
        Ok(report) => {
            for entry in &report.new {
                let detail = match &entry.stack {
                    Some(stack) => format!("{} ({stack})", entry.description),
                    None => entry.description.clone(),
                };
                let cosmetic = cosmetic_for_rule(&entry.rule);
                let reveal = UnlockReveal {
                    rule: entry.rule.clone(),
                    title: entry.title.clone(),
                    detail,
                    cosmetic_id: cosmetic.map(|c| c.id),
                    cosmetic_name: cosmetic.map(|c| c.name),
                };
                if state.unlock_queue.active.is_none() {
                    state.unlock_queue.active = Some(reveal);
                } else {
                    state.unlock_queue.pending.push(reveal);
                }
            }
            if let Some(text) = unlock_text(&report) {
                state.notice = Some(Notice {
                    kind: NoticeKind::Info,
                    text,
                });
            }
            state.achievements = Some(report);
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not check achievements: {e}"),
            });
        }
    }
    Vec::new()
}
