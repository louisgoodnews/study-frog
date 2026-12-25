use super::*;
use crate::view::help::{tr, tr_lang, tr_lang_args};
use crate::view::search_focus as sf;

/// The matches for the search text, in a list under the field.
pub fn search_results(state: &State, ui: &mut egui::Ui, field: Rect, out: &mut Vec<Msg>) {
    let query = state.chrome.search.trim();
    if query.is_empty() {
        return;
    }
    let lang = &state.lang;
    let pos = field.left_bottom() + egui::vec2(0.0, 4.0);
    let rect = popup(ui, "navbar-search", pos, field.width(), |ui| {
        let mut open = |ui: &mut egui::Ui, text: String, tip: &str, uid| {
            if ui.button(text).on_hover_text(tip).clicked() {
                out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
                out.push(Msg::Chrome(ChromeMsg::SearchClear));
            }
        };
        let stack = crate::item_look::stack_by_key(state, query);
        if let Some(s) = stack {
            let text = tr_lang_args(lang, "ui-misc-search-stack", &[("title", &s.title)]);
            open(ui, text, &tr_lang(lang, "ui-misc-search-stack-hint"), s.uid);
        }
        if state.chrome.results.is_empty() && state.chrome.pdf_results.is_empty() && stack.is_none()
        {
            let empty_args = [("query", query)];
            ui.weak(tr_lang_args(lang, "ui-misc-search-empty", &empty_args));
        }
        let item_tip = tr_lang(lang, "ui-misc-search-item-hint");
        for item in &state.chrome.results {
            let p = [("kind", item_kind_name(item.kind)), ("title", &item.title)];
            let text = tr_lang_args(lang, "ui-misc-search-item", &p);
            open(ui, text, &item_tip, item.uid);
        }
        pdf_hits(state, ui, out);
    });
    if dismissed(ui, rect, field) {
        out.push(Msg::Chrome(ChromeMsg::SearchClear));
    }
}

/// PDFs and pages that match the search, under the items.
pub(in super::super) fn pdf_hits(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let tip = tr_lang(lang, "ui-misc-search-pdf-hint");
    for hit in &state.chrome.pdf_results {
        let name = crate::pdf_names::label(&hit.path, &hit.title);
        let label = match hit.page {
            Some(p) => {
                let page = p.to_string();
                let head = tr_lang_args(
                    lang,
                    "ui-misc-search-pdf-page",
                    &[("name", &name), ("page", &page)],
                );
                format!("{head}\n{}", hit.snippet)
            }
            None => tr_lang_args(lang, "ui-misc-search-pdf", &[("name", &name)]),
        };
        if ui.button(label).on_hover_text(tip.as_ref()).clicked() {
            let page = hit.page.map_or(0, |p| p - 1);
            out.push(Msg::Pdf(PdfMsg::Open(hit.path.clone(), page)));
            out.push(Msg::Chrome(ChromeMsg::SearchClear));
        }
    }
}

/// The search field of `width`, then Create, and Import unless `narrow`. A narrow header gives Create its width
/// at the right edge and the search field the room that is left.
pub fn search_cluster(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    width: f32,
    narrow: bool,
) {
    if narrow {
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            create_button(ui, out);
            let room = ui.available_width().max(40.0);
            search_field(state, ui, out, room);
        });
        return;
    }
    search_field(state, ui, out, width);
    create_button(ui, out);
    import_button(state, ui, out);
}

/// Create a new item: the button after the search field.
pub(in super::super) fn create_button(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    // The view below owns the one accent-filled action; Create stays findable by its accent label.
    let create = kit::quiet_button(ui, &tr("ui-misc-search-create"))
        .on_hover_text(tr("ui-misc-search-create-hint"));
    if create.clicked() {
        out.push(Msg::Modal(ModalMsg::OpenCreate));
    }
}

/// Import, which opens the transfer dialog on its Import tab.
pub(in super::super) fn import_button(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let import = kit::quiet_button(ui, &tr_lang(&state.lang, "ui-misc-search-import"))
        .on_hover_text(import_tip(&state.lang));
    if import.clicked() {
        out.push(Msg::Library(LibraryMsg::Transfer(TransferMsg::Open(
            Tab::Import,
            import_scope(state),
        ))));
    }
}

/// The search field of `width`, with its matches under it.
pub(in super::super) fn search_field(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    width: f32,
) {
    let mut text = state.chrome.search.clone();
    let field = ui.add(
        TextEdit::singleline(&mut text)
            .id(sf::top_bar_id())
            .hint_text(tr_lang(&state.lang, "ui-misc-search-top-bar"))
            .desired_width(width),
    );
    if sf::top_bar_wanted(ui.ctx()) {
        field.request_focus();
    }
    sf::track(ui.ctx(), &field, sf::TOP_BAR);
    field.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, sf::TOP_BAR));
    if text != state.chrome.search {
        out.push(Msg::Chrome(ChromeMsg::SearchEdited(text)));
    }
    if field.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
        out.push(Msg::Chrome(ChromeMsg::SearchClear));
    }
    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    let stack = crate::item_look::stack_by_key(state, &state.chrome.search).map(|s| s.uid);
    if let (true, Some(uid)) = (enter, stack.or(state.chrome.results.first().map(|r| r.uid))) {
        out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
        out.push(Msg::Chrome(ChromeMsg::SearchClear));
    }
    search_results(state, ui, field.rect, out);
}
