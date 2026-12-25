use super::*;
use crate::model::ui_language::{LangState, label as tr, label_args as tr_args};

/// The lecture controls: continue, ask a simulated student, set a task.
pub(in super::super) fn controls(
    lang: &LangState,
    session: &ClassroomSession,
    busy: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !busy,
                Button::new(tr(lang, "ui-agent-classroom-continue").into_owned()),
            )
            .on_hover_text(tr(lang, "ui-agent-classroom-continue-hint").into_owned())
            .clicked()
        {
            send(out, ClassroomMsg::Advance);
        }
        let student_hint = tr(lang, "ui-agent-classroom-ask-student-hint");
        for (index, p) in session.participants.iter().enumerate() {
            if let Participant::SimulatedStudent { name } = p {
                let lbl = tr_args(lang, "ui-agent-classroom-ask-student", &[("name", name)]);
                if ui
                    .add_enabled(!busy, Button::new(lbl))
                    .on_hover_text(student_hint.as_ref())
                    .clicked()
                {
                    send(out, ClassroomMsg::AskStudent(index));
                }
            }
        }
        if ui
            .add_enabled(
                !busy,
                Button::new(tr(lang, "ui-agent-classroom-assign").into_owned()),
            )
            .on_hover_text(tr(lang, "ui-agent-classroom-assign-hint").into_owned())
            .clicked()
        {
            send(out, ClassroomMsg::AssignTask);
        }
    });
    for a in &session.assignments {
        ui.weak(tr_args(
            lang,
            "ui-agent-classroom-task-set",
            &[("title", &a.title)],
        ));
    }
}

/// The composer: a question or comment for the teacher, sent as the user.
pub(in super::super) fn composer(
    lang: &LangState,
    input: &str,
    busy: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let mut text = input.to_owned();
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 80.0).max(120.0);
        let resp = ui.add(
            TextEdit::singleline(&mut text)
                .desired_width(width)
                .hint_text(tr(lang, "ui-agent-classroom-composer-hint").into_owned()),
        );
        let a11y = tr(lang, "ui-agent-classroom-composer-a11y");
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, a11y.as_ref()));
        if resp.changed() {
            send(out, ClassroomMsg::Input(text.clone()));
        }
        let can_send = !busy && !text.trim().is_empty();
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let clicked = ui
            .add_enabled(
                can_send,
                Button::new(tr(lang, "ui-agent-chat-send").into_owned()),
            )
            .on_hover_text(tr(lang, "ui-agent-classroom-send-hint").into_owned())
            .clicked();
        if can_send && (clicked || enter) {
            send(out, ClassroomMsg::Say);
        }
    });
}
