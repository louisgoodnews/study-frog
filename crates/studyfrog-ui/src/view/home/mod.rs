//! The home screen: what is due now, what is coming up, and what happened recently. The three columns
//! stretch to the window so nothing important hides below the fold and no part sits empty.
mod due;

use eframe::egui::{self, RichText};

use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{home_cards, home_hero, home_tour, library_pdfs};

use self::due::due_column;

/// Milliseconds in one day, the unit of the day arithmetic on this screen.
const DAY_MS: i64 = 86_400_000;
/// The shortest height of the three columns, in points, so a short window still shows a card.
const MIN_COLUMN_HEIGHT: f32 = 240.0;

/// The salutation for the hour of the day: morning from 5 to 11, afternoon from 12 to 17, evening otherwise.
fn greeting(hour: u8) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

/// Relative wording for a past moment: "today", "yesterday", or a count of days ago.
pub(super) fn ago(now_ms: i64, then_ms: i64) -> String {
    match (now_ms - then_ms).div_euclid(DAY_MS) {
        i64::MIN..=0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        n => format!("{n} days ago"),
    }
}

/// Wording for a due date that has passed: "due today", "1 day overdue", or a count of days overdue.
fn overdue(now_ms: i64, due_ms: i64) -> String {
    match (now_ms - due_ms).div_euclid(DAY_MS) {
        i64::MIN..=0 => "due today".to_owned(),
        1 => "1 day overdue".to_owned(),
        n => format!("{n} days overdue"),
    }
}

/// The whole page.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(vault) = &state.vault else { return };
    let Some(h) = &state.home else {
        ui.heading("Home");
        ui.label("Looking at what is ready…");
        return;
    };
    let viewport = ui.available_height();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let top = ui.cursor().top();
            ui.add_space(4.0);
            ui.label(
                RichText::new(greeting(h.hour))
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong(),
            );
            if crate::tutorial::offered(state) {
                home_tour::tour_card(state, ui, out);
            }
            let stacks = vault.overview.stacks.len();
            ui.label(RichText::new(format!("{stacks} stacks")).color(palette_of(ui).text_weak));
            ui.add_space(8.0);
            let items: usize = vault
                .overview
                .stacks
                .iter()
                .map(|s| s.notes + s.cards + s.questions)
                .sum();
            home_hero::draw(h, items, ui, out);
            ui.add_space(10.0);
            home_cards::attention_card(h, ui, out);
            ui.add_space(10.0);
            crate::view::diary::home_hint::draw(state, ui, out);
            ui.add_space(10.0);
            let fill = (viewport - (ui.cursor().top() - top) - 76.0).max(MIN_COLUMN_HEIGHT);
            ui.columns(3, |c| {
                due_column(h, fill, &mut c[0], out);
                home_cards::ahead_column(h, &state.planner.exam_plans, fill, &mut c[1], out);
                home_cards::recent_column(h, fill, &mut c[2], out);
            });
            ui.add_space(10.0);
            library_pdfs::recent_card(state, ui, out);
        });
}

/// A card that fills the column's height and wraps its text to the column's width.
pub(super) fn column_card(ui: &mut egui::Ui, fill: f32, add: impl FnOnce(&mut egui::Ui)) {
    let pad = crate::theme_space::rhythm_of(ui).card;
    let inner = (ui.available_width() - 2.0 * pad).max(40.0);
    home_hero::card(ui, |ui| {
        ui.set_min_size(egui::vec2(inner, fill));
        ui.set_max_width(inner);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        add(ui);
    });
}
