use super::*;

/// Draw the whole window for `state`.
pub fn draw(state: &State, ui: &mut egui::Ui) -> Vec<Msg> {
    let mut out = Vec::new();
    let rtl = crate::view::mirror::on(state);
    crate::view::mirror::remember(ui.ctx(), rtl);
    image::set_vault_root(ui.ctx(), state.vault.as_ref().map(|v| v.root.as_str()));
    image::set_catalogue(&state.lang);
    crate::view::crop_view::set_crop(ui.ctx(), state.picture_edit.crop.as_ref());
    window_frame::frame(ui);
    navbar::draw(state, ui, &mut out);
    zen::keys(ui, &mut out);
    // Zen mode leaves out the sidebar and the status bar; the page takes their room.
    if !crate::zen::active(state) {
        sidebar::draw(state, ui, &mut out);
        bars::status(state, ui, &mut out);
    }
    let page = egui::Frame::central_panel(ui.style()).inner_margin(egui::Margin::symmetric(20, 14));
    egui::CentralPanel::default().frame(page).show(ui, |ui| {
        let mut mirrored = crate::view::mirror::child(ui, rtl);
        let ui = mirrored.as_mut().unwrap_or(ui);
        screens::draw_screen(state, ui, &mut out)
    });
    if ui.input(|i| i.key_pressed(egui::Key::F1)) {
        out.push(Msg::Help(crate::help_types::HelpMsg::ForScreen));
    }
    let zoom = |key| ui.input(|i| i.modifiers.command && !i.modifiers.alt && i.key_pressed(key));
    for (key, m) in [
        (egui::Key::Plus, AppearanceMsg::ZoomStep(1)),
        (egui::Key::Equals, AppearanceMsg::ZoomStep(1)),
        (egui::Key::Minus, AppearanceMsg::ZoomStep(-1)),
        (egui::Key::Num0, AppearanceMsg::ZoomReset),
    ] {
        if zoom(key) {
            out.push(Msg::Appearance(m));
        }
    }
    let alt = |key| ui.input(|i| i.modifiers.alt && i.key_pressed(key));
    for (key, m) in [
        (egui::Key::ArrowLeft, crate::history::HistoryMsg::Back),
        (egui::Key::ArrowRight, crate::history::HistoryMsg::Forward),
    ] {
        if alt(key) {
            out.push(Msg::Chrome(crate::chrome::ChromeMsg::History(m)));
        }
    }
    tutorial::panel(state, ui, &mut out);
    toast::draw(state, ui, &mut out);
    focus_bar::done_card(state, ui, &mut out);
    contrast::window(state, ui, &mut out);
    modal::draw(state, ui, &mut out);
    resize_view::draw(state, ui, &mut out);
    image_marks_view::draw(state, ui, &mut out);
    burger_menu::draw(state, ui, &mut out);
    out
}
