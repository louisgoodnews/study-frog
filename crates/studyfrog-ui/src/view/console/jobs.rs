//! The job editor's form (STORY-0151): each job with its status and next run, its details (schedule, events, recent
//! runs), runs by hand, and the save. A run by hand is typed into the Console, so it is the same as `script run`.
mod rest;
use rest::*;

use eframe::egui::{self, RichText};

use crate::console_ui::ConsoleMsg;
use crate::console_ui::jobs::{JobsEditor, JobsMsg};
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::theme::palette_of;

/// Pushes a jobs message, wrapped as a console message, onto the output.
pub(in crate::view::console) fn send(out: &mut Vec<Msg>, m: JobsMsg) {
    out.push(Msg::Console(ConsoleMsg::Jobs(m)));
}

/// Run a job or a script by hand: the Console runs it, as a typed `script run` would.
fn run_by_hand(out: &mut Vec<Msg>, what: &str) {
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
pub(in crate::view::console) fn body(e: &JobsEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        ui.heading("Scheduled jobs");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button("Close")
                .on_hover_text("Closes the job editor. Saved changes stay saved.")
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });
    ui.weak("Jobs run on their schedule or when their event happens, from the app's scripts folder. They run only while StudyFrog runs.");
    for err in &e.errors {
        ui.label(RichText::new(format!("Not used: {err}")).color(p.danger));
    }
    ui.add_space(4.0);
    if e.rows.is_empty() {
        ui.weak("No jobs yet. Add them to scripts.toml in the scripts folder.");
    }
    for (i, r) in e.rows.iter().enumerate() {
        ui.horizontal(|ui| {
            let (status, color) = if !r.enabled {
                ("off", p.text_weak)
            } else if !r.on.is_empty() {
                ("on event", p.accent)
            } else if !r.schedule.is_empty() {
                ("on schedule", p.success)
            } else {
                ("by hand", p.text_weak)
            };
            ui.label(RichText::new(status).color(color).strong());
            let selected = e.selected == Some(i);
            if ui
                .selectable_label(selected, &r.name)
                .on_hover_text("Shows this job's details.")
                .clicked()
            {
                send(out, JobsMsg::Select(i));
            }
            let next = r.next_run.as_deref().unwrap_or("no next run");
            ui.weak(format!("next: {next}"));
            if ui
                .button("Run now")
                .on_hover_text("Runs this job now, as a typed script run in the Console.")
                .clicked()
            {
                run_by_hand(out, &r.name);
            }
            let mut on = r.enabled;
            if ui
                .checkbox(&mut on, "enabled")
                .on_hover_text("A job that is off never runs by its schedule or event.")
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
            .add_enabled(e.dirty, egui::Button::new("Save jobs"))
            .on_hover_text(
                "Writes the jobs to scripts.toml, if the file reads back with no errors.",
            )
            .clicked()
        {
            send(out, JobsMsg::Save);
        }
        if let Some(n) = &e.notice {
            ui.label(n);
        }
    });
}
