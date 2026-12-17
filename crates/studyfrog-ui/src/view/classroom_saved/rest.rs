use super::*;

/// The question and the two answers, shown in place of the delete button until one is given.
pub(in crate::view::classroom_saved) fn confirm(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(RichText::new("Delete this session for good?").color(palette_of(ui).warning));
    let yes = ui
        .add(Button::new("Confirm delete"))
        .on_hover_text("Deletes the session and its transcript. This cannot be undone.");
    yes.widget_info(|| access("Confirm delete"));
    if yes.clicked() {
        send(out, SavedMsg::ConfirmDelete);
    }
    let keep = ui
        .add(Button::new("Keep it"))
        .on_hover_text("Keeps the session; nothing is deleted.");
    keep.widget_info(|| access("Keep it"));
    if keep.clicked() {
        send(out, SavedMsg::CancelDelete);
    }
}

/// Returns the label of the button that resumes the session with the given title.
pub(in crate::view::classroom_saved) fn resume_label(title: &str) -> String {
    format!("Resume {title}")
}

/// Returns the accessibility info of a button with the given label.
pub(in crate::view::classroom_saved) fn access(label: &str) -> egui::WidgetInfo {
    egui::WidgetInfo::labeled(egui::Role::Button, true, label)
}

/// The date, the turn count and the task count on one line.
pub(in crate::view::classroom_saved) fn meta_line(s: &SavedSession) -> String {
    let day = s.created_at.0.div_euclid(DAY_MS);
    format!(
        "{} · {} turns · {} tasks",
        format_date(date_from_days(day)),
        s.turns,
        s.tasks
    )
}

/// The names of the stacks and PDFs the session was grounded in, joined.
pub(in crate::view::classroom_saved) fn topic_of(state: &State, sources: &[SourceRef]) -> String {
    if sources.is_empty() {
        return "none".to_owned();
    }
    let names: Vec<String> = sources.iter().map(|s| source_name(state, s)).collect();
    names.join(", ")
}

/// Returns the name of the source that a saved classroom session was made from.
pub(in crate::view::classroom_saved) fn source_name(state: &State, source: &SourceRef) -> String {
    match source.kind {
        SourceKind::Stack => state
            .vault
            .iter()
            .flat_map(|v| v.overview.stacks.iter())
            .find(|st| st.uid == source.uid)
            .map_or_else(
                || "a stack no longer in the vault".to_owned(),
                |st| st.title.clone(),
            ),
        SourceKind::Pdf => state
            .pdf_library
            .rows
            .iter()
            .find(|r| pdf_source_uid(&r.path) == source.uid)
            .map_or_else(
                || "a PDF no longer in the library".to_owned(),
                |r| r.path.clone(),
            ),
        SourceKind::Note => "a note".to_owned(),
    }
}
