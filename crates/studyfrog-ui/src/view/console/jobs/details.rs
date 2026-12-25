use super::*;
use crate::view::help::{tr, tr_args};

/// Draws the details of one job: its script, its schedule, the events that start it, and its timeout and access.
pub(in super::super) fn details(e: &JobsEditor, i: usize, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let r = &e.rows[i];
    ui.separator();
    ui.label(
        RichText::new(tr_args(
            "ui-misc-jobs-runs",
            &[("name", &r.name), ("script", &r.script)],
        ))
        .strong(),
    );
    let mut schedule = r.schedule.clone();
    ui.horizontal(|ui| {
        ui.label(tr("ui-misc-jobs-schedule"));
        if ui
            .add(
                egui::TextEdit::singleline(&mut schedule)
                    .hint_text(tr("ui-misc-jobs-schedule-hint"))
                    .desired_width(220.0),
            )
            .changed()
        {
            send(out, JobsMsg::Schedule(i, schedule.clone()));
        }
    });
    ui.label(tr("ui-misc-jobs-events"));
    ui.horizontal_wrapped(|ui| {
        for event in crate::script_events::EVENT_KINDS {
            let mut on = r.on.iter().any(|x| x == event);
            if ui.checkbox(&mut on, *event).changed() {
                send(out, JobsMsg::EventOn(i, (*event).to_owned(), on));
            }
        }
    });
    let access = tr(match r.access {
        studyfrog_service::scripting::config::Access::Read => "ui-misc-jobs-access-read",
        studyfrog_service::scripting::config::Access::Write => "ui-misc-jobs-access-write",
        studyfrog_service::scripting::config::Access::Destructive => {
            "ui-misc-jobs-access-destructive"
        }
    });
    let secs = r.timeout_secs.to_string();
    ui.weak(tr_args(
        "ui-misc-jobs-timeout-access",
        &[("secs", &secs), ("access", &access)],
    ));
    ui.label(tr("ui-misc-jobs-recent"));
    if e.history.is_empty() {
        ui.weak(tr("ui-misc-jobs-no-runs"));
    }
    for line in &e.history {
        ui.monospace(line);
    }
}

/// Draws the form that runs a script once by hand with the given arguments.
pub(in super::super) fn adhoc(e: &JobsEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new(tr("ui-misc-jobs-adhoc-title")).strong());
    if e.scripts.is_empty() {
        ui.weak(tr("ui-misc-jobs-no-scripts"));
        return;
    }
    let mut script = e.adhoc_script.clone();
    let mut args = e.adhoc_args.clone();
    let shown = if script.is_empty() {
        tr("ui-misc-jobs-choose-script")
    } else {
        script.clone()
    };
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("jobs-adhoc-script")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for s in &e.scripts {
                    ui.selectable_value(&mut script, s.clone(), s);
                }
            });
        let args_edit = egui::TextEdit::singleline(&mut args)
            .hint_text(tr("ui-misc-jobs-args-hint"))
            .desired_width(200.0);
        if ui.add(args_edit).changed() {
            send(out, JobsMsg::AdhocArgs(args.clone()));
        }
        if ui
            .add_enabled(
                !script.is_empty(),
                egui::Button::new(tr("ui-misc-jobs-adhoc-run")),
            )
            .on_hover_text(tr("ui-misc-jobs-adhoc-run-hint"))
            .clicked()
        {
            let line = if args.trim().is_empty() {
                script.clone()
            } else {
                format!("{script} {}", args.trim())
            };
            run_by_hand(out, &line);
        }
    });
    if script != e.adhoc_script {
        send(out, JobsMsg::AdhocScript(script));
    }
}

/// Draws the form that adds a job for a chosen script under a name, or says that a script is needed first.
pub(in super::super) fn new_job(e: &JobsEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new(tr("ui-misc-jobs-new-title")).strong());
    if e.scripts.is_empty() {
        ui.weak(tr("ui-misc-jobs-put-script"));
        return;
    }
    let mut name = e.new_name.clone();
    let mut script = e.new_script.clone();
    let shown = if script.is_empty() {
        tr("ui-misc-jobs-choose-script")
    } else {
        script.clone()
    };
    ui.horizontal(|ui| {
        let name_edit = egui::TextEdit::singleline(&mut name)
            .hint_text(tr("ui-misc-jobs-new-name-hint"))
            .desired_width(160.0);
        if ui.add(name_edit).changed() {
            send(out, JobsMsg::NewName(name.clone()));
        }
        egui::ComboBox::from_id_salt("jobs-new-script")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for s in &e.scripts {
                    ui.selectable_value(&mut script, s.clone(), s);
                }
            });
        if ui
            .button(tr("ui-misc-jobs-add"))
            .on_hover_text(tr("ui-misc-jobs-add-hint"))
            .clicked()
        {
            send(out, JobsMsg::AddJob);
        }
    });
    if script != e.new_script {
        send(out, JobsMsg::NewScript(script));
    }
}
