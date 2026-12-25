//! The notification panel under the bell: filters, mark read and unread, delete, and a click that opens the target.

use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::civil::{format_minute, utc_to_local};
use studyfrog_core::time::UnixMs;
use studyfrog_service::timezone::local_offset_minutes;

use crate::chrome::ChromeMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::notify::{Notification, NotifyFilter, NotifyMsg, by_day, unread_count, visible};
use crate::state::{NoticeKind, State};
use crate::theme::palette_of;

/// Pushes a notification message, wrapped as a chrome message, onto the output.
fn send(out: &mut Vec<Msg>, m: NotifyMsg) {
    out.push(Msg::Chrome(ChromeMsg::Notify(m)));
}

/// A button named for assistive technology with the notification it acts on, such as "Delete: Saved.".
fn action(lang: &LangState, ui: &mut egui::Ui, (action_label, text): (&str, &str)) -> bool {
    let r = ui
        .small_button(action_label)
        .on_hover_text(label(lang, "ui-modals-notify-action-hint"));
    let a11y = label_args(
        lang,
        "ui-modals-notify-action-a11y",
        &[("action", action_label), ("text", text)],
    );
    r.widget_info(move || WidgetInfo::labeled(Role::Button, true, &a11y));
    r.clicked()
}

/// Draws the filter buttons for notifications, with the Mark all read and Clear all buttons.
fn filter_bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal(|ui| {
        for (filter, key) in [
            (NotifyFilter::All, "ui-modals-notify-all"),
            (NotifyFilter::Unread, "ui-modals-notify-unread"),
            (NotifyFilter::Errors, "ui-modals-notify-errors"),
        ] {
            let lbl = label(lang, key);
            let r = ui.selectable_label(state.chrome.notify_filter == filter, lbl.as_ref());
            let a11y = label_args(
                lang,
                "ui-modals-notify-filter-a11y",
                &[("filter", lbl.as_ref())],
            );
            r.widget_info(move || WidgetInfo::labeled(Role::Button, true, &a11y));
            if r.clicked() {
                send(out, NotifyMsg::Filter(filter));
            }
        }
    });
    ui.horizontal(|ui| {
        if ui
            .small_button(label(lang, "ui-modals-notify-mark-all"))
            .on_hover_text(label(lang, "ui-modals-notify-mark-all-hint"))
            .clicked()
        {
            send(out, NotifyMsg::MarkAll(true));
        }
        if ui
            .small_button(label(lang, "ui-modals-notify-clear"))
            .on_hover_text(label(lang, "ui-modals-notify-clear-hint"))
            .clicked()
        {
            send(out, NotifyMsg::Clear);
        }
    });
}

/// Draws one notification with its text, its time and its read toggle, and opens its target when the text is clicked.
fn row(n: &Notification, offset: i32, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let weak = palette_of(ui).text_weak;
    ui.horizontal_wrapped(|ui| {
        let mut text = RichText::new(&n.text);
        if n.kind == NoticeKind::Error {
            text = text.color(ui.visuals().error_fg_color);
        }
        if !n.read {
            text = text.strong();
        }
        let opens = n.target.is_some();
        let clicked = if opens {
            ui.link(text)
                .on_hover_text(label(lang, "ui-modals-notify-open-hint"))
                .clicked()
        } else {
            ui.label(text).clicked()
        };
        if clicked && opens {
            send(out, NotifyMsg::Open(n.id));
        }
        let at = utc_to_local(UnixMs(n.at_ms), offset);
        ui.label(RichText::new(format_minute(at.minute)).small().color(weak));
        let (key, to) = if n.read {
            ("ui-modals-notify-mark-unread", false)
        } else {
            ("ui-modals-notify-mark-read", true)
        };
        if action(lang, ui, (&label(lang, key), &n.text)) {
            send(out, NotifyMsg::MarkRead(n.id, to));
        }
        if action(lang, ui, (&label(lang, "ui-modals-delete"), &n.text)) {
            send(out, NotifyMsg::Delete(n.id));
        }
    });
}

/// Returns the catalogue key shown when no notification matches the filter.
fn empty_key(filter: NotifyFilter) -> &'static str {
    match filter {
        NotifyFilter::All => "ui-modals-notify-empty-all",
        NotifyFilter::Unread => "ui-modals-notify-empty-unread",
        NotifyFilter::Errors => "ui-modals-notify-empty-errors",
    }
}

/// The panel.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let c = &state.chrome;
    let lang = &state.lang;
    let unread = unread_count(&c.notifications).to_string();
    ui.strong(label_args(
        lang,
        "ui-modals-notify-heading",
        &[("unread", &unread)],
    ));
    filter_bar(state, ui, out);
    ui.separator();
    let shown = visible(&c.notifications, c.notify_filter);
    if shown.is_empty() {
        ui.label(label(lang, empty_key(c.notify_filter)));
        return;
    }
    let offset = local_offset_minutes(UnixMs(state.wall_ms));
    egui::ScrollArea::vertical()
        .max_height(360.0)
        .show(ui, |ui| {
            for (day, list) in by_day(&shown, state.wall_ms, offset) {
                ui.label(RichText::new(day).strong().color(palette_of(ui).text_weak));
                for n in list {
                    row(n, offset, lang, ui, out);
                }
                ui.add_space(4.0);
            }
        });
}
