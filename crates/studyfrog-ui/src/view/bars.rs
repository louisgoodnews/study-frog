//! The status bar.
use crate::model::ui_language::label;
use crate::msg::{Msg, MsgBrowse, MsgImport, MsgVault};
use crate::view::help::{tr_lang, tr_lang_args};

use eframe::egui::{self, Panel};

use crate::state::{NoticeKind, State};

/// The latest notice with a dismiss button, or the size of the vault when there is none.
pub fn status(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let rtl = crate::view::mirror::on(state);
    Panel::bottom("status").show(ui, |ui| {
        crate::view::mirror::within(ui, rtl, |ui| {
            ui.horizontal(|ui| match &state.notice {
                Some(n) => {
                    let color = match n.kind {
                        NoticeKind::Info => ui.visuals().text_color(),
                        NoticeKind::Error => ui.visuals().error_fg_color,
                    };
                    ui.colored_label(color, &n.text);
                    if let Some((_, uid)) = state.notice_link.as_ref().filter(|(t, _)| *t == n.text)
                        && ui
                            .button(tr_lang(&state.lang, "ui-misc-status-open"))
                            .on_hover_text(tr_lang(&state.lang, "ui-misc-status-open-hint"))
                            .clicked()
                    {
                        out.push(Msg::Browse(MsgBrowse::OpenItem(*uid)));
                    }
                    if state.editor.is_some()
                        && state.picture_edit.pending_edited_picture.is_some()
                        && ui
                            .button(label(&state.lang, "picture-use-copy").as_ref())
                            .on_hover_text(label(&state.lang, "picture-use-copy-hint").as_ref())
                            .clicked()
                    {
                        out.push(Msg::Import(MsgImport::UseEditedCopy));
                    }
                    if ui
                        .button(tr_lang(&state.lang, "ui-misc-status-dismiss"))
                        .on_hover_text(tr_lang(&state.lang, "ui-misc-status-dismiss-hint"))
                        .clicked()
                    {
                        out.push(Msg::Vault(MsgVault::DismissNotice));
                    }
                }
                None => {
                    let text = state.vault.as_ref().map_or_else(
                        || tr_lang(&state.lang, "ui-misc-status-no-vault").into_owned(),
                        |v| {
                            let items: usize = v
                                .overview
                                .stacks
                                .iter()
                                .map(|s| s.notes + s.cards + s.questions)
                                .sum();
                            let stacks = v.overview.stacks.len().to_string();
                            let total = (items + v.overview.inbox_items).to_string();
                            tr_lang_args(
                                &state.lang,
                                "ui-misc-status-vault-counts",
                                &[("stacks", &stacks), ("items", &total)],
                            )
                        },
                    );
                    ui.weak(text);
                }
            });
        });
    });
}
