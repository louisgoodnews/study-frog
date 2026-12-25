use super::*;
use crate::view::help::tr;

/// The names that can complete the word before the cursor, as buttons; the highlighted one is marked, and a click puts
/// a name in place of the word.
pub(in super::super) fn completion_row(
    ui: &mut egui::Ui,
    names: &[String],
    popup: &mut Popup,
    code: &mut String,
    caret: Caret,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.weak(tr("ui-misc-code-complete-label"));
        for (i, name) in names.iter().take(OFFERED).enumerate() {
            if ui
                .selectable_label(popup.selected == i, name)
                .on_hover_text(tr("ui-misc-code-complete-hint"))
                .clicked()
            {
                accept(ui, code, name, caret, out);
                popup.selected = 0;
            }
        }
    });
}
