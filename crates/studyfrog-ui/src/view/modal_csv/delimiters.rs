use super::*;
use crate::model::ui_language::{LangState, label};

/// The field delimiters offered in the CSV import dialog, with their catalogue keys.
pub(in super::super) const DELIMITERS: [(char, &str); 4] = [
    (',', "ui-modals-csv-delim-comma"),
    (';', "ui-modals-csv-delim-semicolon"),
    ('\t', "ui-modals-csv-delim-tab"),
    ('|', "ui-modals-csv-delim-bar"),
];

/// The most CSV import problems the dialog lists before it only counts the rest.
pub(in super::super) const SHOWN_PROBLEMS: usize = 50;

/// Pushes a CSV import change onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, c: CsvChange) {
    out.push(Msg::Library(LibraryMsg::Transfer(TransferMsg::Csv(c))));
}

/// Returns the catalogue key of a delimiter character, or `"ui-modals-csv-delim-other"` when it has none.
pub(in super::super) fn delimiter_key(d: char) -> &'static str {
    DELIMITERS
        .iter()
        .find(|(c, _)| *c == d)
        .map_or("ui-modals-csv-delim-other", |(_, k)| *k)
}

/// Draws the combo box that picks which CSV column fills a field, and sends the choice.
pub(in super::super) fn column_menu(
    info: &CsvInfo,
    lang: &LangState,
    ui: &mut egui::Ui,
    (role, label_key): (Role, &str),
    out: &mut Vec<Msg>,
) {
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
    let none = label(lang, "ui-modals-csv-col-none");
    let shown = current
        .and_then(|i| info.sheet.names.get(i))
        .map_or(none.as_ref(), String::as_str);
    ComboBox::from_label(label(lang, label_key))
        .selected_text(shown)
        .show_ui(ui, |ui| {
            if optional
                && ui
                    .selectable_label(current.is_none(), none.as_ref())
                    .clicked()
            {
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
pub(in super::super) fn choices(
    info: &CsvInfo,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| format_choices(info, lang, ui, out));
    ui.add_space(8.0);
    ui.label(RichText::new(label(lang, "ui-modals-csv-col-mapping")).strong());
    ui.horizontal_wrapped(|ui| {
        for pair in [
            (Role::Front, "ui-modals-front"),
            (Role::Back, "ui-modals-back"),
            (Role::Title, "ui-modals-title"),
            (Role::Tags, "ui-modals-tags"),
            (Role::Stack, "ui-modals-kind-stack"),
            (Role::Kind, "ui-modals-csv-col-kind"),
            (Role::AlsoIn, "ui-modals-csv-col-also-in"),
        ] {
            column_menu(info, lang, ui, pair, out);
            ui.add_space(6.0);
        }
    });
    ui.add_space(6.0);
}

/// Draws the delimiter, encoding and header choices of the CSV import.
pub(in super::super) fn format_choices(
    info: &CsvInfo,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let s = &info.sheet;
    let l = |k| label(lang, k);
    ComboBox::from_label(l("ui-modals-csv-delimiter"))
        .selected_text(l(delimiter_key(s.delimiter)))
        .show_ui(ui, |ui| {
            for (c, key) in DELIMITERS {
                if ui.selectable_label(s.delimiter == c, l(key)).clicked() {
                    send(out, CsvChange::Delimiter(Some(c)));
                }
            }
        });
    ui.add_space(8.0);
    let enc_key = if s.latin1 {
        "ui-modals-csv-enc-latin1"
    } else {
        "ui-modals-csv-enc-utf8"
    };
    ComboBox::from_label(l("ui-modals-csv-encoding"))
        .selected_text(l(enc_key))
        .show_ui(ui, |ui| {
            for (latin1, key) in [
                (false, "ui-modals-csv-enc-utf8"),
                (true, "ui-modals-csv-enc-latin1"),
            ] {
                if ui.selectable_label(s.latin1 == latin1, l(key)).clicked() {
                    send(out, CsvChange::Latin1(Some(latin1)));
                }
            }
        });
    ui.add_space(8.0);
    let mut header = s.header;
    if ui
        .checkbox(&mut header, l("ui-modals-csv-header"))
        .changed()
    {
        send(out, CsvChange::Header(Some(header)));
    }
}
