//! The contrastive drill window (STORY-0111): the prompts side by side with the shuffled answers to match,
//! then both full items side by side with the words that set each apart, and the distinction to keep.
mod rest;
pub use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_service::contrast::ContrastTarget;

use crate::contrast::{Contrast, ContrastMsg, msg, own_words, right};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

/// The answer letters shown in the contrast drill, in order.
const LETTERS: [&str; 4] = ["A", "B", "C", "D"];

/// Draws the prompt of one contrast item with the choice of its matching distinction.
fn match_column(c: &Contrast, i: usize, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let item = &c.items[i];
    ui.label(
        RichText::new(&item.prompt)
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    ui.horizontal_wrapped(|ui| {
        ui.weak("Its answer:");
        for (k, letter) in LETTERS.iter().enumerate().take(c.order.len()) {
            let r = ui.selectable_label(c.picks[i] == Some(k), *letter);
            let name = format!("Answer {letter} for {}", item.prompt);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
            if r.clicked() {
                out.push(msg(ContrastMsg::Pick(i, k)));
            }
        }
    });
    if c.checked {
        let ok = right(c)[i];
        let p = palette_of(ui);
        let (word, color) = if ok {
            ("Right", p.success)
        } else {
            ("Not this one", p.danger)
        };
        ui.label(RichText::new(word).color(color).strong());
    }
}

/// Draws the answers of the contrast drill in their shuffled order, each with its letter.
fn answers(c: &Contrast, ui: &mut egui::Ui) {
    for (k, item) in c.order.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{}:", LETTERS[k])).strong());
            ui.label(&c.items[*item].answer);
        });
    }
}

/// Draws the reveal of one contrast item with the other items it is contrasted with.
fn reveal_column(c: &Contrast, i: usize, ui: &mut egui::Ui) {
    let item = &c.items[i];
    let others: Vec<&str> = c
        .items
        .iter()
        .enumerate()
        .filter(|(j, _)| *j != i)
        .map(|(_, x)| x.answer.as_str())
        .collect();
    ui.label(RichText::new(&item.title).strong());
    ui.weak(&item.prompt);
    ui.label(&item.answer);
    let own = own_words(&item.answer, &others);
    if !own.is_empty() {
        ui.label(
            RichText::new(format!("Only here: {}", own.join(", "))).color(palette_of(ui).accent),
        );
    }
}
