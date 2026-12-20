//! The first-use voice notice on the run screen (DEC-0101 item 7): what is recorded, where the audio goes, that no
//! speaker is identified, and the opt-in rule for remote services. Its text comes from the catalogue.

use eframe::egui;

use crate::model::ui_language::{LangState, label};
use crate::msg::{Msg, MsgRehearsal};

/// The catalogue keys of the notice's body lines, in reading order.
const BODY: [&str; 4] = [
    "speech-notice-recorded",
    "speech-notice-location",
    "speech-notice-no-id",
    "speech-notice-remote",
];

/// Draws the notice and its acknowledgement button. The button sends the acknowledgement message.
pub fn draw(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.strong(label(lang, "speech-notice-heading").into_owned());
        for key in BODY {
            ui.label(label(lang, key).into_owned());
        }
        let hint = label(lang, "speech-notice-ok-hint").into_owned();
        if ui.button(label(lang, "speech-notice-ok").into_owned()).on_hover_text(hint).clicked() {
            out.push(Msg::Rehearsal(MsgRehearsal::SpeechNoticeAcknowledged));
        }
    });
}
