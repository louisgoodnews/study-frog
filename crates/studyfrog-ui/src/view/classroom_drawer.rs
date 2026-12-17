//! The task drawer (TASK-0294): the open task's prompt and rubric, the group thread for group work, the
//! answer editor with Turn in, and the teacher's grade. Every action is a message; nothing is changed here.
mod rest;
use rest::*;

use eframe::egui::{self, Button, RichText, TextEdit};
use studyfrog_core::classroom::{Assignment, AssignmentKind, ChatTurn, ClassroomSession, Owner};
use studyfrog_core::classroom_ops::participant_name;
use studyfrog_core::classroom_status::{grade_for, owner_of, submission_for, task_status};

use crate::classroom_types::ClassroomMsg;
use crate::classroom_ui::user_index;
use crate::classroom_work_ui::draft_of;
use crate::msg::Msg;
use crate::state::State;
use crate::view::classroom_grade;
use crate::view::classroom_tasks::status_badge;

/// Pushes a classroom message onto the output.
fn send(out: &mut Vec<Msg>, m: ClassroomMsg) {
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
fn shown_owner(task: &Assignment, own: Option<Owner>) -> Option<Owner> {
    own.or(match task.kind {
        AssignmentKind::Solo { assignee } => Some(Owner::Participant(assignee)),
        AssignmentKind::Group { .. } => None,
    })
}

/// The title, the close button, the status, the task text and its rubric.
fn header(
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
