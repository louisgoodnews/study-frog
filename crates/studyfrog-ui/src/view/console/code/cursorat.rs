use super::*;

#[path = "complete_keys.rs"]
mod complete_keys;
pub(in super::super) use complete_keys::{accept, keys};

/// The byte index of the cursor, as the editor had it at the last frame.
#[derive(Clone, Copy)]
pub(in super::super) struct CursorAt(usize);

/// The text box's own id, so the cursor can be moved after a completion.
#[derive(Clone, Copy)]
pub(in super::super) struct BoxId(egui::Id);

/// Where the cursor is (a byte index) and which text box it is in.
#[derive(Clone, Copy)]
pub(in super::super) struct Caret {
    pub(super) at: usize,
    pub(super) box_id: Option<egui::Id>,
}

/// The completion list: the highlighted name, the word it was made for, and a word the user hid with Esc.
#[derive(Clone, Default)]
pub(in super::super) struct Popup {
    pub(super) selected: usize,
    pub(super) prefix: String,
    pub(super) dismissed: Option<String>,
}

/// How many completions are offered at once.
pub(in super::super) const OFFERED: usize = 8;

/// The text box, its completions and its first error.
pub fn show(ui: &mut egui::Ui, code: &mut String, out: &mut Vec<Msg>) {
    let cursor = ui
        .data(|d| d.get_temp::<CursorAt>(egui::Id::NULL))
        .map_or(0, |c| c.0);
    let box_id = ui
        .data(|d| d.get_temp::<BoxId>(egui::Id::NULL))
        .map(|b| b.0);
    let mut popup = ui
        .data(|d| d.get_temp::<Popup>(egui::Id::NULL))
        .unwrap_or_default();
    let word = word_at(code, cursor);
    if popup.prefix != word {
        popup.prefix = word.clone();
        popup.selected = 0;
    }
    let names = completions(code, cursor);
    let shown = !names.is_empty() && popup.dismissed.as_deref() != Some(word.as_str());
    let caret = Caret { at: cursor, box_id };
    if shown {
        keys(ui, code, &names, &mut popup, caret, out);
    }
    let error = error_of(code);
    let error_line = error.as_ref().and_then(|e| e.line);
    let p = palette_of(ui);
    let font = TextStyle::Monospace.resolve(ui.style());
    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| {
        layout(ui, text.as_str(), Some(cursor), error_line, wrap, &p, &font)
    };
    let edit = egui::TextEdit::multiline(code)
        .id_salt("scriptstudio-multiline-text")
        .font(TextStyle::Monospace)
        .desired_rows(6)
        .lock_focus(true)
        .desired_width(f32::INFINITY)
        .layouter(&mut layouter)
        .show(ui);
    let response = edit.response;
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::TextInput,
            true,
            crate::view::help::tr("ui-misc-console-script-text-a11y"),
        )
    });
    ui.data_mut(|d| d.insert_temp(egui::Id::NULL, BoxId(response.id)));
    if let Some(cr) = edit.cursor_range {
        let chars = cr.primary.index.0;
        let at = code
            .char_indices()
            .nth(chars)
            .map_or(code.len(), |(b, _)| b);
        ui.data_mut(|d| d.insert_temp(egui::Id::NULL, CursorAt(at)));
    }
    if let Some(e) = &error {
        let line = e.line.map_or_else(
            || crate::view::help::tr("ui-misc-console-error-end"),
            |l| {
                let line_s = l.to_string();
                crate::view::help::tr_args("ui-misc-console-error-line", &[("line", &line_s)])
            },
        );
        let detail = crate::view::help::tr_args(
            "ui-misc-console-error-detail",
            &[("where", &line), ("message", &e.message)],
        );
        ui.label(egui::RichText::new(detail).color(p.danger));
    }
    if response.changed() {
        out.push(Msg::Console(ConsoleMsg::StudioEditCode(code.clone())));
    }
    if shown {
        completion_row(ui, &names, &mut popup, code, caret, out);
    }
    ui.data_mut(|d| d.insert_temp(egui::Id::NULL, popup));
}
