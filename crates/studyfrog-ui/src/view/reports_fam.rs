//! The familiarity report: the spread of values, and per stack and per subject the roll-up with its least familiar items.
use crate::msg::MsgBrowse;

use eframe::egui;
use studyfrog_service::fam_report::{FamGroup, FamReport};

use crate::model::ui_language::LangState;
use crate::msg::Msg;
use crate::state::State;
use crate::view::reports::i18n::{set_lang, text, text_args};

/// Draws the familiarity spread as bars for each ten-percent band, with a note about items that have no history.
fn spread(r: &FamReport, lang: &LangState, ui: &mut egui::Ui) {
    let top = r.spread.iter().copied().max().unwrap_or(0).max(1) as f32;
    crate::view::kit::section(ui, &text(lang, "reports-fam-spread-heading"));
    let rows: Vec<crate::view::kit::BarRow> = r
        .spread
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let count = n.to_string();
            crate::view::kit::BarRow {
                label: format!("{}-{} %", i * 10, if i == 9 { 100 } else { i * 10 + 9 }),
                fraction: *n as f32 / top,
                text: text_args(lang, "reports-fam-item-count", &[("n", &count)]),
                color: None,
            }
        })
        .collect();
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::view::kit::bar_rows(ui, "fam-spread", &rows);
    });
    if r.unscored > 0 {
        let count = r.unscored.to_string();
        ui.weak(text_args(lang, "reports-fam-unscored", &[("n", &count)]));
    }
}

/// Draws a titled section with a card for each non-empty group, listing its familiarity and its least familiar items.
fn groups(title: &str, list: &[FamGroup], lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(8.0);
    crate::view::kit::section(ui, title);
    let non_empty: Vec<&FamGroup> = list.iter().filter(|g| g.items > 0).collect();
    if non_empty.is_empty() {
        return;
    }
    for g in non_empty {
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let value = g.percent.map_or_else(
                || text(lang, "reports-fam-no-history").into_owned(),
                |p| format!("{p} %"),
            );
            let items = g.items.to_string();
            ui.label(
                egui::RichText::new(text_args(
                    lang,
                    "reports-fam-group-line",
                    &[("name", &g.name), ("value", &value), ("items", &items)],
                ))
                .strong(),
            );
            for row in &g.least {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .link(&row.title)
                        .on_hover_text(text(lang, "reports-open-item-hint"))
                        .clicked()
                    {
                        out.push(Msg::Browse(MsgBrowse::OpenItem(row.uid)));
                    }
                    ui.weak(format!("{} % - {}", row.percent, row.drivers));
                });
            }
        });
        ui.add_space(6.0);
    }
}

/// The tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    set_lang(lang);
    let Some(b) = &state.reports else {
        ui.label(text(lang, "reports-computing"));
        return;
    };
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            spread(&b.familiarity, lang, ui);
            ui.add_space(16.0);
            groups(
                &text(lang, "reports-fam-by-stack"),
                &b.familiarity.stacks,
                lang,
                ui,
                out,
            );
            ui.add_space(16.0);
            groups(
                &text(lang, "reports-exp-by-subject"),
                &b.familiarity.subjects,
                lang,
                ui,
                out,
            );
            ui.add_space(16.0);
            crate::view::reports::hint_items(&b.hints, lang, ui);
        });
    });
}
