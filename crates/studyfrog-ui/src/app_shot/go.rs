//! Goes to the screen named by `--screen` and sets up the data it shows, through the same messages the app uses.

use crate::model::{Model, apply};
use crate::msg::{Msg, MsgBrowse, MsgVault};
use crate::state::Screen;

use super::screen::screen_named;

/// Goes to the screen `name` and sets up what it shows; returns the effects that load it.
pub(in crate::app_shot) fn go(model: &mut Model, name: &str) -> Vec<crate::effect::Effect> {
    if name == "run-long" {
        return super::recall::mock::long_run(model);
    }
    if name == "studio-code" {
        super::recall::mock::studio_code_demo(model);
        return Vec::new();
    }
    if name == "script-jobs" {
        super::recall::mock::script_jobs_demo(model);
        return Vec::new();
    }
    if name == "learn-editor" {
        super::recall::mock::learn_editor_demo(model);
        return Vec::new();
    }
    if let Some(fx) = super::recall::memory_setup(model, name) {
        return fx;
    }
    if let Some(which) = name.strip_prefix("memory:") {
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
        model.state.browser.selection = crate::state::Selection::Stack(which.to_owned());
        fx.extend(apply(
            model,
            Msg::Memory(crate::setup::memory::MemoryMsg::Start),
        ));
        return fx;
    }
    if let Some(fx) = super::recall::setup(model, name) {
        return fx;
    }
    if let Some(fx) = super::pdf::setup(model, name) {
        return fx;
    }
    if let Some(fx) = super::pdf::ink_setup(model, name) {
        return fx;
    }
    if let Some(word) = name.strip_prefix("prompts:") {
        use studyfrog_service::prompts_meta::{CATEGORIES, category_name};
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Prompts)));
        let c = CATEGORIES
            .iter()
            .copied()
            .find(|c| category_name(*c).eq_ignore_ascii_case(word));
        let m = crate::prompts_ui::PromptsMsg::Category(c);
        fx.extend(apply(model, Msg::Prompts(m)));
        return fx;
    }
    if let Some(which) = name.strip_prefix("achievements:") {
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Achievements)));
        let stacks = model
            .state
            .vault
            .as_ref()
            .map(|v| v.overview.stacks.clone());
        let uid = stacks
            .unwrap_or_default()
            .into_iter()
            .find(|s| s.folder == which);
        let filter = uid.map_or(crate::achievements::Filter::Global, |s| {
            crate::achievements::Filter::Stack(studyfrog_md::ulid::format_ulid(s.uid))
        });
        let m = crate::achievements::AchievementsMsg::Filter(filter);
        fx.extend(apply(model, Msg::Achievements(m)));
        return fx;
    }
    if let Some(stack) = name.strip_prefix("canvas:") {
        return super::canvas::setup(model, stack);
    }
    if let Some(fx) = super::stack_menu::go(model, name) {
        return fx;
    }
    if let Some(uid) = name
        .strip_prefix("item:")
        .and_then(studyfrog_md::ulid::parse_ulid)
    {
        return apply(model, Msg::Browse(MsgBrowse::OpenItem(uid)));
    }
    if let Some(tab) = name
        .strip_prefix("reports:")
        .and_then(crate::explorer_ui::tab_named)
    {
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Reports)));
        fx.extend(apply(
            model,
            Msg::Explorer(crate::explorer_ui::ExplorerMsg::Tab(tab)),
        ));
        return fx;
    }
    if name.starts_with("exam") {
        return super::exam::setup(model);
    }
    if name == "create" {
        return apply(model, Msg::Modal(crate::modal_types::ModalMsg::OpenCreate));
    }
    if name == "homework-new" {
        // The homework screen with its create dialog open.
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Homework)));
        fx.extend(apply(
            model,
            Msg::Homework(crate::homework_msg::HomeworkMsg::New),
        ));
        return fx;
    }
    if name == "wizard" {
        // The first-run setup wizard, opened as Settings opens it ("Run the setup again").
        return apply(
            model,
            Msg::Wizard(crate::view::wizard::types::WizardMsg::Start),
        );
    }
    screen_named(name).map_or_else(Vec::new, |s| {
        apply(model, Msg::Vault(MsgVault::Navigate(s)))
    })
}
