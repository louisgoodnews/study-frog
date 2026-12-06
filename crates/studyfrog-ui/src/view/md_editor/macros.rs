use eframe::egui::{self, TextEdit};

/// A macro whose closing brace was just typed: the new text, the selection and whether to choose a picture.
pub(super) fn macro_at_caret(
    ui: &egui::Ui,
    text_id: egui::Id,
    (before, now): (&str, &str),
) -> Option<(String, (usize, usize), bool)> {
    // Only a single typed character can finish a macro; deleting or pasting never expands one.
    if now.chars().count() != before.chars().count() + 1 {
        return None;
    }
    let range = TextEdit::load_state(ui.ctx(), text_id)?
        .cursor
        .char_range()?;
    let caret: usize = range.primary.index.into();
    let (span, e) = crate::md_macros::macro_before(now, caret)?;
    let (text, sel) = crate::md_macros::expand_in(now, span, &e);
    Some((text, sel, e.picture))
}
