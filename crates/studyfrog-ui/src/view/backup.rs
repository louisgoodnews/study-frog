//! The backup and restore section of the settings screen.

use eframe::egui::{self, RichText};
use studyfrog_md::rfc3339::format_rfc3339;

use crate::backup_ui::{BackupMsg, Chosen};
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

/// Pushes a backup message onto the output.
fn send(out: &mut Vec<Msg>, m: BackupMsg) {
    out.push(Msg::Backup(m));
}

/// The section.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let b = &state.backup;
    let lang = &state.lang;
    let weak = palette_of(ui).text_weak;
    kit::section(ui, &label(lang, "ui-modals-backup-heading"));
    kit::measured(ui, |ui| {
        ui.label(RichText::new(label(lang, "ui-modals-backup-intro")).color(weak));
    });
    let mut keys = b.include_keys;
    if ui
        .checkbox(&mut keys, label(lang, "ui-modals-backup-include-keys"))
        .changed()
    {
        send(out, BackupMsg::IncludeKeys(keys));
    }
    ui.horizontal(|ui| {
        let start = ui
            .add_enabled(
                !b.busy && state.vault.is_some(),
                egui::Button::new(label(lang, "ui-modals-backup-now")),
            )
            .on_hover_text(label(lang, "ui-modals-backup-now-hint"));
        if start.clicked() {
            send(out, BackupMsg::Start);
        }
        if ui
            .add_enabled(
                !b.busy,
                egui::Button::new(label(lang, "ui-modals-backup-restore-btn")),
            )
            .on_hover_text(label(lang, "ui-modals-backup-restore-btn-hint"))
            .clicked()
        {
            send(out, BackupMsg::Choose);
        }
        if b.busy {
            ui.spinner();
        }
    });
    if let Some(last) = &b.last {
        ui.label(last);
    }
    if let Some(c) = &b.chosen {
        chosen(state, c, ui, out);
    }
}

/// Draws the card for the chosen backup: its name, date, size, whether settings and keys are inside, and the option to replace the settings.
pub(super) fn chosen(state: &State, c: &Chosen, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let m = &c.manifest;
    let lang = &state.lang;
    let when = format_rfc3339(studyfrog_core::time::UnixMs(m.created_ms))
        .map_or(String::new(), |t| t[..10].to_owned());
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let title = label_args(
            lang,
            "ui-modals-backup-card-title",
            &[("vault", &m.vault_name), ("when", &when)],
        );
        ui.label(RichText::new(title).strong());
        let files = m.files.to_string();
        let kb = (m.bytes / 1024).to_string();
        ui.label(label_args(
            lang,
            "ui-modals-backup-card-meta",
            &[("files", &files), ("kb", &kb), ("version", &m.app_version)],
        ));
        let yes = |on: bool| label(lang, if on { "ui-modals-yes" } else { "ui-modals-no" });
        let settings = yes(m.has_settings);
        let keys = yes(m.has_keys);
        ui.label(label_args(
            lang,
            "ui-modals-backup-card-inside",
            &[("settings", settings.as_ref()), ("keys", keys.as_ref())],
        ));
        ui.label(label(lang, "ui-modals-backup-restore-note"));
        if m.has_settings {
            let mut on = state.backup.restore_settings;
            if ui
                .checkbox(&mut on, label(lang, "ui-modals-backup-replace-settings"))
                .changed()
            {
                send(out, BackupMsg::RestoreSettings(on));
            }
        }
        ui.horizontal(|ui| {
            if kit::primary_button(ui, &label(lang, "ui-modals-backup-restore-new"))
                .on_hover_text(label(lang, "ui-modals-backup-restore-new-hint"))
                .clicked()
            {
                send(out, BackupMsg::Restore);
            }
            if ui
                .button(label(lang, "ui-modals-backup-cancel-restore"))
                .on_hover_text(label(lang, "ui-modals-backup-cancel-restore-hint"))
                .clicked()
            {
                send(out, BackupMsg::Dismiss);
            }
        });
    });
}
