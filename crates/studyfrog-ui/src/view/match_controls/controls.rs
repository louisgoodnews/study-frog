//! The scope, filter and pair-count controls of Match mode, on one card above the round.

use eframe::egui::{self, ComboBox, RichText, Role, WidgetInfo};
use studyfrog_service::match_pairs::MatchFilter;

use crate::match_ui::{MatchMsg, MatchUiState};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::Palette;
use crate::view::games::{lang_text as lt, lang_text_args as lta};
use crate::view::home_hero;

/// The filters offered for ordering the pairs of a round, with their key names.
const FILTERS: [(MatchFilter, &str); 3] = [
    (MatchFilter::All, "achievements-filter-all"),
    (MatchFilter::DueFirst, "setup-order-due"),
    (MatchFilter::LeastFamiliar, "games-match-filter-least"),
];

/// The pair counts that can be dealt into one round.
const PAIR_COUNTS: [usize; 3] = [4, 6, 8];

/// Scope, filter, and pair-count controls bar.
pub(in crate::view) fn draw_controls(
    state: &State,
    ms: &MatchUiState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    p: &Palette,
) {
    let lang = &state.lang;
    let stacks: Vec<_> = state
        .vault
        .iter()
        .flat_map(|v| v.overview.stacks.iter())
        .collect();
    let entire_vault = lt(lang, "games-match-entire-vault");
    let scope_label = ms
        .stack_path
        .as_deref()
        .and_then(|folder| stacks.iter().find(|s| s.folder == folder))
        .map_or_else(|| entire_vault.clone(), |s| s.title.clone());

    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(lt(lang, "games-match-scope"))
                    .size(crate::typo::size(ui, crate::typo::Tier::Label))
                    .color(p.text_weak),
            );
            let combo = ComboBox::from_id_salt("match-scope")
                .selected_text(scope_label)
                .width(180.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(ms.stack_path.is_none(), &entire_vault)
                        .clicked()
                    {
                        out.push(Msg::Match(MatchMsg::SetScope(None)));
                    }
                    for s in &stacks {
                        let count = s.cards + s.questions;
                        let text = format!("{} ({count})", s.title);
                        let active = ms.stack_path.as_deref() == Some(s.folder.as_str());
                        if ui.selectable_label(active, text).clicked() {
                            out.push(Msg::Match(MatchMsg::SetScope(Some(s.folder.clone()))));
                        }
                    }
                });
            let scope_aria = lt(lang, "games-match-scope-aria");
            combo
                .response
                .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, &scope_aria));

            ui.separator();
            let filter_hint = lt(lang, "games-match-filter-hint");
            for (filter, key) in FILTERS {
                if ui
                    .selectable_label(ms.filter == filter, lt(lang, key))
                    .on_hover_text(&filter_hint)
                    .clicked()
                {
                    out.push(Msg::Match(MatchMsg::SetFilter(filter)));
                }
            }

            ui.separator();
            let pairs_hint = lt(lang, "games-match-pairs-hint");
            for count in PAIR_COUNTS {
                let c = count.to_string();
                let label = lta(lang, "games-match-pairs-option", &[("count", &c)]);
                if ui
                    .selectable_label(ms.pair_count == count, label)
                    .on_hover_text(&pairs_hint)
                    .clicked()
                {
                    out.push(Msg::Match(MatchMsg::SetPairCount(count)));
                }
            }

            ui.separator();
            let avail_n = ms.pool.len().to_string();
            let avail = lta(lang, "games-match-available", &[("count", &avail_n)]);
            ui.label(
                RichText::new(avail)
                    .size(crate::typo::size(ui, crate::typo::Tier::Label))
                    .color(p.text_weak),
            );
        });
    });
}
