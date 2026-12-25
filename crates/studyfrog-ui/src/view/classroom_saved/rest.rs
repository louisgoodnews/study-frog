use super::*;

/// The question and the two answers, shown in place of the delete button until one is given.
pub(in crate::view::classroom_saved) fn confirm(
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.label(
        RichText::new(label(lang, "ui-agent-classroom-saved-confirm-ask"))
            .color(palette_of(ui).warning),
    );
    let yes_lbl = label(lang, "ui-agent-classroom-saved-confirm-yes");
    let yes = ui
        .add(Button::new(yes_lbl.as_ref()))
        .on_hover_text(label(lang, "ui-agent-classroom-saved-confirm-yes-hint").into_owned());
    yes.widget_info(|| access(yes_lbl.as_ref()));
    if yes.clicked() {
        send(out, SavedMsg::ConfirmDelete);
    }
    let keep_lbl = label(lang, "ui-agent-classroom-saved-confirm-keep");
    let keep = ui
        .add(Button::new(keep_lbl.as_ref()))
        .on_hover_text(label(lang, "ui-agent-classroom-saved-confirm-keep-hint").into_owned());
    keep.widget_info(|| access(keep_lbl.as_ref()));
    if keep.clicked() {
        send(out, SavedMsg::CancelDelete);
    }
}

/// Returns the label of the button that resumes the session with the given title.
pub(in crate::view::classroom_saved) fn resume_label(lang: &LangState, title: &str) -> String {
    label_args(
        lang,
        "ui-agent-classroom-saved-resume-a11y",
        &[("title", title)],
    )
}

/// Returns the accessibility info of a button with the given label.
pub(in crate::view::classroom_saved) fn access(label: &str) -> egui::WidgetInfo {
    egui::WidgetInfo::labeled(egui::Role::Button, true, label)
}

/// The date, the turn count and the task count on one line.
pub(in crate::view::classroom_saved) fn meta_line(lang: &LangState, s: &SavedSession) -> String {
    let day = s.created_at.0.div_euclid(DAY_MS);
    label_args(
        lang,
        "ui-agent-classroom-saved-meta",
        &[
            ("date", &format_date(date_from_days(day))),
            ("turns", &s.turns.to_string()),
            ("tasks", &s.tasks.to_string()),
        ],
    )
}

/// The names of the stacks and PDFs the session was grounded in, joined.
pub(in crate::view::classroom_saved) fn topic_of(state: &State, sources: &[SourceRef]) -> String {
    if sources.is_empty() {
        return label(&state.lang, "ui-agent-classroom-saved-none").into_owned();
    }
    let names: Vec<String> = sources.iter().map(|s| source_name(state, s)).collect();
    names.join(", ")
}

/// Returns the name of the source that a saved classroom session was made from.
pub(in crate::view::classroom_saved) fn source_name(state: &State, source: &SourceRef) -> String {
    let lang = &state.lang;
    match source.kind {
        SourceKind::Stack => state
            .vault
            .iter()
            .flat_map(|v| v.overview.stacks.iter())
            .find(|st| st.uid == source.uid)
            .map_or_else(
                || label(lang, "ui-agent-classroom-saved-missing-stack").into_owned(),
                |st| st.title.clone(),
            ),
        SourceKind::Pdf => state
            .pdf_library
            .rows
            .iter()
            .find(|r| pdf_source_uid(&r.path) == source.uid)
            .map_or_else(
                || label(lang, "ui-agent-classroom-saved-missing-pdf").into_owned(),
                |r| r.path.clone(),
            ),
        SourceKind::Note => label(lang, "ui-agent-classroom-saved-note").into_owned(),
    }
}
