//! The assignments panel (TASK-0294): solo and group tasks with status badges and rosters, the
//! buttons to open a task and to set group work, and the drawer of the open task.

use eframe::egui::{self, Button, RichText};
use studyfrog_core::classroom::{Assignment, AssignmentKind, ClassroomSession};
use studyfrog_core::classroom_ops::participant_name;
use studyfrog_core::classroom_status::{WorkStatus, task_status};

use crate::classroom_types::ClassroomMsg;
use crate::classroom_ui::user_index;
use crate::model::ui_language::{LangState, label as tr, label_args as tr_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::classroom_drawer;

mod badges;
use badges::kind_badge;
pub use badges::status_badge;

/// Pushes a classroom message onto the output.
fn send(out: &mut Vec<Msg>, m: ClassroomMsg) {
    out.push(Msg::Classroom(m));
}

/// The assignments panel: active tasks first, then the completed ones, then the drawer of the open task.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(session) = state.classroom.session.as_ref() else {
        return;
    };
    let lang = &state.lang;
    ui.label(RichText::new(tr(lang, "ui-agent-classroom-tasks-heading")).strong());
    let assign = ui
        .add_enabled(
            !state.classroom.busy,
            Button::new(tr(lang, "ui-agent-classroom-tasks-assign-groups").into_owned()),
        )
        .on_hover_text(tr(lang, "ui-agent-classroom-tasks-assign-groups-hint").into_owned());
    if assign.clicked() {
        send(out, ClassroomMsg::AssignGroups);
    }
    if session.assignments.is_empty() {
        ui.weak(tr(lang, "ui-agent-classroom-tasks-empty"));
    }
    let user = user_index(session);
    let (active, done): (Vec<&Assignment>, Vec<&Assignment>) = session
        .assignments
        .iter()
        .partition(|a| task_status(session, a.id, user) != WorkStatus::Graded);
    let (active_lbl, done_lbl) = (
        tr(lang, "ui-agent-classroom-tasks-active"),
        tr(lang, "ui-agent-classroom-tasks-completed"),
    );
    section(state, user, &active_lbl, &active, ui, out);
    section(state, user, &done_lbl, &done, ui, out);
    if state.classroom.open_task.is_some() {
        ui.separator();
        classroom_drawer::draw(state, ui, out);
    }
}

/// Draws a titled group of assignment rows, or nothing when the group is empty.
fn section(
    state: &State,
    user: Option<usize>,
    title: &str,
    tasks: &[&Assignment],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(session) = state.classroom.session.as_ref() else {
        return;
    };
    if tasks.is_empty() {
        return;
    }
    ui.add_space(6.0);
    ui.label(RichText::new(title).small().strong());
    for task in tasks {
        row(&state.lang, session, user, task, ui, out);
    }
}

/// One task: its title, solo or group badge, status badge, roster and the button that opens it.
fn row(
    lang: &LangState,
    session: &ClassroomSession,
    user: Option<usize>,
    task: &Assignment,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    egui::Frame::new()
        .fill(pal.surface)
        .corner_radius(6)
        .inner_margin(8)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&task.title).strong());
                kind_badge(ui, task);
                status_badge(ui, task_status(session, task.id, user));
            });
            ui.weak(roster(lang, session, task));
            let open = ui
                .add(
                    Button::new(tr_args(
                        lang,
                        "ui-agent-classroom-tasks-open",
                        &[("title", &task.title)],
                    ))
                    .small(),
                )
                .on_hover_text(tr(lang, "ui-agent-classroom-tasks-open-hint").into_owned());
            if open.clicked() {
                send(out, ClassroomMsg::OpenTask(Some(task.id)));
            }
        });
    ui.add_space(4.0);
}

/// Who the task is for: the assignee, or each group with its members.
fn roster(lang: &LangState, session: &ClassroomSession, task: &Assignment) -> String {
    match &task.kind {
        AssignmentKind::Solo { assignee } => tr_args(
            lang,
            "ui-agent-classroom-tasks-assignee",
            &[("name", &names(session, &[*assignee]))],
        ),
        AssignmentKind::Group { groups } => groups
            .iter()
            .map(|g| format!("{}: {}", g.name, names(session, &g.members)))
            .collect::<Vec<_>>()
            .join("; "),
    }
}

/// Returns the names of the given participants, joined with commas.
fn names(session: &ClassroomSession, members: &[usize]) -> String {
    members
        .iter()
        .map(|&m| session.participants.get(m).map_or("?", participant_name))
        .collect::<Vec<_>>()
        .join(", ")
}
