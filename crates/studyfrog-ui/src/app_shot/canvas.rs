//! `canvas:<stack>` (screenshots only): the stack's `_canvas.toml` loaded into the Canvas screen, through the same
//! message the app uses when the screen opens, so that a picture shows a canvas with its nodes.

use std::path::Path;

use crate::canvas_types::CanvasMsg;
use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::{Msg, MsgVault};
use crate::state::Screen;

/// Go to the Canvas screen with the canvas of `stack` (a folder of the vault) loaded, when it can be read.
pub fn setup(model: &mut Model, stack: &str) -> Vec<Effect> {
    // The screen's own load would pick a stack by history; the screenshot names the stack, so its effect is left out.
    let fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Canvas)))
        .into_iter()
        .filter(|e| !matches!(e, Effect::Canvas(_)))
        .collect();
    let Some(root) = model.state.vault.as_ref().map(|v| v.root.clone()) else {
        return fx;
    };
    let result =
        crate::exec_canvas::load_canvas(Path::new(&root), stack).map_err(|e| e.to_string());
    apply(
        model,
        Msg::Canvas(CanvasMsg::Loaded {
            stack: stack.to_owned(),
            result,
        }),
    );
    fx
}
