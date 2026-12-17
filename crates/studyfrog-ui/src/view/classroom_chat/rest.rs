use super::*;

/// Returns the label, accessibility name and colours of a participant's role in the transcript.
pub(in crate::view::classroom_chat) fn role_style(
    who: Option<&Participant>,
    pal: &Palette,
) -> RoleStyle {
    let (text, access, color, fill) = match who {
        Some(Participant::Teacher { .. }) => ("Teacher", "Teacher role", pal.accent, pal.surface),
        Some(Participant::SimulatedStudent { .. }) => {
            ("Student", "Student role", pal.alt, pal.surface)
        }
        Some(Participant::User { .. }) => ("User", "User role", pal.success, tint(pal.success, 18)),
        None => ("Unknown", "Unknown role", pal.text_weak, pal.surface),
    };
    RoleStyle {
        text,
        access,
        color,
        fill,
    }
}

/// The role badge: a tinted tag whose text is also its accessible name.
pub(in crate::view::classroom_chat) fn badge(ui: &mut egui::Ui, role: &RoleStyle) {
    let tag = egui::Frame::new()
        .fill(tint(role.color, 40))
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(role.text).small().strong().color(role.color))
        })
        .inner;
    tag.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, role.access));
}

/// The lecture controls: continue, ask a simulated student, set a task.
pub(in crate::view::classroom_chat) fn controls(
    session: &ClassroomSession,
    busy: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!busy, Button::new("Continue lecture"))
            .on_hover_text("The teacher explains the next part of the material.")
            .clicked()
        {
            send(out, ClassroomMsg::Advance);
        }
        for (index, p) in session.participants.iter().enumerate() {
            if let Participant::SimulatedStudent { name } = p {
                let label = format!("Ask {name}");
                if ui
                    .add_enabled(!busy, Button::new(label))
                    .on_hover_text("This student asks the teacher a question.")
                    .clicked()
                {
                    send(out, ClassroomMsg::AskStudent(index));
                }
            }
        }
        if ui
            .add_enabled(!busy, Button::new("Assign task"))
            .on_hover_text("The teacher sets one task for you.")
            .clicked()
        {
            send(out, ClassroomMsg::AssignTask);
        }
    });
    for a in &session.assignments {
        ui.weak(format!("Task set: {}", a.title));
    }
}

/// The composer: a question or comment for the teacher, sent as the user.
pub(in crate::view::classroom_chat) fn composer(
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
                .hint_text("Ask the teacher or comment…"),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Message to the teacher")
        });
        if resp.changed() {
            send(out, ClassroomMsg::Input(text.clone()));
        }
        let can_send = !busy && !text.trim().is_empty();
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let clicked = ui
            .add_enabled(can_send, Button::new("Send"))
            .on_hover_text("Sends your message to the teacher.")
            .clicked();
        if can_send && (clicked || enter) {
            send(out, ClassroomMsg::Say);
        }
    });
}
