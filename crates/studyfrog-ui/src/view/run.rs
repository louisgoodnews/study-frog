//! The rehearsal screen: prompt and timer only, keyboard first. Space reveals, 1-4 rate, S skips,
//! P pauses, Esc stops. Shortcuts are off while a text field has the keyboard.
use crate::msg::MsgRehearsal;

use eframe::egui::{self, RichText};
use studyfrog_core::run::RunState;
use studyfrog_rehearsal::input::Action;

mod shortcuts;
use super::run_strip::top_strip;
use crate::msg::Msg;
use crate::run_update::is_over;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::run_card::{item_scroll, paused};
use shortcuts::shortcuts;

/// Pushes a rehearsal run action onto the output.
pub(super) fn act(out: &mut Vec<Msg>, action: Action) {
    out.push(Msg::Rehearsal(MsgRehearsal::RunAction(action)));
}

/// The live run, or its summary once it is over.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(run) = &state.rehearse.run else {
        return;
    };
    if is_over(run) && crate::exam_ui::is_exam(run) {
        crate::view::exam_result::draw(state, run, ui, out);
        return;
    }
    if is_over(run) {
        crate::view::summary::draw(state, run, ui, out);
        return;
    }
    shortcuts(run, ui, out);
    top_strip(state, run, ui, out);
    ui.add_space(14.0);
    egui::ScrollArea::vertical()
        .id_salt("rehearsal-card-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                // The card takes the whole width, so a long item has room (STORY-0195); its prose runs at most
                // about 1.4 reading measures (see `preview::RUN_PROSE_SHARE`).
                ui.set_max_width(ui.available_width());
                let p = palette_of(ui);
                let color = crate::item_look::run_color(run);
                let colors = crate::item_look::card_colors(&p, ui.visuals().dark_mode, color);
                kit::card_with(ui, colors, |ui| {
                    ui.set_width(ui.available_width());
                    crate::view::gradient_panel::band(ui);
                    if run.session.run.state == RunState::Paused {
                        paused(ui, out);
                        ui.add_space(8.0);
                        super::games::draw_bio_checkin(state, true, ui, out);
                    } else {
                        if crate::speech_choice::notice::needed(&state.app) {
                            crate::speech_choice::notice_view::draw(&state.lang, ui, out);
                            ui.add_space(6.0);
                        }
                        item_scroll(run, &state.lang, crate::speech_choice::ptt::ready(state), ui, out);
                    }
                });
                if run.show_comments {
                    ui.add_space(8.0);
                    super::run_comments::draw(state, run, ui, out);
                }
                ui.add_space(10.0);
                crate::view::run_slow::notice(state, run, ui, out);
                let exam = crate::exam_ui::is_exam(run);
                ui.label(
                    RichText::new(if exam {
                        crate::view::exam_card::EXAM_HINTS
                    } else {
                        HINTS
                    })
                    .color(palette_of(ui).text_weak)
                    .size(crate::typo::size(ui, crate::typo::Tier::Caption)),
                );
            });
        });
}

/// The keyboard shortcuts shown during a rehearsal run.
const HINTS: &str = "Space shows the answer  ·  1 2 3 4 rate  ·  E M D mark  ·  C comments  ·  Ctrl+E edit  ·  S skip  ·  P pause  ·  Esc stop";
