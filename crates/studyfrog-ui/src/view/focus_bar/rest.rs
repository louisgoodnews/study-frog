use super::*;

/// Draws the focus presets and the custom work and break durations, sending the chosen preset.
pub(in crate::view::focus_bar) fn presets(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = state.recall.focus.preset;
    ui.horizontal(|ui| {
        for x in PRESETS {
            let name = format!("{} / {}", x.work, x.short);
            if ui.selectable_label(p == x, name).clicked() {
                out.push(msg(FocusMsg::Preset(x)));
            }
        }
    });
    ui.horizontal(|ui| {
        let (mut work, mut brk) = (p.work, p.short);
        ui.label("Custom: work");
        let a = ui.add(
            egui::DragValue::new(&mut work)
                .range(1..=600)
                .suffix(" min"),
        );
        ui.label("break");
        let b = ui.add(egui::DragValue::new(&mut brk).range(1..=120).suffix(" min"));
        if a.changed() || b.changed() {
            let long = brk.saturating_mul(3).min(240);
            out.push(msg(FocusMsg::Preset(Preset {
                work,
                short: brk,
                long,
            })));
        }
    });
}

/// Draws the drop-down that links the focus block to a stack, or to none.
pub(in crate::view::focus_bar) fn stack_choice(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(v) = &state.vault else { return };
    let chosen = state.recall.focus.stack.as_deref();
    let shown = chosen
        .and_then(|s| stack_title(state, s))
        .unwrap_or("No stack");
    egui::ComboBox::from_label("Stack")
        .selected_text(shown)
        .show_ui(ui, |ui| {
            if ui.selectable_label(chosen.is_none(), "No stack").clicked() {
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
pub(in crate::view::focus_bar) fn menu(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let f = &state.recall.focus;
    ui.set_min_width(300.0);
    ui.label(RichText::new("Work and breaks").strong());
    ui.weak(format!(
        "{} work block(s) done. A long break follows every {}th.",
        f.blocks,
        ft::LONG_EVERY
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
                ui.label(
                    RichText::new(format!("Focus session complete ({} min)", done.minutes))
                        .strong(),
                );
                ui.horizontal_wrapped(|ui| {
                    if kit::primary_button(ui, &format!("Start break ({brk} min)"))
                        .on_hover_text("Starts the break.")
                        .clicked()
                    {
                        out.push(msg(FocusMsg::StartBreak));
                    }
                    if ui
                        .button("Log in Diary…")
                        .on_hover_text("Writes this study session into the diary.")
                        .clicked()
                    {
                        out.push(msg(FocusMsg::LogDiary));
                    }
                    if ui
                        .button("Dismiss the focus card")
                        .on_hover_text("Hides the focus card.")
                        .clicked()
                    {
                        out.push(msg(FocusMsg::Dismiss));
                    }
                });
            });
        });
}
