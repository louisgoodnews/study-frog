//! The Sub-stacks tab: the stacks inside this one as a tree that folds, each with status, progress, due date and familiarity.
use crate::msg::MsgBrowse;

use eframe::egui::{self, Id};
use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_core::status::status_label;
use studyfrog_service::stack_summary::SubStack;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::{Selection, State};

/// Returns the id under which the open state of a sub-stack's children is kept.
fn fold_id(folder: &str) -> Id {
    Id::unique(("stack-fold", folder))
}

/// Summarises a sub-stack in one line: its status, how many items are done, its due date and its familiarity.
fn line(lang: &LangState, sub: &SubStack) -> String {
    let due = sub.due_day.map_or_else(
        || label(lang, "ui-items-tree-no-due").into_owned(),
        |d| {
            label_args(
                lang,
                "ui-items-tree-due",
                &[("date", &format_date(date_from_days(d)))],
            )
        },
    );
    let fam = sub.percent.map_or_else(
        || label(lang, "ui-items-summary-no-history").into_owned(),
        |p| {
            label_args(
                lang,
                "ui-items-summary-familiarity",
                &[("percent", &p.to_string())],
            )
        },
    );
    label_args(
        lang,
        "ui-items-tree-line",
        &[
            ("status", status_label(sub.status)),
            ("done", &sub.done.to_string()),
            ("total", &sub.total.to_string()),
            ("due", &due),
            ("familiarity", &fam),
        ],
    )
}

/// Draws one row of the stack tree with a fold button when it has children, a link to the sub-stack and its summary.
fn row(lang: &LangState, tree: &[SubStack], i: usize, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let sub = &tree[i];
    let has_children = tree.get(i + 1).is_some_and(|n| n.depth > sub.depth);
    ui.horizontal(|ui| {
        ui.add_space(16.0 * (sub.depth - 1) as f32);
        if has_children {
            let id = fold_id(&sub.folder);
            let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true);
            let action_key = if open {
                "ui-items-tree-fold"
            } else {
                "ui-items-tree-unfold"
            };
            let action = label(lang, action_key);
            let name = label_args(
                lang,
                "ui-items-tree-toggle-a11y",
                &[("action", &action), ("title", &sub.title)],
            );
            if ui
                .small_button(name)
                .on_hover_text(label(lang, "ui-items-tree-toggle-hint"))
                .clicked()
            {
                ui.data_mut(|d| d.insert_temp(id, !open));
            }
        }
        if ui
            .link(&sub.title)
            .on_hover_text(label(lang, "ui-items-open-substack-hint"))
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
                sub.folder.clone(),
            ))));
        }
        ui.weak(line(lang, sub));
    });
}

/// The tab.
pub fn draw(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let held = state
        .library
        .stack_view
        .summary
        .as_ref()
        .filter(|(f, _, _)| f == folder);
    let Some((_, _, s)) = held else {
        ui.label(label(lang, "ui-items-tree-loading"));
        return;
    };
    if s.tree.is_empty() {
        ui.weak(label(lang, "ui-items-tree-empty"));
        return;
    }
    let mut hidden_below: Option<usize> = None;
    for i in 0..s.tree.len() {
        let depth = s.tree[i].depth;
        if hidden_below.is_some_and(|d| depth > d) {
            continue;
        }
        hidden_below = None;
        row(lang, &s.tree, i, ui, out);
        let id = fold_id(&s.tree[i].folder);
        if !ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(true) {
            hidden_below = Some(depth);
        }
    }
}
