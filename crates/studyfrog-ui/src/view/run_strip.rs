//! The rehearsal screen's top strip: position, mode, timer, the progress bar and the buttons.

use eframe::egui::{self, RichText};
use studyfrog_core::run::{RunMode, RunState};
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::session::ItemPhase;

use crate::model::ui_language::LangState;
use crate::msg::Msg;
use crate::run_state::{RunView, engine_ms};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::help::{tr_lang, tr_lang_args, tr_lang_count};
use crate::view::kit;
use crate::view::run::act;

/// Position, mode, timer and the buttons, with the progress bar under them. The items are one wrapped row, so at
/// a narrow window the buttons move to a second line instead of drawing over the position and the timer.
pub(super) fn top_strip(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let s = &run.session;
    let lang = &state.lang;
    let weak = palette_of(ui).text_weak;
    let position = (s.cursor + 1).min(s.queue.len());
    ui.horizontal_wrapped(|ui| {
        let total = s.queue.len();
        let count = format!("{position} / {total}");
        let widest = crate::typo::figure_template(&format!("{total} / {total}"));
        let font = crate::typo::font(ui, crate::typo::Tier::Heading);
        let min = crate::typo::text_width(ui.ctx(), &widest, &font);
        ui.add_sized(
            [min, ui.spacing().interact_size.y],
            egui::Label::new(RichText::new(count).font(font).strong()),
        );
        let mode_key = match s.run.mode {
            RunMode::Answer => "ui-misc-run-mode-answer",
            RunMode::Exam => "ui-misc-run-mode-exam",
            RunMode::Flip => "ui-misc-run-mode-flip",
            RunMode::Match => "ui-misc-run-mode-match",
        };
        kit::pill(ui, &tr_lang(lang, mode_key), weak);
        if s.run.state == RunState::Running && s.phase != ItemPhase::NoItem {
            let now = engine_ms(state.now, run.started_time, s.last_t_ms);
            let on_item = now
                .saturating_sub(s.shown_at_ms)
                .saturating_sub(s.paused_in_item_ms);
            let secs = format!("{:.1}", f64::from(on_item) / 1000.0);
            let secs_text = tr_lang_args(lang, "ui-misc-run-secs", &[("secs", &secs)]);
            kit::figure_pill(ui, &secs_text, weak, "000.0 s");
        }
        if let Some(clock) = crate::run_clock::clock_of(state, run) {
            crate::view::run_timer::draw(&clock, ui);
        }
        strip_buttons(run, lang, ui, out);
    });
    let p = crate::run_progress::progress(s);
    kit::progress_with_text(
        ui,
        crate::run_progress::fraction(p),
        &crate::run_progress::text(p),
        &tr_lang(lang, "ui-misc-run-progress-a11y"),
    );
}

/// Comments, Edit, Pause and Stop, in that order from left to right.
fn strip_buttons(run: &RunView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let s = &run.session;
    let comment_count = studyfrog_rehearsal::session::current_item(s)
        .and_then(|uid| run.content.get(&uid))
        .map(|c| c.comments.len())
        .unwrap_or(0);
    let comments_label = tr_lang_count(lang, "ui-misc-run-comments", "count", comment_count);
    if ui
        .selectable_label(run.show_comments, comments_label)
        .on_hover_text(crate::view::tips::comments())
        .clicked()
    {
        out.push(Msg::RehearsalEdit(
            crate::rehearsal_edit::RehearsalEditMsg::ToggleComments,
        ));
    }
    if s.run.mode != RunMode::Exam
        && let Some(uid) = studyfrog_rehearsal::session::current_item(s)
        && ui
            .button(tr_lang(lang, "ui-misc-run-edit"))
            .on_hover_text(tr_lang(lang, "ui-misc-run-edit-hint"))
            .clicked()
    {
        out.push(Msg::RehearsalEdit(
            crate::rehearsal_edit::RehearsalEditMsg::Open(uid),
        ));
    }
    if s.run.state == RunState::Running
        && ui
            .button(tr_lang(lang, "ui-misc-run-pause"))
            .on_hover_text(tr_lang(lang, "ui-misc-run-pause-hint"))
            .clicked()
    {
        act(out, Action::Pause);
    }
    let stop_key = if s.run.mode == RunMode::Exam {
        "ui-misc-run-stop-exam"
    } else {
        "ui-misc-run-stop"
    };
    if ui
        .button(tr_lang(lang, stop_key))
        .on_hover_text(tr_lang(lang, "ui-misc-run-stop-hint"))
        .clicked()
    {
        act(out, Action::Abort);
    }
}
