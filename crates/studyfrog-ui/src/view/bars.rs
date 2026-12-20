//! The status bar.
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;

use eframe::egui::{self, Panel};

use crate::msg::Msg;
use crate::state::{NoticeKind, State};

/// The height of the status bar: the row of the notice or the vault size, as the English layout draws it.
const STATUS_HEIGHT: f32 = 35.0;

/// The latest notice with a dismiss button, or the size of the vault when there is none.
pub fn status(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let rtl = crate::view::mirror::on(state);
    Panel::bottom("status").show(ui, |ui| {
        // A mirrored child does not count toward the panel's height, so the bar keeps its own.
        ui.set_min_height(STATUS_HEIGHT);
        let mut mirrored = crate::view::mirror::child(ui, rtl);
        let ui = mirrored.as_mut().unwrap_or(ui);
        ui.horizontal(|ui| match &state.notice {
            Some(n) => {
                let color = match n.kind {
                    NoticeKind::Info => ui.visuals().text_color(),
                    NoticeKind::Error => ui.visuals().error_fg_color,
                };
                ui.colored_label(color, &n.text);
                if let Some((_, uid)) = state.notice_link.as_ref().filter(|(t, _)| *t == n.text)
                    && ui
                        .button("Open")
                        .on_hover_text("Opens the item this notice is about.")
                        .clicked()
                {
                    out.push(Msg::Browse(MsgBrowse::OpenItem(*uid)));
                }
                if ui
                    .button("Dismiss")
                    .on_hover_text("Hides this message.")
                    .clicked()
                {
                    out.push(Msg::Vault(MsgVault::DismissNotice));
                }
            }
            None => {
                let text = state
                    .vault
                    .as_ref()
                    .map_or("No vault open".to_owned(), |v| {
                        let items: usize = v
                            .overview
                            .stacks
                            .iter()
                            .map(|s| s.notes + s.cards + s.questions)
                            .sum();
                        format!(
                            "{} stacks · {} items",
                            v.overview.stacks.len(),
                            items + v.overview.inbox_items
                        )
                    });
                ui.weak(text);
            }
        });
    });
}
