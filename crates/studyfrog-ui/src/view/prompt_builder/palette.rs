//! The palette of the Builder (EPIC-095 slice 4): the content a new node takes (a library prompt or the user's own text)
//! and the buttons that add a node of each kind. The choice is kept in the egui memory, not in the graph.

use std::collections::BTreeMap;

use eframe::egui;
use studyfrog_core::prompt_graph::{NodeKind, NodeSource, SourceRule};
use studyfrog_service::prompts::PROMPTS;

use super::labels::{kind_text, rule_key};
use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::prompt_edit::EditMsg;
use crate::prompts_ui::PromptsMsg;

/// The file types a condition can test, in the order the choice lists them.
const RULES: [SourceRule; 5] = [
    SourceRule::Code,
    SourceRule::Markdown,
    SourceRule::Pdf,
    SourceRule::Csv,
    SourceRule::Other,
];

/// The choices of the palette: the library prompt (by index in `PROMPTS`), the typed text, whether the text is used,
/// and the file type a condition tests (by index in `RULES`).
#[derive(Debug, Clone, Default)]
pub struct Draft {
    /// Index of the library prompt in `PROMPTS`.
    pub library: usize,
    /// The text typed for an own-text node.
    pub text: String,
    /// True when new nodes take the typed text, false when they take the library prompt.
    pub own_text: bool,
    /// Index of the file type in `RULES`.
    pub rule: usize,
}

/// Shows the palette: the content choice, then one button per kind and the file-type choice of a condition.
pub fn show(ui: &mut egui::Ui, lang: &LangState, out: &mut Vec<Msg>) {
    let id = ui.scope_id().with("prompt_builder_draft");
    let mut draft = ui.data(|d| d.get_temp::<Draft>(id)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label(label(lang, "graph-edit-add").into_owned());
        ui.selectable_value(
            &mut draft.own_text,
            false,
            label(lang, "graph-edit-source-library").into_owned(),
        );
        ui.selectable_value(
            &mut draft.own_text,
            true,
            label(lang, "graph-edit-source-blank").into_owned(),
        );
    });
    ui.horizontal(|ui| {
        if draft.own_text {
            let hint = label(lang, "graph-edit-blank-hint").into_owned();
            ui.add(egui::TextEdit::singleline(&mut draft.text).hint_text(hint));
        } else {
            let current = PROMPTS.get(draft.library).map_or("", |p| p.id);
            egui::ComboBox::from_id_salt(id.with("library"))
                .selected_text(current)
                .show_ui(ui, |ui| {
                    for (i, p) in PROMPTS.iter().enumerate() {
                        ui.selectable_value(&mut draft.library, i, p.id);
                    }
                });
        }
    });
    ui.horizontal(|ui| {
        for kind in [NodeKind::Trigger, NodeKind::Action, NodeKind::Task] {
            let hint = label(lang, "graph-edit-add-hint").into_owned();
            if ui.button(kind_text(lang, kind)).on_hover_text(hint).clicked() {
                out.push(add(kind, source_of(&draft)));
            }
        }
    });
    ui.horizontal(|ui| {
        let rule = RULES.get(draft.rule).copied().unwrap_or(SourceRule::Other);
        egui::ComboBox::from_id_salt(id.with("rule"))
            .selected_text(label(lang, rule_key(rule)).into_owned())
            .show_ui(ui, |ui| {
                for (i, r) in RULES.iter().enumerate() {
                    ui.selectable_value(&mut draft.rule, i, label(lang, rule_key(*r)).into_owned());
                }
            });
        let hint = label(lang, "graph-edit-add-condition-hint").into_owned();
        if ui.button(kind_text(lang, NodeKind::Condition)).on_hover_text(hint).clicked() {
            out.push(add(NodeKind::Condition, NodeSource::Rule(rule)));
        }
    });
    ui.data_mut(|d| d.insert_temp(id, draft));
}

/// The content a node takes from the palette: the typed text, or the library prompt chosen.
fn source_of(draft: &Draft) -> NodeSource {
    if draft.own_text {
        return NodeSource::Blank(draft.text.clone());
    }
    let id = PROMPTS.get(draft.library).map_or("", |p| p.id);
    NodeSource::Library {
        id: id.to_owned(),
        picks: BTreeMap::new(),
    }
}

/// The message that adds a node of this kind and content.
fn add(kind: NodeKind, source: NodeSource) -> Msg {
    Msg::Prompts(PromptsMsg::Edit(EditMsg::Add { kind, source }))
}
