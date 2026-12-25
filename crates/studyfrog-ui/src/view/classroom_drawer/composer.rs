use super::*;
use crate::model::ui_language::label;

/// The group composer: text for the group thread, sent as the user.
pub(in super::super) fn composer(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (busy, lang) = (state.classroom.busy, &state.lang);
    let mut text = state.classroom.group_input.clone();
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 120.0).max(120.0);
        let resp = ui.add(
            TextEdit::singleline(&mut text)
                .desired_width(width)
                .hint_text(label(lang, "ui-agent-classroom-group-hint").into_owned()),
        );
        let a11y = label(lang, "ui-agent-classroom-group-a11y");
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, a11y.as_ref()));
        if resp.changed() {
            send(out, ClassroomMsg::GroupInput(text.clone()));
        }
        let can_send = !busy && !text.trim().is_empty();
        let send_btn = ui
            .add_enabled(
                can_send,
                Button::new(label(lang, "ui-agent-classroom-group-send").into_owned()),
            )
            .on_hover_text(label(lang, "ui-agent-classroom-group-send-hint").into_owned());
        if can_send && send_btn.clicked() {
            send(out, ClassroomMsg::SendGroup);
        }
    });
}

/// The answer for the user's own work: the editor and Turn in while it is a draft, the locked text
/// and the request for a grade once it is turned in.
pub(in super::super) fn answer(
    state: &State,
    session: &ClassroomSession,
    task: &Assignment,
    owner: Owner,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let (busy, lang) = (state.classroom.busy, &state.lang);
    ui.add_space(6.0);
    let Some(sub) = submission_for(session, task.id, owner) else {
        draft_editor(state, task, ui, out);
        return;
    };
    ui.label(
        RichText::new(label(lang, "ui-agent-classroom-answer-locked"))
            .small()
            .strong(),
    );
    ui.add(egui::Label::new(&sub.text).wrap());
    if sub.grade.is_none() {
        let ask = ui
            .add_enabled(
                !busy,
                Button::new(label(lang, "ui-agent-classroom-ask-grade").into_owned()),
            )
            .on_hover_text(label(lang, "ui-agent-classroom-ask-grade-hint").into_owned());
        if ask.clicked() {
            send(out, ClassroomMsg::AskGrade);
        }
    }
}

/// The shared answer as drafted: the editor and the Turn in button, which needs a non-blank draft.
pub(in super::super) fn draft_editor(
    state: &State,
    task: &Assignment,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let (busy, lang) = (state.classroom.busy, &state.lang);
    let mut text = draft_of(&state.classroom.drafts, task.id).to_owned();
    ui.label(
        RichText::new(label(lang, "ui-agent-classroom-draft-heading"))
            .small()
            .strong(),
    );
    let resp = ui.add(
        TextEdit::multiline(&mut text)
            .desired_rows(5)
            .desired_width(ui.available_width())
            .hint_text(label(lang, "ui-agent-classroom-draft-hint").into_owned()),
    );
    let a11y = label(lang, "ui-agent-exam-your-answer");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, a11y.as_ref()));
    if resp.changed() {
        send(out, ClassroomMsg::DraftEdit(text.clone()));
    }
    let can_turn_in = !busy && !text.trim().is_empty();
    let turn_in = ui
        .add_enabled(
            can_turn_in,
            Button::new(label(lang, "ui-agent-classroom-turn-in").into_owned()),
        )
        .on_hover_text(label(lang, "ui-agent-classroom-turn-in-hint").into_owned());
    if can_turn_in && turn_in.clicked() {
        send(out, ClassroomMsg::TurnIn);
    }
}
