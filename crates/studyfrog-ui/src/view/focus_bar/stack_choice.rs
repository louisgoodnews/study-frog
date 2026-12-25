use super::*;
use crate::view::help::{tr_lang, tr_lang_args};

/// Draws the drop-down that links the focus block to a stack, or to none.
pub(in super::super) fn stack_choice(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(v) = &state.vault else { return };
    let lang = &state.lang;
    let chosen = state.recall.focus.stack.as_deref();
    let no_stack = tr_lang(lang, "ui-misc-focus-no-stack");
    let shown = chosen
        .and_then(|s| stack_title(state, s))
        .unwrap_or(&no_stack);
    egui::ComboBox::from_label(tr_lang(lang, "ui-misc-focus-stack"))
        .selected_text(shown)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(chosen.is_none(), no_stack.as_ref())
                .clicked()
            {
                out.push(msg(FocusMsg::Stack(None)));
            }
            for s in &v.overview.stacks {
                if ui
                    .selectable_label(chosen == Some(s.folder.as_str()), &s.title)
                    .clicked()
                {
                    out.push(msg(FocusMsg::Stack(Some(s.folder.clone()))));
                }
            }
        });
}

/// Draws the focus menu: the work blocks done, the timer controls, the presets, the stack choice and the last recording.
pub(in super::super) fn menu(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let f = &state.recall.focus;
    let lang = &state.lang;
    ui.set_min_width(300.0);
    ui.label(RichText::new(tr_lang(lang, "ui-misc-focus-menu-title")).strong());
    let blocks = f.blocks.to_string();
    let every = ft::LONG_EVERY.to_string();
    ui.weak(tr_lang_args(
        lang,
        "ui-misc-focus-blocks",
        &[("blocks", &blocks), ("every", &every)],
    ));
    controls(state, ui, out);
    ui.separator();
    presets(state, ui, out);
    stack_choice(state, ui, out);
    if let Some(r) = &f.recorded {
        ui.weak(r);
    }
}

/// The card shown when a work block has ended.
pub fn done_card(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let f = &state.recall.focus;
    let Some(done) = &f.done else { return };
    let lang = &state.lang;
    let brk = if f.phase == Phase::LongBreak {
        f.preset.long
    } else {
        f.preset.short
    };
    egui::Area::new(egui::Id::unique("focus-done"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 56.0))
        .show(ui.ctx(), |ui| {
            kit::card(ui, |ui| {
                ui.set_max_width(320.0);
                let mins = done.minutes.to_string();
                let title = tr_lang_args(lang, "ui-misc-focus-done-title", &[("minutes", &mins)]);
                ui.label(RichText::new(title).strong());
                ui.horizontal_wrapped(|ui| {
                    let brk_s = brk.to_string();
                    let start_lbl =
                        tr_lang_args(lang, "ui-misc-focus-start-break", &[("minutes", &brk_s)]);
                    if kit::primary_button(ui, &start_lbl)
                        .on_hover_text(tr_lang(lang, "ui-misc-focus-start-break-hint"))
                        .clicked()
                    {
                        out.push(msg(FocusMsg::StartBreak));
                    }
                    if ui
                        .button(tr_lang(lang, "ui-misc-focus-log-diary"))
                        .on_hover_text(tr_lang(lang, "ui-misc-focus-log-diary-hint"))
                        .clicked()
                    {
                        out.push(msg(FocusMsg::LogDiary));
                    }
                    if ui
                        .button(tr_lang(lang, "ui-misc-focus-dismiss"))
                        .on_hover_text(tr_lang(lang, "ui-misc-focus-dismiss-hint"))
                        .clicked()
                    {
                        out.push(msg(FocusMsg::Dismiss));
                    }
                });
            });
        });
}
