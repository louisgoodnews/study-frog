//! The achievements screen: what is unlocked, and how far the rest is, grouped by what it measures or
//! by stack, with a filter for everything, the vault's own, or one stack. The headline is on the gradient panel
//! (EPIC-070, STORY-0229); the groups are redesign cards and the progress bars take the ring colours.

use eframe::egui::{self, RichText};
use studyfrog_md::rfc3339::format_rfc3339;
use studyfrog_service::achievements::Entry;

use crate::achievements::{AchievementsMsg, Filter, groups, stacks_of, visible};
use crate::msg::Msg;
use crate::state::State;
use crate::view::{gradient_panel, home_hero, kit, kit_card, redesign_parts};

/// The height of the headline panel, in points.
const HEADER_HEIGHT: f32 = 64.0;

/// Pushes an achievements filter message onto the output.
fn send(out: &mut Vec<Msg>, filter: Filter) {
    out.push(Msg::Achievements(AchievementsMsg::Filter(filter)));
}

/// The filter: all, the vault's own, and one pill per stack that has achievements.
fn filter_pills(state: &State, entries: &[Entry], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let current = &state.achievements_filter;
    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(*current == Filter::All, "All")
            .on_hover_text("Shows every achievement.")
            .clicked()
        {
            send(out, Filter::All);
        }
        if ui
            .selectable_label(*current == Filter::Global, "Vault-wide")
            .on_hover_text("Shows the achievements of the vault as a whole.")
            .clicked()
        {
            send(out, Filter::Global);
        }
        for (key, title) in stacks_of(entries) {
            let here = *current == Filter::Stack(key.to_owned());
            let tip = format!("Shows the achievements of {title}.");
            if ui
                .selectable_label(here, title)
                .on_hover_text(tip)
                .clicked()
            {
                send(out, Filter::Stack(key.to_owned()));
            }
        }
    });
}

/// Draws the row of an unlocked achievement with its title, unlock date and description.
fn unlocked_row(e: &Entry, ui: &mut egui::Ui) {
    let when = e
        .unlocked
        .and_then(format_rfc3339)
        .map_or_else(String::new, |t| t[..10].to_owned());
    ui.label(RichText::new(format!("{} - unlocked {when}", e.title)).strong());
    ui.weak(&e.description);
}

/// Draws the row of a locked achievement with its title, description and a progress bar toward its threshold.
fn open_row(e: &Entry, ui: &mut egui::Ui) {
    ui.label(RichText::new(&e.title).strong());
    ui.weak(&e.description);
    let share = e.value.min(e.threshold) * 1000 / e.threshold.max(1);
    let fraction = f32::from(u16::try_from(share).unwrap_or(1000)) / 1000.0;
    redesign_parts::progress(ui, fraction, &format!("{} / {}", e.value, e.threshold));
}

/// Draws a card for a group of achievements with a caption counting the unlocked ones, and a row for each.
fn group_card(label: &str, list: &[&Entry], ui: &mut egui::Ui) {
    let done = list.iter().filter(|e| e.unlocked.is_some()).count();
    kit::caption(ui, &format!("{label} ({done} / {} unlocked)", list.len()));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for (i, e) in list.iter().enumerate() {
            if i > 0 {
                ui.add_space(8.0);
            }
            if e.unlocked.is_some() {
                unlocked_row(e, ui);
            } else {
                open_row(e, ui);
            }
        }
    });
    ui.add_space(12.0);
}

/// The scroll content: the unlock reveal, the companion and the groups, across the whole row (TASK-0329).
fn content(state: &State, entries: &[Entry], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
        super::games::draw_unlock_reveal(state, ui, out);
        super::games::draw_companion_card(state, ui, out);
        let shown = visible(entries, &state.achievements_filter);
        if shown.is_empty() {
            ui.weak("No achievements match this filter.");
        }
        for (label, list) in groups(&shown) {
            group_card(&label, &list, ui);
        }
    });
}

/// The screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    studyfrog_logging::debug!("achievements shown");
    let _timer = studyfrog_debugging::timed("ui", "achievements draw");
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new("Achievements")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
    ui.add_space(4.0);
    let Some(report) = &state.achievements else {
        ui.label("Checking achievements…");
        return;
    };
    if let Some(e) = &report.rules_error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    filter_pills(state, &report.entries, ui, out);
    ui.add_space(8.0);
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            content(state, &report.entries, ui, out);
        });
    });
}
