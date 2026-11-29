//! `canvas:<stack>` (screenshots only): the stack's `_canvas.toml` loaded into the Canvas screen, so that a picture
//! shows a canvas with its nodes. The application does not load canvases from the vault yet; this is the only way
//! to see a populated canvas.

use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::{Msg, MsgVault};
use crate::state::Screen;

/// Go to the Canvas screen with the canvas of `stack` (a folder of the vault) loaded, when it can be read.
pub fn setup(model: &mut Model, stack: &str) -> Vec<Effect> {
    let fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Canvas)));
    let Some(root) = model.state.vault.as_ref().map(|v| v.root.clone()) else {
        return fx;
    };
    let path = std::path::Path::new(&root).join(stack).join("_canvas.toml");
    let doc = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| studyfrog_graph::canvas::parse_canvas_toml(&text).ok());
    if let Some(doc) = doc {
        model.state.canvas = Some(crate::canvas_types::new_canvas_state(doc, stack.to_owned()));
    }
    fx
}
