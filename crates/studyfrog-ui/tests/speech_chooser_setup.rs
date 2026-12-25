#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Opening the setup wizard from Settings > Answers when no speech model is installed (STORY-0320).

mod common;

use common::scroll::wheel_down;
use common::views::{App, open_model};
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_config::wizard::{self as flow, Step};
use studyfrog_ui::effect::{Effect, EffectAssistant};
use studyfrog_ui::model::frame;
use studyfrog_ui::state::Screen;

/// Clicking `"Open setup for speech downloads…"` on Settings > Answers opens the wizard at `Step::Minilm`
/// and emits exactly one `WizardEffect::Probe`.
#[test]
fn open_setup_button_on_settings_answers_opens_minilm_without_duplicate_probe() {
    let mut m = open_model();
    m.state.screen = Screen::Settings;
    m.state.app.settings_tab = Some("answers".into());
    m.state.wizard.speech_present.clear();
    m.state.wizard.open = false;

    let mut h: Harness<'static, App> = Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(1000.0, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    h.run();
    wheel_down(&mut h, -500.0);
    h.state_mut().1.clear();

    h.get_by_label("Open setup for speech downloads…").click();
    h.run();

    let (model, effects) = h.state();
    assert!(model.state.wizard.open);
    assert_eq!(
        model.state.wizard.flow.as_ref().map(flow::current),
        Some(Step::Minilm)
    );
    let probes = effects
        .iter()
        .filter(|e| matches!(e, Effect::Wizard(_)) && format!("{e:?}") == "Wizard(Probe)")
        .count();
    assert_eq!(probes, 1, "expected exactly one Probe effect: {effects:?}");
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Assistant(EffectAssistant::LoadAgent))),
        "expected LoadAgent effect: {effects:?}"
    );
}
