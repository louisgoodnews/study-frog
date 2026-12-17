use super::*;

/// What happened in the editor.
#[derive(Debug, Clone, PartialEq)]
pub enum LearnMsg {
    /// The editor was opened from the setup screen.
    Open,
    /// The stored modes were listed (or not).
    Listed(Result<Vec<String>, String>),
    /// A stored mode was chosen in the list.
    Pick(String),
    /// A stored mode was read (or not): its file name, graph and canvas layout.
    Loaded(Result<(String, LearnGraph, Layout), String>),
    /// "New mode" was pressed.
    NewMode,
    /// The mode's name was edited.
    Name(String),
    /// The kind of the next node was chosen.
    Kind(NodeKind),
    /// The label of the next node was edited.
    Label(String),
    /// "Add node" was pressed.
    AddNode,
    /// A node was removed, with its wires.
    RemoveNode(String),
    /// The start of the next wire was chosen.
    From(String),
    /// The end of the next wire was chosen.
    To(String),
    /// The condition of the next wire was chosen (empty for a plain wire).
    When(String),
    /// "Add wire" was pressed.
    AddWire,
    /// A wire was removed (by its place in the list).
    RemoveWire(usize),
    /// "Save" was pressed.
    Save,
    /// The mode was saved (under this file name), or not.
    Saved(Result<String, String>),
    /// "Start a run" was pressed: run the saved copy of the open mode.
    Start,
    /// "Show report" was pressed: read the custom report of the open mode.
    ShowReport,
    /// The custom report was read (or not).
    Reported(Result<studyfrog_store::learn_report::ModeReport, String>),
    /// A node was clicked on the canvas: selected, or joined to the wire being drawn in connect mode.
    ClickNode(String),
    /// A node was dragged on the canvas, by this many points.
    MoveBy(String, f32, f32),
    /// Empty canvas was clicked at this point: a step of the chosen kind is added there.
    PlaceAt(f32, f32),
    /// "Connect" was pressed: clicks on nodes now draw wires.
    ToggleConnect,
    /// A wire was clicked on the canvas (its index): selected.
    ClickWire(usize),
    /// "Delete selected" was pressed: the selected wire goes, or else the selected node with its wires.
    DeleteSelected,
    /// The run of a learn mode was made, with its graph (or why not).
    Started(Result<(studyfrog_core::run::Run, LearnGraph), String>),
}

/// Handle a learn message. Starting a run calls the run module; every other message is applied by [`apply`].
pub fn update(state: &mut State, msg: LearnMsg) -> Vec<Effect> {
    match msg {
        LearnMsg::Started(result) => started(state, result),
        msg => apply(state, msg),
    }
}

/// Applies a learn message to the state and returns its effects.
pub(in super::super) fn apply(state: &mut State, msg: LearnMsg) -> Vec<Effect> {
    match msg {
        LearnMsg::Open => {
            state.modal = Some(Modal::LearnEditor(Box::new(new_editor())));
            vec![Effect::Learn(LearnEffect::List)]
        }
        LearnMsg::Start => start(state),
        // The run's result is handled by `update`.
        LearnMsg::Started(_) => Vec::new(),
        msg => {
            let asked = match state.modal.as_mut() {
                Some(Modal::LearnEditor(e)) => edit::apply(e, msg),
                _ => Vec::new(),
            };
            asked.into_iter().map(Effect::Learn).collect()
        }
    }
}
