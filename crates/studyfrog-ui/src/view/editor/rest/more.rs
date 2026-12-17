use super::*;

/// The item's title on the gradient panel (EPIC-073, STORY-0234; full column width per BUG-0059).
pub(in crate::view::editor) fn headline(e: &Editor, ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        let shown = if e.form.title.trim().is_empty() {
            "Untitled item"
        } else {
            e.form.title.as_str()
        };
        let size = crate::typo::size(ui, crate::typo::Tier::Heading);
        ui.label(
            RichText::new(shown)
                .size(size)
                .strong()
                .color(s.gradient_text),
        );
    });
    ui.add_space(8.0);
}

/// Draws the main column of the editor: the headline, the title field, and one Markdown editor card for each field.
pub(in crate::view::editor) fn main_column(e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    headline(e, ui);
    let title = ui.label(RichText::new("Title").color(palette_of(ui).text_weak));
    let mut text = e.form.title.clone();
    let edit = TextEdit::singleline(&mut text)
        .font(crate::typo::font(ui, crate::typo::Tier::Heading))
        .desired_width(f32::INFINITY);
    if ui.add(edit).labelled_by(title.id).changed() {
        out.push(Msg::Editor(MsgEditor::Edit(EditAction::Title(text))));
    }
    ui.add_space(8.0);
    // A note opens as Write. Split puts the rendering under the text, not beside it, so the text keeps
    // the reading measure in every view; beside it, each side fell to 28 to 50 characters per line.
    let start = if matches!(e.doc, Doc::Note(_)) {
        Mode::Write
    } else {
        Mode::Split
    };
    for (i, f) in e.form.fields.iter().enumerate() {
        // Each prompt or reference field is one redesign card; the text it returns is saved as before.
        let mut edited = None;
        home_hero::card(ui, |ui| {
            edited = md_editor(
                ui,
                f.label,
                &f.text,
                (f.rows, start),
                Some(ImageTarget::Item(i)),
                out,
            );
        });
        if let Some(t) = edited {
            out.push(Msg::Editor(MsgEditor::Edit(EditAction::Field(i, t))));
        }
        ui.add_space(10.0);
        if i == 0 {
            crate::view::choice_editor::panel(e, ui, out);
            crate::view::occlusion_edit::section(e, ui, out);
        }
    }
}
