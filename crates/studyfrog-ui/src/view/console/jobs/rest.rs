use super::*;

/// Draws the details of one job: its script, its schedule, the events that start it, and its timeout and access.
pub(in crate::view::console::jobs) fn details(
    e: &JobsEditor,
    i: usize,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let r = &e.rows[i];
    ui.separator();
    ui.label(RichText::new(format!("{} runs {}", r.name, r.script)).strong());
    let mut schedule = r.schedule.clone();
    ui.horizontal(|ui| {
        ui.label("Schedule");
        if ui
            .add(
                egui::TextEdit::singleline(&mut schedule)
                    .hint_text("0 9 * * mon-fri, @daily or empty")
                    .desired_width(220.0),
            )
            .changed()
        {
            send(out, JobsMsg::Schedule(i, schedule.clone()));
        }
    });
    ui.label("Starts on these events:");
    ui.horizontal_wrapped(|ui| {
        for event in crate::script_events::EVENT_KINDS {
            let mut on = r.on.iter().any(|x| x == event);
            if ui.checkbox(&mut on, *event).changed() {
                send(out, JobsMsg::EventOn(i, (*event).to_owned(), on));
            }
        }
    });
    ui.weak(format!(
        "Timeout {} s, access {:?}.",
        r.timeout_secs, r.access
    ));
    ui.label("Recent runs:");
    if e.history.is_empty() {
        ui.weak("No runs in the app log yet.");
    }
    for line in &e.history {
        ui.monospace(line);
    }
}

/// Draws the form that runs a script once by hand with the given arguments.
pub(in crate::view::console::jobs) fn adhoc(e: &JobsEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new("Run a script by hand").strong());
    if e.scripts.is_empty() {
        ui.weak("No scripts in the scripts folder yet.");
        return;
    }
    let mut script = e.adhoc_script.clone();
    let mut args = e.adhoc_args.clone();
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("jobs-adhoc-script")
            .selected_text(if script.is_empty() { "choose a script" } else { script.as_str() })
            .show_ui(ui, |ui| {
                for s in &e.scripts {
                    ui.selectable_value(&mut script, s.clone(), s);
                }
            });
        if ui
            .add(egui::TextEdit::singleline(&mut args).hint_text("arguments").desired_width(200.0))
            .changed()
        {
            send(out, JobsMsg::AdhocArgs(args.clone()));
        }
        if ui
            .add_enabled(!script.is_empty(), egui::Button::new("Run"))
            .on_hover_text("Runs the chosen script once with these arguments, as a typed script run in the Console.")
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
pub(in crate::view::console::jobs) fn new_job(
    e: &JobsEditor,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.label(RichText::new("New job").strong());
    if e.scripts.is_empty() {
        ui.weak("Put a script in the scripts folder first.");
        return;
    }
    let mut name = e.new_name.clone();
    let mut script = e.new_script.clone();
    ui.horizontal(|ui| {
        if ui
            .add(egui::TextEdit::singleline(&mut name).hint_text("job name").desired_width(160.0))
            .changed()
        {
            send(out, JobsMsg::NewName(name.clone()));
        }
        egui::ComboBox::from_id_salt("jobs-new-script")
            .selected_text(if script.is_empty() { "choose a script" } else { script.as_str() })
            .show_ui(ui, |ui| {
                for s in &e.scripts {
                    ui.selectable_value(&mut script, s.clone(), s);
                }
            });
        if ui
            .button("Add job")
            .on_hover_text("Adds a job for this script, switched on, with no schedule or events yet; set those, then save.")
            .clicked()
        {
            send(out, JobsMsg::AddJob);
        }
    });
    if script != e.new_script {
        send(out, JobsMsg::NewScript(script));
    }
}
