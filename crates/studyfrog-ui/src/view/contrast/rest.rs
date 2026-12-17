use super::*;

/// Draws the distinction text box and the button that keeps the distinction.
pub(in crate::view::contrast) fn keep(c: &Contrast, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let prompt = ui.label("What is the key difference that distinguishes them?");
    let mut text = c.distinction.clone();
    let edit = egui::TextEdit::multiline(&mut text)
        .desired_rows(2)
        .desired_width(f32::INFINITY);
    if ui.add(edit).labelled_by(prompt.id).changed() {
        out.push(msg(ContrastMsg::Distinction(text)));
    }
    ui.horizontal_wrapped(|ui| {
        for (t, name) in [
            (ContrastTarget::Hints, "Add it as a hint to each item"),
            (ContrastTarget::Note, "Create or update a comparison note"),
        ] {
            if ui.radio(c.target == t, name).clicked() {
                out.push(msg(ContrastMsg::Target(t)));
            }
        }
    });
    let ready = !c.busy && !c.distinction.trim().is_empty();
    if ui
        .add_enabled_ui(ready, |ui| {
            kit::primary_button(ui, "Keep the distinction")
                .on_hover_text("Keeps both, as separate items.")
        })
        .inner
        .clicked()
    {
        out.push(msg(ContrastMsg::Save));
    }
    if let Some(s) = &c.saved {
        ui.weak(s);
    }
}

/// Draws the body of the contrast drill: the error, if any, and then the drill itself.
pub(in crate::view::contrast) fn body(c: &Contrast, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(e) = &c.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    if c.items.is_empty() {
        ui.weak("Loading…");
        return;
    }
    let n = c.items.len();
    ui.weak("Match each prompt with its answer, then compare them side by side.");
    ui.columns(n, |cols| {
        for (i, col) in cols.iter_mut().enumerate() {
            kit::card(col, |ui| {
                ui.set_width(ui.available_width());
                match_column(c, i, ui, out);
            });
        }
    });
    if !c.checked {
        answers(c, ui);
        let all = c.picks.iter().all(Option::is_some);
        if ui
            .add_enabled_ui(all, |ui| {
                kit::primary_button(ui, "Check the matches")
                    .on_hover_text("Checks which items match the filter.")
            })
            .inner
            .clicked()
        {
            out.push(msg(ContrastMsg::Check));
        }
        return;
    }
    ui.separator();
    ui.columns(n, |cols| {
        for (i, col) in cols.iter_mut().enumerate() {
            reveal_column(c, i, col);
        }
    });
    ui.separator();
    keep(c, ui, out);
}

/// The drill window while one is open.
pub fn window(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(c) = &state.recall.contrast else {
        return;
    };
    let mut open = true;
    egui::Window::new("Contrastive drill")
        .collapsible(false)
        .resizable(true)
        .default_width(820.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .open(&mut open)
        .show(ui.ctx(), |ui| {
            egui::ScrollArea::vertical()
                .max_height(560.0)
                .show(ui, |ui| body(c, ui, out));
            if ui
                .button("Close the drill")
                .on_hover_text("Closes the drill.")
                .clicked()
            {
                out.push(msg(ContrastMsg::Close));
            }
        });
    if !open {
        out.push(msg(ContrastMsg::Close));
    }
}
