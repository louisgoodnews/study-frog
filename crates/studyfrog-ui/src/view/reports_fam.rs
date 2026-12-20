//! The familiarity report: the spread of values, and per stack and per subject the roll-up with its least familiar items.
use crate::msg::MsgBrowse;

use eframe::egui;
use studyfrog_service::fam_report::{FamGroup, FamReport};

use crate::msg::Msg;
use crate::state::State;

/// Draws the familiarity spread as bars for each ten-percent band, with a note about items that have no history.
fn spread(r: &FamReport, ui: &mut egui::Ui) {
    let top = r.spread.iter().copied().max().unwrap_or(0).max(1) as f32;
    crate::view::kit::section(ui, "How well you know your items");
    let rows: Vec<crate::view::kit::BarRow> = r
        .spread
        .iter()
        .enumerate()
        .map(|(i, n)| crate::view::kit::BarRow {
            label: format!("{}-{} %", i * 10, if i == 9 { 100 } else { i * 10 + 9 }),
            fraction: *n as f32 / top,
            text: format!("{n} item(s)"),
            color: None,
        })
        .collect();
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::view::kit::bar_rows(ui, "fam-spread", &rows);
    });
    if r.unscored > 0 {
        ui.weak(format!("{} item(s) have no history yet.", r.unscored));
    }
}

/// Draws a titled section with a card for each non-empty group, listing its familiarity and its least familiar items.
fn groups(title: &str, list: &[FamGroup], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(8.0);
    crate::view::kit::section(ui, title);
    let non_empty: Vec<&FamGroup> = list.iter().filter(|g| g.items > 0).collect();
    if non_empty.is_empty() {
        return;
    }
    for g in non_empty {
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let value = g
                .percent
                .map_or("no history".to_owned(), |p| format!("{p} %"));
            ui.label(
                egui::RichText::new(format!("{}: {value} ({} item(s))", g.name, g.items)).strong(),
            );
            for row in &g.least {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .link(&row.title)
                        .on_hover_text("Opens this item.")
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
    let Some(b) = &state.reports else {
        ui.label("Computing the reports…");
        return;
    };
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            spread(&b.familiarity, ui);
            ui.add_space(16.0);
            groups("By stack", &b.familiarity.stacks, ui, out);
            ui.add_space(16.0);
            groups("By subject", &b.familiarity.subjects, ui, out);
            ui.add_space(16.0);
            crate::view::reports::hint_items(&b.hints, &state.lang, ui);
        });
    });
}
