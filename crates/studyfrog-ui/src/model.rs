//! The model the app owns: state plus the frame bookkeeping, and the frame function that ties the
//! views to `update`. No threads here, so tests can drive it frame by frame.
pub mod native_names;
pub mod ui_language;

use crate::msg::MsgVault;

use std::time::Duration;

use eframe::egui;

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;
use crate::update::update;
use crate::view;

/// How often the vault is checked for changes, in seconds of egui time.
pub const TICK_SECONDS: f64 = 1.0;

/// State plus the time of the last tick.
#[derive(Debug, Default)]
pub struct Model {
    /// The UI state.
    pub state: State,
    /// egui time of the last `Tick`.
    pub last_tick: f64,
    /// The window as last seen and since when, to save it once it has settled.
    pub window_seen: Option<(studyfrog_core::appearance::WindowState, f64)>,
}

/// Run one message through `update`; returns the effects it asks for.
pub fn apply(model: &mut Model, msg: Msg) -> Vec<Effect> {
    let (state, effects) = update(std::mem::take(&mut model.state), msg);
    model.state = state;
    effects
}

/// Draw one frame: collect the user's messages from the views, add a tick when one is due, and
/// apply everything. Returns the effects to execute.
pub fn frame(model: &mut Model, ui: &mut egui::Ui) -> Vec<Effect> {
    let now = ui.input(|i| i.time);
    crate::fonts::ensure(ui.ctx());
    crate::theme_apply::sync(ui.ctx(), &model.state.app.appearance);
    ui_language::sync(&mut model.state.lang, model.state.app.language.as_deref());
    let active_tag = studyfrog_i18n::requested_tag(
        model
            .state
            .app
            .language
            .as_deref()
            .unwrap_or(studyfrog_i18n::AUTO),
        model.state.lang.os_locale.as_deref(),
    );
    if crate::fonts::is_cjk_tag(&active_tag) {
        crate::fonts::ensure_cjk(ui.ctx());
    }
    model.state.now = now;
    model.state.wall_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    let mut msgs = view::draw(&model.state, ui);
    msgs.extend(crate::view::search_focus::end_of_frame(
        ui.ctx(),
        &model.state,
    ));
    if ui.input(|i| !i.events.is_empty() || i.pointer.is_moving() || i.pointer.any_down()) {
        msgs.push(Msg::Vault(MsgVault::Activity));
    }
    let window = crate::window_watch::watch(
        &mut model.window_seen,
        ui.ctx(),
        now,
        &model.state.app.appearance,
    );
    msgs.extend(window.map(Msg::Appearance));
    if now - model.last_tick >= TICK_SECONDS {
        model.last_tick = now;
        msgs.push(Msg::Vault(MsgVault::Tick));
    }
    ui.ctx()
        .request_repaint_after(Duration::from_secs_f64(TICK_SECONDS));
    msgs.into_iter().flat_map(|m| apply(model, m)).collect()
}
