//! `stack:<folder>` and `stack-menu:<folder>` for `--screenshot`. The second is the stack page with its More actions
//! menu open, so the picture shows the "Format comparison" switch (STORY-0260). The control socket has no click
//! command, so the menu is opened here, on the frame it is drawn.
use eframe::egui;

use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::{Msg, MsgBrowse, MsgVault};
use crate::state::{Screen, Selection};

/// The folder whose More actions menu the picture wants open (set once, by `go`).
pub(in crate::app_shot) static WANTED: std::sync::Mutex<Option<String>> =
    std::sync::Mutex::new(None);

/// Goes to the library and selects the stack named by `stack:<folder>` or `stack-menu:<folder>`.
pub fn go(model: &mut Model, name: &str) -> Option<Vec<Effect>> {
    let folder = match name.strip_prefix("stack-menu:") {
        Some(folder) => {
            *WANTED.lock().unwrap_or_else(|e| e.into_inner()) = Some(folder.to_owned());
            folder
        }
        None => name.strip_prefix("stack:")?,
    };
    let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Library)));
    fx.extend(apply(
        model,
        Msg::Browse(MsgBrowse::Select(Selection::Stack(folder.to_owned()))),
    ));
    Some(fx)
}

/// Opens the More actions menu of `folder` when the picture asked for it. `button` is that menu's button.
pub(crate) fn open_if_asked(ctx: &egui::Context, folder: &str, button: &egui::Response) {
    let wanted = WANTED.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let popup = egui::Popup::default_response_id(button);
    if wanted.as_deref() == Some(folder) && !egui::Popup::is_id_open(ctx, popup) {
        egui::Popup::open_id(ctx, popup);
    }
}
