//! The home screen: what is due now, what is coming up, and what happened recently. The three columns
//! stretch to the window so nothing important hides below the fold and no part sits empty.
mod due;

use eframe::egui::{self, RichText};

use crate::model::ui_language::{LangState, label, label_args};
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
fn greeting(lang: &LangState, hour: u8) -> String {
    let key = match hour {
        5..=11 => "ui-settings-home-greeting-morning",
        12..=17 => "ui-settings-home-greeting-afternoon",
        _ => "ui-settings-home-greeting-evening",
    };
    label(lang, key).into_owned()
}

/// Relative wording for a past moment: "today", "yesterday", or a count of days ago.
pub(super) fn ago(lang: &LangState, now_ms: i64, then_ms: i64) -> String {
    match (now_ms - then_ms).div_euclid(DAY_MS) {
        i64::MIN..=0 => label(lang, "ui-settings-home-ago-today").into_owned(),
        1 => label(lang, "ui-settings-home-ago-yesterday").into_owned(),
        n => label_args(
            lang,
            "ui-settings-home-ago-days",
            &[("days", &n.to_string())],
        ),
    }
}

/// Formats one recent rehearsal run row using the catalogue.
pub(super) fn run_line(lang: &LangState, now_ms: i64, r: &studyfrog_store::home::RunRow) -> String {
    let how_key = if r.state == "finished" {
        "ui-settings-home-run-finished"
    } else {
        "ui-settings-home-run-stopped"
    };
    let mode_key = if r.mode == "answer" {
        "ui-settings-home-run-typed"
    } else {
        "ui-settings-home-run-flip"
    };
    let (how, mode) = (label(lang, how_key), label(lang, mode_key));
    let (when, rated, skipped) = (
        ago(lang, now_ms, r.started_ms),
        r.rated.to_string(),
        r.skipped.to_string(),
    );
    let pairs = [
        ("ago", when.as_str()),
        ("rated", &rated),
        ("skipped", &skipped),
        ("how", &how),
        ("mode", &mode),
    ];
    label_args(lang, "ui-settings-home-run-row", &pairs)
}

/// Wording for a due date that has passed: "due today", "1 day overdue", or a count of days overdue.
fn overdue(lang: &LangState, now_ms: i64, due_ms: i64) -> String {
    match (now_ms - due_ms).div_euclid(DAY_MS) {
        i64::MIN..=0 => label(lang, "ui-settings-home-overdue-today").into_owned(),
        1 => label(lang, "ui-settings-home-overdue-one").into_owned(),
        n => label_args(
            lang,
            "ui-settings-home-overdue-days",
            &[("days", &n.to_string())],
        ),
    }
}

/// The whole page.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(vault) = &state.vault else { return };
    let lang = &state.lang;
    let Some(h) = &state.home else {
        ui.heading(label(lang, "ui-settings-home-title"));
        ui.label(label(lang, "ui-settings-home-loading"));
        return;
    };
    let viewport = ui.available_height();
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let top = ui.cursor().top();
            ui.add_space(4.0);
            ui.label(
                RichText::new(greeting(lang, h.hour))
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong(),
            );
            if crate::tutorial::offered(state) {
                home_tour::tour_card(state, ui, out);
            }
            let stacks = vault.overview.stacks.len().to_string();
            let stacks_text =
                label_args(lang, "ui-settings-home-stacks-count", &[("count", &stacks)]);
            ui.label(RichText::new(stacks_text).color(palette_of(ui).text_weak));
            ui.add_space(8.0);
            let items: usize = vault
                .overview
                .stacks
                .iter()
                .map(|s| s.notes + s.cards + s.questions)
                .sum();
            home_hero::draw(h, lang, items, ui, out);
            ui.add_space(10.0);
            home_cards::attention_card(h, lang, ui, out);
            ui.add_space(10.0);
            crate::view::diary::home_hint::draw(state, ui, out);
            ui.add_space(10.0);
            let fill = (viewport - (ui.cursor().top() - top) - 76.0).max(MIN_COLUMN_HEIGHT);
            ui.columns(3, |c| {
                due_column(h, lang, fill, &mut c[0], out);
                home_cards::ahead_column(h, lang, &state.planner.exam_plans, fill, &mut c[1], out);
                home_cards::recent_column(h, lang, fill, &mut c[2], out);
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
