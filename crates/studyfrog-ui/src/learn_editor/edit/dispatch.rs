//! Applies one learn-editor message to the editor and says what effect, if any, it asks for. Pure.

use crate::learn_editor::{LearnEditor, LearnEffect, LearnMsg, new_editor};

use super::nodes::{add_node, pos_of, remove_node};
use super::wires::{add_wire, remove_wire};
use super::{layout_of, refresh};

/// Applies one message to the editor and returns the effects it asks the executor to run.
pub(crate) fn apply(e: &mut LearnEditor, msg: LearnMsg) -> Vec<LearnEffect> {
    match msg {
        LearnMsg::Open | LearnMsg::Start | LearnMsg::Started(_) => {}
        LearnMsg::ShowReport => match e.file.as_deref() {
            Some(file) => {
                return vec![LearnEffect::Report(
                    file.trim_end_matches(".toml").to_owned(),
                )];
            }
            None => e.notice = Some("Save the mode before its report can be read.".to_owned()),
        },
        LearnMsg::Reported(Ok(report)) => e.report = Some(report),
        LearnMsg::Reported(Err(why)) => {
            e.notice = Some(format!("Could not read the report: {why}"))
        }
        LearnMsg::Listed(Ok(names)) => e.modes = names,
        LearnMsg::Listed(Err(why)) => e.notice = Some(format!("Could not list the modes: {why}")),
        LearnMsg::Pick(file) => return vec![LearnEffect::Load(file)],
        LearnMsg::Loaded(Ok((file, graph, layout))) => {
            e.file = Some(file);
            e.graph = graph;
            e.layout = layout;
            e.selected = None;
            e.selected_wire = None;
            e.connecting = false;
            e.report = None;
            e.notice = None;
            refresh(e);
        }
        LearnMsg::Loaded(Err(why)) => e.notice = Some(format!("Could not open the mode: {why}")),
        LearnMsg::NewMode => {
            let modes = std::mem::take(&mut e.modes);
            *e = LearnEditor {
                modes,
                ..new_editor()
            };
        }
        LearnMsg::Name(name) => {
            e.graph.name = name;
            refresh(e);
        }
        LearnMsg::Kind(kind) => e.kind = kind,
        LearnMsg::Label(label) => e.label = label,
        LearnMsg::AddNode => add_node(e, None),
        LearnMsg::RemoveNode(id) => remove_node(e, &id),
        LearnMsg::From(id) => e.from = id,
        LearnMsg::To(id) => e.to = id,
        LearnMsg::When(when) => e.when = when,
        LearnMsg::AddWire => add_wire(e),
        LearnMsg::RemoveWire(i) => remove_wire(e, i),
        LearnMsg::ClickNode(id) => {
            if e.connecting {
                // The first click starts the wire, the second ends it; the condition is the one chosen in the form.
                if e.from.is_empty() {
                    e.from = id;
                } else {
                    e.to = id;
                    add_wire(e);
                    e.from.clear();
                    e.to.clear();
                }
            } else {
                e.selected = Some(id);
                e.selected_wire = None;
            }
        }
        LearnMsg::ClickWire(i) => {
            if !e.connecting && i < e.graph.edges.len() {
                e.selected_wire = Some(i);
                e.selected = None;
            }
        }
        LearnMsg::MoveBy(id, dx, dy) => {
            let [x, y] = pos_of(e, &id);
            e.layout.insert(id, [(x + dx).max(0.0), (y + dy).max(0.0)]);
        }
        LearnMsg::PlaceAt(x, y) => {
            if !e.connecting {
                e.selected_wire = None;
                add_node(e, Some([x.max(0.0), y.max(0.0)]));
            }
        }
        LearnMsg::ToggleConnect => {
            e.connecting = !e.connecting;
            e.from.clear();
            e.to.clear();
        }
        LearnMsg::DeleteSelected => {
            if let Some(i) = e.selected_wire {
                remove_wire(e, i);
            } else if let Some(id) = e.selected.clone() {
                remove_node(e, &id);
            }
        }
        LearnMsg::Save => {
            if e.reasons.is_empty() {
                return vec![LearnEffect::Save(Box::new(e.graph.clone()), layout_of(e))];
            }
            e.notice = Some("Not saved: fix the points listed below first.".to_owned());
        }
        LearnMsg::Saved(Ok(name)) => {
            e.notice = Some(format!("Saved as {name}."));
            e.file = Some(name);
            return vec![LearnEffect::List];
        }
        LearnMsg::Saved(Err(why)) => e.notice = Some(format!("Not saved: {why}")),
    }
    Vec::new()
}
