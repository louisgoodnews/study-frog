use super::*;

/// Tab accepts the highlighted name, Up and Down move the highlight, Esc hides the list. The keys are taken before the
/// text box sees them, so they do not also move the text.
pub(in crate::view::console) fn keys(
    ui: &mut egui::Ui,
    code: &mut String,
    names: &[String],
    popup: &mut Popup,
    caret: Caret,
    out: &mut Vec<Msg>,
) {
    let (tab, down, up, esc) = ui.input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::Tab),
            i.consume_key(Modifiers::NONE, Key::ArrowDown),
            i.consume_key(Modifiers::NONE, Key::ArrowUp),
            i.consume_key(Modifiers::NONE, Key::Escape),
        )
    });
    if down || up {
        popup.selected = step(popup.selected, names.len(), down);
    }
    if esc {
        popup.dismissed = Some(popup.prefix.clone());
    }
    if tab {
        let name = names[popup.selected.min(names.len() - 1)].clone();
        accept(ui, code, &name, caret, out);
        popup.selected = 0;
    }
}

/// Put `name` in place of the word before the cursor, send the text, and move the cursor to the end of the name. The
/// cursor move is made now, so the box shows it in this frame.
pub(in crate::view::console) fn accept(
    ui: &mut egui::Ui,
    code: &mut String,
    name: &str,
    caret: Caret,
    out: &mut Vec<Msg>,
) {
    let (text, at) = with_completion(code, caret.at, name);
    *code = text.clone();
    out.push(Msg::Console(ConsoleMsg::StudioEditCode(text)));
    let Some(id) = caret.box_id else { return };
    let chars = code[..at.min(code.len())].chars().count();
    if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), id) {
        st.cursor
            .set_char_range(Some(CCursorRange::one(CCursor::new(chars))));
        egui::TextEdit::store_state(ui.ctx(), id, st);
    }
    ui.data_mut(|d| d.insert_temp(egui::Id::NULL, CursorAt(at)));
}
