//! One card per leech or confused pair, with the buttons that open, pause, drill or compare its items.

use super::*;
use crate::view::reports::i18n::{ui_text, ui_text_args};

/// One leech as a card: its title and reasons, its facts, and buttons to open, edit, pause or drill it.
pub(super) fn leech_row(r: &LeechRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::home_hero::card(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .link(&r.title)
                    .on_hover_text(ui_text("reports-open-item-hint"))
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(r.uid)));
                }
                let why: Vec<String> = r.leech.reasons.iter().map(|x| reason(*x)).collect();
                ui.label(ui_text_args(
                    "reports-leech-why",
                    &[("reasons", &why.join("; "))],
                ));
            });
            ui.weak(facts(r));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(ui_text_args("reports-leech-edit", &[("title", &r.title)]))
                    .on_hover_text(ui_text("reports-leech-edit-hint"))
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(r.uid)));
                }
                if ui
                    .button(ui_text_args("reports-leech-pause", &[("title", &r.title)]))
                    .on_hover_text(ui_text("reports-leech-pause-hint"))
                    .clicked()
                {
                    out.push(Msg::Explorer(ExplorerMsg::Pause(r.uid)));
                }
                if ui
                    .button(ui_text_args("reports-leech-drill", &[("title", &r.title)]))
                    .on_hover_text(ui_text("reports-leech-drill-hint"))
                    .clicked()
                {
                    out.push(Msg::Explorer(ExplorerMsg::Drill(vec![r.uid])));
                }
            });
        });
    });
}

/// One pair that gets confused as a card: both titles, why they were paired, and buttons to drill or compare them.
pub(super) fn pair_row(p: &PairRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let x = &p.pair;
    crate::view::home_hero::card(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let open_hint = ui_text("reports-open-item-hint");
                if ui.link(&p.a.1).on_hover_text(&open_hint).clicked() {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(p.a.0)));
                }
                ui.label(ui_text("reports-pairs-and"));
                if ui.link(&p.b.1).on_hover_text(open_hint).clicked() {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(p.b.0)));
                }
            });
            let co_lapses = x.co_lapses.to_string();
            let pct = format!("{:.0}", x.similarity * 100.0);
            let mut why = vec![
                ui_text_args("reports-pairs-colapses", &[("count", &co_lapses)]),
                ui_text_args("reports-pairs-similarity", &[("percent", &pct)]),
            ];
            if x.shared_tags > 0 {
                let tags = x.shared_tags.to_string();
                why.push(ui_text_args("reports-pairs-tags", &[("count", &tags)]));
            }
            if x.linked {
                why.push(ui_text("reports-pairs-linked"));
            }
            ui.weak(why.join(", "));
            ui.horizontal_wrapped(|ui| {
                let pair = [("a", p.a.1.as_str()), ("b", p.b.1.as_str())];
                if ui
                    .button(ui_text_args("reports-pairs-drill", &pair))
                    .on_hover_text(ui_text("reports-pairs-drill-hint"))
                    .clicked()
                {
                    out.push(Msg::Explorer(ExplorerMsg::Drill(vec![p.a.0, p.b.0])));
                }
                let open = crate::contrast::ContrastMsg::Open(vec![p.a.0, p.b.0]);
                if ui
                    .button(ui_text_args("reports-pairs-compare", &pair))
                    .on_hover_text(ui_text("reports-pairs-compare-hint"))
                    .clicked()
                {
                    out.push(crate::contrast::msg(open));
                }
            });
        });
    });
}
