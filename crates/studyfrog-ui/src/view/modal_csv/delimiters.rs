use super::*;

/// The field delimiters offered in the CSV import dialog, with their labels.
pub(in super::super) const DELIMITERS: [(char, &str); 4] = [
    (',', "Comma"),
    (';', "Semicolon"),
    ('\t', "Tab"),
    ('|', "Bar"),
];

/// The most CSV import problems the dialog lists before it only counts the rest.
pub(in super::super) const SHOWN_PROBLEMS: usize = 50;

/// Pushes a CSV import change onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, c: CsvChange) {
    out.push(Msg::Library(LibraryMsg::Transfer(TransferMsg::Csv(c))));
}

/// Returns the label of a delimiter character, or the character itself when it has no label.
pub(in super::super) fn delimiter_name(d: char) -> &'static str {
    DELIMITERS
        .iter()
        .find(|(c, _)| *c == d)
        .map_or("Other", |(_, n)| n)
}

/// Draws the combo box that picks which CSV column fills a field, and sends the choice.
pub(in super::super) fn column_menu(info: &CsvInfo, ui: &mut egui::Ui, (role, label): (Role, &str), out: &mut Vec<Msg>) {
    let m = &info.sheet.map;
    let current = match role {
        Role::Front => Some(m.front),
        Role::Back => Some(m.back),
        Role::Title => m.title,
        Role::Tags => m.tags,
        Role::Stack => m.stack,
        Role::Kind => m.kind,
        Role::AlsoIn => m.also_in,
    };
    let optional = !matches!(role, Role::Front | Role::Back);
    let shown = current
        .and_then(|i| info.sheet.names.get(i))
        .map_or("(none)", String::as_str);
    ComboBox::from_label(label)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            if optional && ui.selectable_label(current.is_none(), "(none)").clicked() {
                send(out, CsvChange::Column(role, None));
            }
            for (i, name) in info.sheet.names.iter().enumerate() {
                if ui.selectable_label(current == Some(i), name).clicked() {
                    send(out, CsvChange::Column(role, Some(i)));
                }
            }
        });
}

/// The settings in rows that wrap, so the panel stays low and the buttons under it stay in reach.
pub(in super::super) fn choices(info: &CsvInfo, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| format_choices(info, ui, out));
    ui.add_space(8.0);
    ui.label(RichText::new("Column Mapping:").strong());
    ui.horizontal_wrapped(|ui| {
        for pair in [
            (Role::Front, "Front"),
            (Role::Back, "Back"),
            (Role::Title, "Title"),
            (Role::Tags, "Tags"),
            (Role::Stack, "Stack"),
            (Role::Kind, "Kind"),
            (Role::AlsoIn, "Also in"),
        ] {
            column_menu(info, ui, pair, out);
            ui.add_space(6.0);
        }
    });
    ui.add_space(6.0);
}

/// Draws the delimiter, encoding and header choices of the CSV import.
pub(in super::super) fn format_choices(info: &CsvInfo, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let s = &info.sheet;
    ComboBox::from_label("Delimiter")
        .selected_text(delimiter_name(s.delimiter))
        .show_ui(ui, |ui| {
            for (c, name) in DELIMITERS {
                if ui.selectable_label(s.delimiter == c, name).clicked() {
                    send(out, CsvChange::Delimiter(Some(c)));
                }
            }
        });
    ui.add_space(8.0);
    let encoding = if s.latin1 { "Latin-1" } else { "UTF-8" };
    ComboBox::from_label("Text encoding")
        .selected_text(encoding)
        .show_ui(ui, |ui| {
            for (latin1, name) in [(false, "UTF-8"), (true, "Latin-1")] {
                if ui.selectable_label(s.latin1 == latin1, name).clicked() {
                    send(out, CsvChange::Latin1(Some(latin1)));
                }
            }
        });
    ui.add_space(8.0);
    let mut header = s.header;
    if ui
        .checkbox(&mut header, "The first row names the columns")
        .changed()
    {
        send(out, CsvChange::Header(Some(header)));
    }
}

/// Draws the first sample rows of the CSV file as a grid.
pub(in super::super) fn rows(info: &CsvInfo, ui: &mut egui::Ui) {
    ui.add_space(6.0);
    ui.label(RichText::new("Sample Rows:").strong());
    egui::ScrollArea::both()
        .id_salt("csv-rows")
        .max_height(140.0)
        .show(ui, |ui| {
            egui::Grid::new("csv-first-rows")
                .striped(true)
                .spacing(eframe::egui::vec2(12.0, 6.0))
                .show(ui, |ui| {
                    for name in &info.sheet.names {
                        ui.strong(name);
                    }
                    ui.end_row();
                    for row in &info.sheet.first_rows {
                        for i in 0..info.sheet.names.len() {
                            let cell = row.get(i).map_or("", String::as_str);
                            ui.label(if cell.is_empty() { "–" } else { cell });
                        }
                        ui.end_row();
                    }
                });
        });
}
