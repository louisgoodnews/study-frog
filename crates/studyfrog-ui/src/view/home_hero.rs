//! The Home headline and statistic ring in the redesign style (EPIC-070, STORY-0214). The same figures and the same
//! actions as before; only the drawing changes.

mod ring;
mod width;

use eframe::egui::{self, RichText, Stroke};
use studyfrog_service::home::HomeSummary;

use crate::home_ui::HomeMsg;
use crate::model::ui_language::{LangState, label, label_args, label_count_args};
use crate::msg::{Msg, MsgVault};
use crate::state::Screen;
use crate::theme::palette_of;
use crate::theme::style::{CARD_RADIUS, style_of};
use crate::theme_space::rhythm_of;
use crate::view::kit_card::{filling_frame, spanning_frame};
use crate::view::{gradient_panel, kit};
use ring::ring_card;
pub(super) use width::{measured, prose};

/// The height of the home headline panel, in points.
const HEADLINE_HEIGHT: f32 = 220.0;

/// A card in the redesign style: the surface fill, the outline and the card radius.
pub(super) fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    card_frame(ui).show(ui, add);
}

/// The same card, as tall as the space left in its column (TASK-0326): a panel that fills the window's height.
pub(super) fn card_filling(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    filling_frame(ui, card_frame(ui), add);
}

/// The same card, as wide as the row it is drawn in (TASK-0331): a panel that spans the window's width.
pub(super) fn card_spanning(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    spanning_frame(ui, card_frame(ui), add);
}

/// The frame of a redesign card: the surface fill, the outline, the card radius and the card padding.
fn card_frame(ui: &egui::Ui) -> egui::Frame {
    let s = style_of(&palette_of(ui));
    egui::Frame::new()
        .fill(s.card)
        .stroke(Stroke::new(1.0, s.card_edge))
        .corner_radius(CARD_RADIUS)
        .inner_margin(rhythm_of(ui).card.round() as i8)
}

/// The headline (left) and the statistic ring (right), sharing one row.
pub(super) fn draw(
    h: &HomeSummary,
    lang: &LangState,
    items: usize,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let total = ui.available_width();
    let gap = 12.0;
    let left = (total * 0.64 - gap / 2.0).max(200.0);
    let right = (total - left - gap).max(160.0);
    ui.vertical(|ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.vertical(|ui| {
                ui.set_width(left);
                headline(h, lang, ui, out);
            });
            ui.vertical(|ui| {
                ui.set_width(right);
                ring_card(h, lang, right, ui);
            });
        });
        ui.add_space(gap);
        figures_card(h, lang, items, total, ui);
    });
}

/// Draws the home headline panel with the next due item, how many items are ready today, and its action.
fn headline(h: &HomeSummary, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let l = |k| label(lang, k);
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| {
        let c = s.gradient_text;
        ui.label(
            RichText::new(l("ui-settings-home-up-next"))
                .small()
                .color(c),
        );
        let none_due = l("ui-settings-home-nothing-due");
        let title = h.due_items.first().map_or(none_due.as_ref(), |i| &i.title);
        let tier = crate::typo::size(ui, crate::typo::Tier::Heading);
        ui.label(RichText::new(title).size(tier).strong().color(c));
        let cnt = h.ready_today.to_string();
        let ready = label_args(lang, "ui-settings-home-items-ready", &[("count", &cnt)]);
        ui.label(RichText::new(ready).color(c));
        ui.add_space(10.0);
        headline_action(h.ready_today > 0, lang, (c, s.gradient[0]), ui, out);
    });
}

/// The one action of the headline, in the same words and with the same messages as before.
fn headline_action(
    has_ready: bool,
    lang: &LangState,
    colors: (egui::Color32, egui::Color32),
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let (fill, text) = colors;
    let (lk, hk, target) = if has_ready {
        (
            "ui-settings-home-start-today",
            "ui-settings-home-start-today-hint",
            Msg::Home(HomeMsg::StartToday),
        )
    } else {
        (
            "ui-settings-home-practice-other",
            "ui-settings-home-practice-other-hint",
            Msg::Vault(MsgVault::Navigate(Screen::Rehearse)),
        )
    };
    let btn = egui::Button::new(RichText::new(label(lang, lk)).color(text))
        .fill(fill)
        .min_size(egui::vec2(0.0, crate::theme::MIN_TARGET));
    if ui.add(btn).on_hover_text(label(lang, hk)).clicked() {
        out.push(target);
    }
}

/// The three figures that are not the ring, in one row.
fn figures_card(h: &HomeSummary, lang: &LangState, items: usize, width: f32, ui: &mut egui::Ui) {
    let l = |k| label(lang, k);
    let ready = h.ready_today.to_string();
    let items_s = items.to_string();
    let days = h.streak_days as usize;
    let streak = label_count_args(lang, "ui-settings-home-streak-days", "n", days, &[]);
    card(ui, |ui| {
        ui.set_width(width - 2.0 * rhythm_of(ui).card);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 40.0;
            kit::stat(ui, &ready, &l("ui-settings-home-stat-ready"));
            kit::stat(ui, &streak, &l("ui-settings-home-stat-streak"));
            kit::stat(ui, &items_s, &l("ui-settings-home-stat-vault-items"));
        });
    });
}
