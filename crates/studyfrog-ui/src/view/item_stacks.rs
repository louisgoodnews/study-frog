//! The stacks an item belongs to: its primary stack and the stacks that reference it,
//! with add and remove, and the schedule, due date and familiarity of each (ADR 0011, TASK-0213).
use crate::msg::MsgEditor;

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_md::doc::Doc;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::fam_refs::RefView;
use studyfrog_store::overview::StackRow;

use crate::editor::Editor;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::{EditAction, Msg};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

#[path = "item_stacks_menu.rs"]
mod menu;

/// Returns the folder that holds a path, or an empty string for a path at the top level.
fn primary_folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(f, _)| f)
}

/// Finds the stack whose folder is the primary folder of the path.
fn find_primary<'a>(stacks: &'a [StackRow], path: &str) -> Option<&'a StackRow> {
    let folder = primary_folder(path);
    stacks.iter().find(|s| s.folder == folder)
}

/// Formats the schedule, due date and familiarity of a reference, showing dashes when they are unknown.
fn ref_metrics(lang: &LangState, view: Option<&RefView>) -> (String, String, String) {
    let Some(r) = view else {
        return ("–".to_owned(), "–".to_owned(), "–".to_owned());
    };
    let sched = r.stability.map_or("–".to_owned(), |s| {
        label_args(
            lang,
            "ui-items-stacks-days",
            &[("days", &format!("{s:.1}"))],
        )
    });
    let due = r.due_ms.map_or("–".to_owned(), |ms| {
        format_date(date_from_days(ms.div_euclid(86_400_000)))
    });
    let fam = r.percent.map_or("–".to_owned(), |p| format!("{p} %"));
    (sched, due, fam)
}

/// Formats the summary metrics line for a stack or reference.
fn metrics_line(lang: &LangState, sched: &str, due: &str, fam: &str) -> String {
    label_args(
        lang,
        "ui-items-stacks-metrics",
        &[("schedule", sched), ("due", due), ("familiarity", fam)],
    )
}

/// The Stacks card on the item page.
pub fn card(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if matches!(e.doc, Doc::Stack(_)) {
        return;
    }
    let Some(vault) = &state.vault else { return };
    let lang = &state.lang;
    kit::section(ui, &label(lang, "ui-items-stacks-heading"));
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let p = palette_of(ui);
        let stacks = &vault.overview.stacks;
        let p_stack = find_primary(stacks, &e.path);
        let p_title = p_stack.map_or_else(
            || label(lang, "ui-items-inbox").into_owned(),
            |s| s.title.clone(),
        );

        let p_view = e
            .curve
            .as_ref()
            .and_then(|c| c.references.iter().find(|r| r.primary));
        let (sched, due, fam) = ref_metrics(lang, p_view);

        ui.horizontal(|ui| {
            ui.label(RichText::new(&p_title).strong());
            kit::pill(ui, &label(lang, "ui-items-stacks-primary"), p.accent);
        });
        ui.weak(metrics_line(lang, &sched, &due, &fam));
        ui.separator();

        let refs = &e.form.referenced_by;
        if refs.is_empty() {
            ui.weak(label(lang, "ui-items-stacks-no-refs"));
        }
        for id in refs {
            let matching_stack = stacks.iter().find(|s| format_ulid(s.uid) == *id);
            let title = matching_stack
                .map(|s| s.title.clone())
                .unwrap_or_else(|| id.clone());

            let r_view = e.curve.as_ref().and_then(|c| {
                c.references
                    .iter()
                    .find(|r| !r.primary && format_ulid(r.stack) == *id)
            });
            let (r_sched, r_due, r_fam) = ref_metrics(lang, r_view);

            ui.horizontal(|ui| {
                ui.label(RichText::new(&title).strong());
                kit::pill(ui, &label(lang, "ui-items-stacks-referenced"), p.border);
                let remove_label =
                    label_args(lang, "ui-items-stacks-remove-a11y", &[("title", &title)]);
                let r = ui
                    .small_button(label(lang, "ui-items-stacks-remove"))
                    .on_hover_text(label(lang, "ui-items-stacks-remove-hint"));
                r.widget_info(|| WidgetInfo::labeled(Role::Button, true, remove_label.clone()));
                if r.clicked() {
                    out.push(Msg::Editor(MsgEditor::Edit(EditAction::RemoveReference(
                        id.clone(),
                    ))));
                }
            });
            ui.weak(metrics_line(lang, &r_sched, &r_due, &r_fam));
        }

        ui.add_space(4.0);
        menu::add_menu(lang, stacks, p_stack, refs, ui, out);
    });
}
