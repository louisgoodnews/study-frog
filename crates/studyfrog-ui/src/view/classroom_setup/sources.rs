//! The stacks and PDFs a classroom session can teach from.

use eframe::egui::{self, ScrollArea};
use studyfrog_core::classroom::{SourceKind, SourceRef};
use studyfrog_service::classroom_material::pdf_source_uid;

use super::send;
use crate::classroom_types::ClassroomMsg;
use crate::classroom_ui::is_chosen;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;

/// The stacks and PDFs to tick. Notes are not offered yet.
pub(super) fn sources(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let chosen = &state.classroom.sources;
    ScrollArea::vertical()
        .id_salt("classroom-sources")
        .max_height(180.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let stacks = state.vault.iter().flat_map(|v| v.overview.stacks.iter());
            for stack in stacks {
                let source = SourceRef {
                    kind: SourceKind::Stack,
                    uid: stack.uid,
                };
                let mut on = is_chosen(chosen, source.kind, source.uid);
                if ui.checkbox(&mut on, &stack.title).changed() {
                    send(out, ClassroomMsg::ToggleSource(source));
                }
            }
            for row in &state.pdf_library.rows {
                let source = SourceRef {
                    kind: SourceKind::Pdf,
                    uid: pdf_source_uid(&row.path),
                };
                let mut on = is_chosen(chosen, source.kind, source.uid);
                if ui.checkbox(&mut on, &row.path).changed() {
                    send(out, ClassroomMsg::ToggleSource(source));
                }
            }
            let none_yet = state.pdf_library.rows.is_empty()
                && state.vault.iter().all(|v| v.overview.stacks.is_empty());
            if none_yet {
                ui.weak(label(&state.lang, "ui-agent-classroom-setup-no-sources"));
            }
        });
}
