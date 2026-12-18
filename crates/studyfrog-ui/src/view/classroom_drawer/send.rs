use super::*;

/// Pushes a classroom message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ClassroomMsg) {
    out.push(Msg::Classroom(m));
}

/// The drawer of the open task, if the session has it.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (Some(session), Some(id)) = (state.classroom.session.as_ref(), state.classroom.open_task)
    else {
        return;
    };
    let Some(task) = session.assignments.iter().find(|a| a.id == id) else {
        return;
    };
    let user = user_index(session);
    let owner = user.and_then(|u| owner_of(session, id, u));
    header(session, task, user, ui, out);
    match owner {
        Some(owner) => {
            if let Owner::Group(group) = owner {
                thread(state, session, task, group, ui, out);
            }
            answer(state, session, task, owner, ui, out);
        }
        None => {
            ui.weak("This task is set for other students. You can read it, but not answer it.");
        }
    }
    if let Some(grade) = shown_owner(task, owner).and_then(|o| grade_for(session, id, o)) {
        ui.add_space(6.0);
        classroom_grade::draw(ui, grade);
    }
}

/// The owner whose grade is shown: the user's own work, else a solo task's assignee. A group task
/// with no user in it has no single answer to show.
pub(in super::super) fn shown_owner(task: &Assignment, own: Option<Owner>) -> Option<Owner> {
    own.or(match task.kind {
        AssignmentKind::Solo { assignee } => Some(Owner::Participant(assignee)),
        AssignmentKind::Group { .. } => None,
    })
}

/// The title, the close button, the status, the task text and its rubric.
pub(in super::super) fn header(
    session: &ClassroomSession,
    task: &Assignment,
    user: Option<usize>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(&task.title).strong());
        if ui
            .add(Button::new("Close task").small())
            .on_hover_text("Closes this task and returns to the list.")
            .clicked()
        {
            send(out, ClassroomMsg::OpenTask(None));
        }
    });
    status_badge(ui, task_status(session, task.id, user));
    ui.add(egui::Label::new(&task.prompt).wrap());
    ui.weak(format!("Rubric: {}", task.rubric.join("; ")));
}

/// The group thread: the members' messages, and the composer that writes to it as the user.
pub(in super::super) fn thread(
    state: &State,
    session: &ClassroomSession,
    task: &Assignment,
    group: usize,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let AssignmentKind::Group { groups } = &task.kind else {
        return;
    };
    let Some(roster) = groups.get(group) else {
        return;
    };
    ui.add_space(6.0);
    ui.label(
        RichText::new(format!("{} thread", roster.name))
            .small()
            .strong(),
    );
    egui::ScrollArea::vertical()
        .id_salt("classroom-group-thread")
        .max_height(160.0)
        .auto_shrink([false, true])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            let lines: Vec<&ChatTurn> = session
                .turns
                .iter()
                .filter(|t| roster.members.contains(&t.speaker))
                .collect();
            if lines.is_empty() {
                ui.weak("No messages yet. Write to your group; your teammates will answer.");
            }
            for turn in lines {
                let who = session
                    .participants
                    .get(turn.speaker)
                    .map_or("?", participant_name);
                ui.add(egui::Label::new(format!("{who}: {}", turn.text)).wrap());
            }
        });
    composer(state, ui, out);
}
