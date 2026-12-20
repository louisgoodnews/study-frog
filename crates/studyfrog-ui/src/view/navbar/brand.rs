//! The brand cluster of the top bar: the sidebar toggle, the vault switcher, the history buttons, the logo and the name.
use eframe::egui::{self, RichText};

use eframe::egui::Rect;

use crate::chrome::{ChromeMsg, Menu, vault_label};
use crate::model::ui_language::{label, label_args};
use crate::msg::{Msg, MsgVault};
use crate::state::{Screen, State};
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::navbar::toggle;

/// The sidebar toggle, the vault switcher, history, the logo and the name. A narrow header keeps only the toggle and
/// the logo.
pub(super) fn brand_cluster(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    anchors: &mut Vec<(Menu, Rect)>,
    narrow: bool,
) {
    let lang = &state.lang;
    if state.vault.is_some() {
        if icon_button(
            ui,
            Glyph::Sidebar,
            &label(lang, "shell-sidebar-hint"),
            !state.chrome.sidebar_hidden,
        )
        .clicked()
        {
            out.push(Msg::Chrome(ChromeMsg::ToggleSidebar));
        }
        if !narrow {
            vault_and_history(state, ui, out, anchors);
        }
    }
    frog(ui);
    if narrow {
        return;
    }
    let brand = ui.add(
        egui::Label::new(RichText::new(label(lang, "app-name")).strong())
            .sense(egui::Sense::click()),
    );
    if state.vault.is_some() && brand.clicked() {
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Home)));
    }
    if let Some(vault) = &state.vault {
        let name = vault_label(&vault.root);
        let hint = label_args(lang, "shell-vault-open-hint", &[("root", &vault.root)]);
        // On a narrow window the name is cut short rather than drawn under the search.
        ui.add(egui::Label::new(RichText::new(name).color(palette_of(ui).text_weak)).truncate())
            .on_hover_text(hint);
    }
}

/// The vault switcher and the back, forward and history buttons.
fn vault_and_history(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    anchors: &mut Vec<(Menu, Rect)>,
) {
    let switcher = icon_button(
        ui,
        Glyph::Grid,
        &label(&state.lang, "shell-vault-switch-hint"),
        state.chrome.menu == Some(Menu::Vaults),
    );
    if switcher.clicked() {
        toggle(out, Menu::Vaults);
    }
    anchors.push((Menu::Vaults, switcher.rect));
    crate::view::navbar_history::buttons(state, ui, out, anchors);
}

/// The logo: the approved kawaii Breviceps macrops brand raster, drawn at 24 by 24 points (`STORY-0331`).
fn frog(ui: &mut egui::Ui) {
    let logo = egui::Image::new(egui::include_image!(
        "../../../../../packaging/studyfrog-brand-24.png"
    ));
    ui.add(logo.fit_to_exact_size(egui::vec2(24.0, 24.0)));
}
