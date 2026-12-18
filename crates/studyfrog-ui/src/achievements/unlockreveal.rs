use super::*;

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
pub fn update(state: &mut State, msg: AchievementsMsg) -> Vec<Effect> {
    apply(state, msg)
}

/// Applies an achievements message to the state and returns its effects.
pub(in super::super) fn apply(state: &mut State, msg: AchievementsMsg) -> Vec<Effect> {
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
