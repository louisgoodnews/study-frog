//! The console's output controls (STORY-0152): the stream filters, a search over the text, the export to the vault's
//! log file, and the rule that decides which entries are shown. The entry list (STORY-0239) is drawn here too.

use eframe::egui::{self, RichText, TextStyle};

use crate::console_ui::{ConsoleMsg, ConsoleState, Entry, EntryKind};
use crate::msg::Msg;
use crate::script_studio::ConsoleFilter;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::help::{tr_lang, tr_lang_args};
use crate::view::kit;

/// Tells whether a console entry passes the output filter: all entries, standard output, standard error or events.
fn is_visible(e: &Entry, filter: ConsoleFilter) -> bool {
    match filter {
        ConsoleFilter::All => true,
        ConsoleFilter::Stdout => matches!(
            e.kind,
            EntryKind::Command | EntryKind::Answer | EntryKind::Script | EntryKind::Stdout
        ),
        ConsoleFilter::Stderr => matches!(e.kind, EntryKind::Error | EntryKind::Stderr),
        ConsoleFilter::Events => matches!(e.kind, EntryKind::Event),
    }
}

/// Whether an entry is shown: its stream is the one chosen, and its text matches the search.
pub fn visible(e: &Entry, c: &ConsoleState) -> bool {
    is_visible(e, c.studio.filter) && crate::console_ui::lines::matches(e, &c.search)
}

/// The stream filters, the search box, "Export log" and "Clear Output".
pub fn bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let active = state.console.studio.filter;
    let lang = &state.lang;
    // Wraps on a narrow window, so the export and clear buttons never leave the screen.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tr_lang(lang, "ui-misc-console-streams")).strong());
        let filters = [
            (ConsoleFilter::All, "ui-misc-console-filter-all"),
            (ConsoleFilter::Stdout, "ui-misc-console-filter-stdout"),
            (ConsoleFilter::Stderr, "ui-misc-console-filter-stderr"),
            (ConsoleFilter::Events, "ui-misc-console-filter-events"),
        ];
        for (f, key) in filters {
            if ui
                .selectable_label(active == f, tr_lang(lang, key))
                .clicked()
            {
                out.push(Msg::Console(ConsoleMsg::StudioSetFilter(f)));
            }
        }
        let mut query = state.console.search.clone();
        if ui
            .add(
                egui::TextEdit::singleline(&mut query)
                    .hint_text(tr_lang(lang, "ui-misc-console-search-hint"))
                    .desired_width(140.0),
            )
            .changed()
        {
            out.push(Msg::Console(ConsoleMsg::Search(query)));
        }
        if kit::quiet_button(ui, &tr_lang(lang, "ui-misc-console-export"))
            .on_hover_text(tr_lang(lang, "ui-misc-console-export-hint"))
            .clicked()
        {
            out.push(Msg::Console(ConsoleMsg::ExportLog));
        }
        if kit::quiet_button(ui, &tr_lang(lang, "ui-misc-console-jobs"))
            .on_hover_text(tr_lang(lang, "ui-misc-console-jobs-hint"))
            .clicked()
        {
            out.push(Msg::Console(ConsoleMsg::OpenJobs));
        }
        if kit::quiet_button(ui, &tr_lang(lang, "ui-misc-console-clear"))
            .on_hover_text(tr_lang(lang, "ui-misc-console-clear-hint"))
            .clicked()
        {
            out.push(Msg::Console(ConsoleMsg::Clear));
        }
    });
}

/// The entries that pass the filters, newest at the bottom, in a scroll area that takes the rest of the card.
pub fn list(state: &State, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    let visible_entries: Vec<_> = state
        .console
        .entries
        .iter()
        .filter(|e| visible(e, &state.console))
        .collect();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            if visible_entries.is_empty() {
                let empty = tr_lang(&state.lang, "ui-misc-console-empty");
                ui.label(RichText::new(empty).color(pal.text_weak));
            }
            for e in visible_entries {
                entry(&state.lang, ui, e);
                ui.add_space(2.0);
            }
        });
}

/// One line: its time, its stream's prefix, and its text, in the stream's colour.
fn entry(lang: &crate::model::ui_language::LangState, ui: &mut egui::Ui, e: &Entry) {
    let p = palette_of(ui);
    let (key, color) = match e.kind {
        EntryKind::Command => ("ui-misc-console-line-command", p.accent),
        EntryKind::Answer => ("ui-misc-console-line-plain", p.text),
        EntryKind::Error => ("ui-misc-console-line-error", p.danger),
        EntryKind::Event => ("ui-misc-console-line-event", p.text_weak),
        EntryKind::Script => ("ui-misc-console-line-script", p.success),
        EntryKind::Stdout => ("ui-misc-console-line-stdout", p.text),
        EntryKind::Stderr => ("ui-misc-console-line-stderr", p.danger),
    };
    // Each line carries its time on the app's clock, so a failure can be placed among the other lines.
    let time = format!("{:>8.1}", e.at);
    let line = tr_lang_args(lang, key, &[("time", &time), ("text", &e.text)]);
    let text = RichText::new(line)
        .text_style(TextStyle::Monospace)
        .color(color);
    ui.add(egui::Label::new(text).wrap().selectable(true));
}
