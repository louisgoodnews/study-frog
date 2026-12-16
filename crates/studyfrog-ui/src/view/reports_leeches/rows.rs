//! One card per leech or confused pair, with the buttons that open, pause, drill or compare its items.

use super::*;

/// One leech as a card: its title and reasons, its facts, and buttons to open, edit, pause or drill it.
pub(super) fn leech_row(r: &LeechRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::home_hero::card(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .link(&r.title)
                    .on_hover_text("Opens this item.")
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(r.uid)));
                }
                let why: Vec<&str> = r.leech.reasons.iter().map(|x| reason(*x)).collect();
                ui.label(format!("- {}", why.join("; ")));
            });
            ui.weak(facts(r));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(format!("Edit or split {}", r.title))
                    .on_hover_text("Opens this for editing, or splits it.")
                    .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(r.uid)));
                }
                if ui
                    .button(format!("Pause {}", r.title))
                    .on_hover_text("Pauses this.")
                    .clicked()
                {
                    out.push(Msg::Explorer(ExplorerMsg::Pause(r.uid)));
                }
                if ui
                    .button(format!("Drill {}", r.title))
                    .on_hover_text("Starts a drill on this item.")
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
                if ui.link(&p.a.1).on_hover_text("Opens this item.").clicked() {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(p.a.0)));
                }
                ui.label("and");
                if ui.link(&p.b.1).on_hover_text("Opens this item.").clicked() {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(p.b.0)));
                }
            });
            let mut why = vec![format!(
                "forgotten within a day of each other {} time(s)",
                x.co_lapses
            )];
            why.push(format!("{:.0} % shared words", x.similarity * 100.0));
            if x.shared_tags > 0 {
                why.push(format!("{} shared tag(s)", x.shared_tags));
            }
            if x.linked {
                why.push("linked".to_owned());
            }
            ui.weak(why.join(", "));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(format!("Drill {} and {} together", p.a.1, p.b.1))
                    .on_hover_text("Drills these two items together.")
                    .clicked()
                {
                    out.push(Msg::Explorer(ExplorerMsg::Drill(vec![p.a.0, p.b.0])));
                }
                let open = crate::contrast::ContrastMsg::Open(vec![p.a.0, p.b.0]);
                if ui
                    .button(format!("Compare {} and {} side by side", p.a.1, p.b.1))
                    .on_hover_text("Shows these two items next to each other.")
                    .clicked()
                {
                    out.push(crate::contrast::msg(open));
                }
            });
        });
    });
}
