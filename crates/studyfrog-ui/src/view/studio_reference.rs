//! The FrogScript reference beside ScriptStudio (STORY-0171): a search, the topics by category, the
//! picked topic's signature, return type, summary and example, and a button that adds the example to
//! the script.

use eframe::egui::{self, RichText, TextStyle};
use studyfrog_script::cookbook::RECIPES;
use studyfrog_script::wiki::{CATEGORIES, Topic, label, search, topics};

use crate::console_ui::ConsoleMsg;
use crate::model::ui_language::{label as tr, label_args as tr_args};
use crate::msg::Msg;
use crate::script_studio::active_tab;
use crate::script_studio::wiki_panel::{WikiMsg, append_code, run_in_console};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

/// Pushes a wiki message, wrapped as a console message, onto the output.
fn send(out: &mut Vec<Msg>, m: WikiMsg) {
    out.push(Msg::Console(ConsoleMsg::Wiki(m)));
}

/// The key a topic is picked by: its category and name.
pub fn key_of(t: &Topic) -> String {
    format!("{}:{}", label(t.category), t.name)
}

/// Returns the reference topic whose key matches the given key, if there is one.
fn picked(key: Option<&str>) -> Option<&'static Topic> {
    let key = key?;
    topics().into_iter().find(|t| key_of(t) == key)
}

/// Add code to the end of the active tab.
fn insert_code(state: &State, code: &str, out: &mut Vec<Msg>) {
    let current = active_tab(&state.console.studio).map_or("", |tab| tab.content.as_str());
    out.push(Msg::Console(ConsoleMsg::StudioEditCode(append_code(
        current, code,
    ))));
}

/// The cookbook: each recipe, with "Insert into editor" and, for read-only ones, "Run in console".
fn cookbook(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.label(RichText::new(tr(lang, "ui-agent-studio-cookbook")).strong());
    let btn = |ui: &mut egui::Ui, k, h| {
        kit::quiet_button(ui, &tr(lang, k))
            .on_hover_text(tr(lang, h).into_owned())
            .clicked()
    };
    for r in RECIPES {
        ui.label(RichText::new(r.name).strong());
        ui.label(r.summary);
        ui.horizontal_wrapped(|ui| {
            if btn(ui, "ui-agent-studio-insert", "ui-agent-studio-insert-hint") {
                insert_code(state, r.code, out);
            }
            if r.read_only && btn(ui, "ui-agent-studio-run", "ui-agent-studio-run-hint") {
                out.extend(run_in_console(r.code).into_iter().map(Msg::Console));
            }
        });
        ui.add_space(6.0);
    }
}

/// Draw the reference panel.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (w, lang) = (&state.console.studio.wiki, &state.lang);
    ui.heading(tr(lang, "ui-agent-studio-heading"));
    let mut query = w.query.clone();
    let field = egui::TextEdit::singleline(&mut query)
        .hint_text(tr(lang, "ui-agent-studio-search-hint").into_owned())
        .desired_width(f32::INFINITY);
    if ui.add(field).changed() {
        send(out, WikiMsg::Query(query.clone()));
    }
    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if let Some(t) = picked(w.topic.as_deref()) {
                details(state, t, ui, out);
                ui.separator();
            }
            list(w.query.as_str(), w.topic.as_deref(), ui, out);
            ui.separator();
            cookbook(state, ui, out);
        });
}

/// Draws the reference topics that match the query, grouped by category, with the picked topic selected.
fn list(query: &str, picked_key: Option<&str>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let found = search(query);
    for category in CATEGORIES {
        let rows: Vec<&Topic> = found
            .iter()
            .copied()
            .filter(|t| t.category == category)
            .collect();
        if rows.is_empty() {
            continue;
        }
        ui.label(RichText::new(label(category)).strong());
        for t in rows {
            let key = key_of(t);
            if ui
                .selectable_label(picked_key == Some(key.as_str()), t.name)
                .clicked()
            {
                send(out, WikiMsg::Pick(key));
            }
        }
        ui.add_space(4.0);
    }
}

/// Draws the details of a reference topic: its name, signature, return value, summary and example, with a button that adds the example to the script.
fn details(state: &State, t: &Topic, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (p, lang) = (palette_of(ui), &state.lang);
    ui.label(
        RichText::new(t.name)
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    ui.label(
        RichText::new(t.signature)
            .text_style(TextStyle::Monospace)
            .color(p.text_weak),
    );
    ui.label(tr_args(
        lang,
        "ui-agent-studio-returns",
        &[("returns", t.returns)],
    ));
    ui.label(t.summary);
    kit::card(ui, |ui| {
        ui.label(RichText::new(t.example).text_style(TextStyle::Monospace));
    });
    let add = kit::quiet_button(ui, &tr(lang, "ui-agent-studio-add-example"))
        .on_hover_text(tr(lang, "ui-agent-studio-add-example-hint").into_owned());
    if add.clicked() {
        insert_code(state, t.example, out);
    }
}
