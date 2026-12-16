//! The scope, filter and pair-count controls of Match mode, on one card above the round.

use eframe::egui::{self, ComboBox, RichText, Role, WidgetInfo};
use studyfrog_service::match_pairs::MatchFilter;

use crate::match_ui::{MatchMsg, MatchUiState};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::Palette;
use crate::view::home_hero;

/// The filters offered for ordering the pairs of a round, with their labels.
const FILTERS: [(MatchFilter, &str); 3] = [
    (MatchFilter::All, "All"),
    (MatchFilter::DueFirst, "Due first"),
    (MatchFilter::LeastFamiliar, "Least familiar"),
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
    let stacks: Vec<_> = state
        .vault
        .iter()
        .flat_map(|v| v.overview.stacks.iter())
        .collect();
    let scope_label = ms
        .stack_path
        .as_deref()
        .and_then(|folder| stacks.iter().find(|s| s.folder == folder))
        .map_or_else(|| "Entire vault".to_owned(), |s| s.title.clone());

    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Scope")
                    .size(crate::typo::size(ui, crate::typo::Tier::Label))
                    .color(p.text_weak),
            );
            let combo = ComboBox::from_id_salt("match-scope")
                .selected_text(scope_label)
                .width(180.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(ms.stack_path.is_none(), "Entire vault")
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
            combo
                .response
                .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Match scope"));

            ui.separator();
            for (filter, label) in FILTERS {
                if ui
                    .selectable_label(ms.filter == filter, label)
                    .on_hover_text("Orders which vault pairs are prioritized for Match rounds.")
                    .clicked()
                {
                    out.push(Msg::Match(MatchMsg::SetFilter(filter)));
                }
            }

            ui.separator();
            for count in PAIR_COUNTS {
                let label = format!("{count} pairs");
                if ui
                    .selectable_label(ms.pair_count == count, label)
                    .on_hover_text("Sets how many pairs are dealt into each round.")
                    .clicked()
                {
                    out.push(Msg::Match(MatchMsg::SetPairCount(count)));
                }
            }

            ui.separator();
            let avail = format!("{} available", ms.pool.len());
            ui.label(
                RichText::new(avail)
                    .size(crate::typo::size(ui, crate::typo::Tier::Label))
                    .color(p.text_weak),
            );
        });
    });
}
