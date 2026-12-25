use super::*;
use crate::view::help::{tr, tr_args};

/// Pushes a jobs message, wrapped as a console message, onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: JobsMsg) {
    out.push(Msg::Console(ConsoleMsg::Jobs(m)));
}

/// Run a job or a script by hand: the Console runs it, as a typed `script run` would.
pub(in super::super) fn run_by_hand(out: &mut Vec<Msg>, what: &str) {
    out.push(Msg::Console(ConsoleMsg::Edit(format!("script run {what}"))));
    out.push(Msg::Console(ConsoleMsg::Submit));
}

/// The job editor's contents.
pub fn draw(e: &JobsEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    // The form is taller than a small window: it scrolls inside the dialog, which stays within the window.
    let max = (ui.ctx().content_rect().height() * 0.85).max(240.0);
    ui.set_height(max);
    egui::ScrollArea::vertical()
        .max_height(max)
        .auto_shrink([false, true])
        .show(ui, |ui| body(e, ui, out));
}

/// Draws the scheduled jobs editor: its heading with a Close button, the notes, the errors and one row for each job.
pub(in super::super) fn body(e: &JobsEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        ui.heading(tr("ui-misc-jobs-title"));
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .button(tr("ui-misc-close"))
                .on_hover_text(tr("ui-misc-jobs-close-hint"))
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });
    ui.weak(tr("ui-misc-jobs-subtitle"));
    for err in &e.errors {
        let msg = tr_args("ui-misc-jobs-not-used", &[("error", err)]);
        ui.label(RichText::new(msg).color(p.danger));
    }
    ui.add_space(4.0);
    if e.rows.is_empty() {
        ui.weak(tr("ui-misc-jobs-empty"));
    }
    for (i, r) in e.rows.iter().enumerate() {
        ui.horizontal(|ui| {
            let (status_key, color) = if !r.enabled {
                ("ui-misc-jobs-status-off", p.text_weak)
            } else if !r.on.is_empty() {
                ("ui-misc-jobs-status-event", p.accent)
            } else if !r.schedule.is_empty() {
                ("ui-misc-jobs-status-schedule", p.success)
            } else {
                ("ui-misc-jobs-status-manual", p.text_weak)
            };
            ui.label(RichText::new(tr(status_key)).color(color).strong());
            let selected = e.selected == Some(i);
            if ui
                .selectable_label(selected, &r.name)
                .on_hover_text(tr("ui-misc-jobs-select-hint"))
                .clicked()
            {
                send(out, JobsMsg::Select(i));
            }
            let next = r
                .next_run
                .clone()
                .unwrap_or_else(|| tr("ui-misc-jobs-no-next"));
            ui.weak(tr_args("ui-misc-jobs-next", &[("next", &next)]));
            if ui
                .button(tr("ui-misc-jobs-run-now"))
                .on_hover_text(tr("ui-misc-jobs-run-now-hint"))
                .clicked()
            {
                run_by_hand(out, &r.name);
            }
            let mut on = r.enabled;
            if ui
                .checkbox(&mut on, tr("ui-misc-jobs-enabled"))
                .on_hover_text(tr("ui-misc-jobs-enabled-hint"))
                .changed()
            {
                send(out, JobsMsg::Enabled(i, on));
            }
        });
    }
    if let Some(i) = e.selected.filter(|i| *i < e.rows.len()) {
        details(e, i, ui, out);
    }
    ui.separator();
    new_job(e, ui, out);
    ui.separator();
    adhoc(e, ui, out);
    ui.separator();
    ui.horizontal(|ui| {
        if ui
            .add_enabled(e.dirty, egui::Button::new(tr("ui-misc-jobs-save")))
            .on_hover_text(tr("ui-misc-jobs-save-hint"))
            .clicked()
        {
            send(out, JobsMsg::Save);
        }
        if let Some(n) = &e.notice {
            ui.label(n);
        }
    });
}
