//! The toolbar of an editor: the mode switch, the formatting buttons and the picture button.

use eframe::egui::{self, Id, Role, TextEdit, WidgetInfo, text::CCursor, text::CCursorRange};

use super::Mode;
use crate::image_ui::ImageTarget;
use crate::md_edit::{Cmd, apply_cmd};
use crate::msg::{Msg, MsgImport};
use crate::view::games::{ui_text, ui_text_args};
use studyfrog_md::hue::{HUES, hue_name};

/// The formatting buttons of the Markdown toolbar, each with its `ui-editor-md-tool-<slug>` suffix.
const TOOLS: [(Cmd, &str); 14] = [
    (Cmd::Bold, "bold"),
    (Cmd::Italic, "italic"),
    (Cmd::Underline, "underline"),
    (Cmd::Strike, "strike"),
    (Cmd::Code, "code"),
    (Cmd::Heading, "heading"),
    (Cmd::Bullet, "bullet"),
    (Cmd::Numbered, "numbered"),
    (Cmd::Quote, "quote"),
    (Cmd::Link, "link"),
    (Cmd::WikiLink, "wikilink"),
    (Cmd::Table, "table"),
    (Cmd::Rule, "rule"),
    (Cmd::Cloze(false), "cloze"),
];

/// Attaches an accessible label from the `ui-editor-md-<key>` catalogue entry to a button response.
fn a11y(r: &egui::Response, key: &str, p: &[(&str, &str)]) {
    let s = ui_text_args(&format!("ui-editor-md-{key}"), p);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, s.clone()));
}

/// Draws the Markdown toolbar with the Write and Preview switch and the formatting buttons, and returns the edited text and its new selection when a button changed it.
pub(super) fn toolbar(
    ui: &mut egui::Ui,
    (name, text_id): (&str, Id),
    mode_id: Id,
    mode: Mode,
    (text, image, out): (&str, Option<ImageTarget>, &mut Vec<Msg>),
) -> Option<(String, (usize, usize))> {
    let mut edited = None;
    ui.horizontal_wrapped(|ui| {
        for (m, k) in [(Mode::Write, "write"), (Mode::Preview, "preview")] {
            let lbl = ui_text(&format!("ui-editor-md-mode-{k}"));
            let r = ui.selectable_label(mode == m, &lbl);
            let low = lbl.to_lowercase();
            a11y(&r, "mode-a11y", &[("name", name), ("mode", &low)]);
            if r.clicked() {
                ui.data_mut(|d| d.insert_temp(mode_id, m));
            }
        }
        if mode != Mode::Preview {
            // Split is a secondary choice: the rendering goes under the text, which keeps its measure.
            let split = mode == Mode::Split;
            let r = ui
                .selectable_label(split, ui_text("ui-editor-md-mode-split"))
                .on_hover_text(ui_text("ui-editor-md-mode-split-hint"));
            a11y(&r, "mode-split-a11y", &[("name", name)]);
            if r.clicked() {
                let next = if split { Mode::Write } else { Mode::Split };
                ui.data_mut(|d| d.insert_temp(mode_id, next));
            }
        }
        if mode == Mode::Preview {
            return;
        }
        ui.separator();
        for (cmd, slug) in TOOLS {
            let lbl = ui_text(&format!("ui-editor-md-tool-{slug}"));
            let tip = ui_text(&format!("ui-editor-md-tool-{slug}-hint"));
            let r = ui.small_button(&lbl).on_hover_text(&tip);
            a11y(&r, "tool-a11y", &[("tip", &tip), ("name", name)]);
            if r.on_hover_text(&tip).clicked() {
                edited = Some(apply_cmd(text, selection(ui, text_id, text), cmd));
            }
        }
        ui.menu_button(ui_text("ui-editor-md-colour"), |ui| {
            let hint = ui_text("ui-editor-md-colour-item-hint");
            for hue in HUES {
                let lbl = hue_name(hue);
                let r = ui.button(lbl).on_hover_text(&hint);
                a11y(&r, "colour-a11y", &[("colour", lbl), ("name", name)]);
                if r.clicked() {
                    edited = Some(apply_cmd(
                        text,
                        selection(ui, text_id, text),
                        Cmd::Color(hue),
                    ));
                    ui.close();
                }
            }
        })
        .response
        .on_hover_text(ui_text("ui-editor-md-colour-hint"));
        let macros = ui
            .menu_button("{ }", |ui| {
                ui.weak(ui_text("ui-editor-md-macros-intro"));
                for m in crate::md_macros::MACROS {
                    ui.label(format!("{}: {}", m.usage, ui_text(m.help)));
                }
            })
            .response
            .on_hover_text(ui_text("ui-editor-md-macros-hint"));
        a11y(&macros, "macros-a11y", &[("name", name)]);
        if let Some(target) = image {
            let r = ui
                .small_button(ui_text("ui-editor-md-picture"))
                .on_hover_text(ui_text("ui-editor-md-picture-hint"));
            a11y(&r, "picture-a11y", &[("name", name)]);
            if r.on_hover_text(ui_text("ui-editor-md-picture-file-hint"))
                .clicked()
            {
                out.push(Msg::Import(MsgImport::PickImage(target)));
            }
        }
    });
    edited
}

/// The selected characters of the text field (the end of the text when it has no cursor yet).
fn selection(ui: &egui::Ui, text_id: Id, text: &str) -> (usize, usize) {
    TextEdit::load_state(ui.ctx(), text_id)
        .and_then(|s| s.cursor.char_range())
        .map_or((text.chars().count(), text.chars().count()), |r| {
            (r.primary.index.into(), r.secondary.index.into())
        })
}

/// Selects the given character range in the text field and gives it focus.
pub(super) fn set_selection(ui: &egui::Ui, text_id: Id, (a, b): (usize, usize)) {
    if let Some(mut state) = TextEdit::load_state(ui.ctx(), text_id) {
        state
            .cursor
            .set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
        state.store(ui.ctx(), text_id);
    }
    ui.ctx().memory_mut(|m| m.request_focus(text_id));
}
