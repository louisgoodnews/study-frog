//! The filter tabs of the achievements screen: All, the vault's own (Vault-wide) and one tab per stack, with a line
//! under them that says what each one shows (STORY-0319, DEC-0067). Every word comes from the catalogue.

use eframe::egui;
use studyfrog_service::achievements::Entry;

use crate::achievements::{AchievementsMsg, Filter, stacks_of};
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;

/// Pushes an achievements filter message onto the output.
fn send(out: &mut Vec<Msg>, filter: Filter) {
    out.push(Msg::Achievements(AchievementsMsg::Filter(filter)));
}

/// The filter tabs: all, the vault's own, and one per stack that has achievements, under a line that explains them.
pub(super) fn filter_tabs(state: &State, entries: &[Entry], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let current = &state.achievements_filter;
    let lang = &state.lang;
    ui.weak(label(lang, "achievements-filter-explain").into_owned());
    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(*current == Filter::All, label(lang, "achievements-filter-all").into_owned())
            .on_hover_text(label(lang, "achievements-filter-all-hint").into_owned())
            .clicked()
        {
            send(out, Filter::All);
        }
        if ui
            .selectable_label(*current == Filter::Global, label(lang, "achievements-filter-vault").into_owned())
            .on_hover_text(label(lang, "achievements-filter-vault-hint").into_owned())
            .clicked()
        {
            send(out, Filter::Global);
        }
        for (key, title) in stacks_of(entries) {
            let here = *current == Filter::Stack(key.to_owned());
            let tip = label_args(lang, "achievements-filter-stack-hint", &[("stack", title)]);
            if ui.selectable_label(here, title).on_hover_text(tip).clicked() {
                send(out, Filter::Stack(key.to_owned()));
            }
        }
    });
}
