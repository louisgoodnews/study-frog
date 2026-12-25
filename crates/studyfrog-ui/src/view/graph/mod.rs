//! The link graph canvas: nodes and edges drawn from the screen positions computed in `update`.
//!
//! The map is painted in `canvas`; this module lays out the headline, the rail, the stats and the list.

use crate::msg::MsgBrowse;
use crate::msg::MsgGraph;
use crate::msg::graph::GraphSection;

use eframe::egui::{self, RichText};

use crate::graph::GraphState;
use crate::model::ui_language::LangState;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme::style::style_of;
use crate::view::games::{lang_text, lang_text_args};
use crate::view::{gradient_panel, home_hero};

mod canvas;

use self::canvas::canvas;

/// The height of the headline panel, in points.
const HEADLINE_HEIGHT: f32 = 64.0;
/// How many items the accessible list offers.
const LIST_LIMIT: usize = 200;

/// Draws the graph section rail buttons using localised labels and hints.
fn section_rail(lang: &LangState, current: GraphSection, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let s = style_of(&p);
    let items = [(GraphSection::Map, "map"), (GraphSection::List, "list")];
    ui.horizontal_wrapped(|ui| {
        for (value, slug) in items {
            let text = if value == current { p.accent } else { p.text };
            let fill = if value == current {
                s.rail_active
            } else {
                s.rail
            };
            let lbl = lang_text(lang, &format!("ui-editor-graph-section-{slug}"));
            let tip = lang_text(lang, &format!("ui-editor-graph-section-{slug}-hint"));
            if ui
                .add(egui::Button::new(RichText::new(lbl).color(text)).fill(fill))
                .on_hover_text(tip)
                .clicked()
            {
                out.push(Msg::Graph(MsgGraph::Section(value)));
            }
        }
    });
}

/// The headline, the rail, the stats card, then the map or the list.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "graph draw");
    studyfrog_logging::debug!("graph shown");
    let lang = &state.lang;
    headline(lang, ui);
    ui.add_space(8.0);
    let Some(g) = &state.graph else {
        ui.label(lang_text(lang, "ui-editor-graph-loading"));
        return;
    };
    section_rail(lang, g.section, ui, out);
    ui.add_space(6.0);
    let (n, m) = (g.graph.nodes.len(), g.graph.edges.len());
    let (ns, ms) = (n.to_string(), m.to_string());
    home_hero::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(lang_text_args(
                lang,
                "ui-editor-graph-stats",
                &[("items", &ns), ("links", &ms)],
            ));
            if ui
                .button(lang_text(lang, "ui-editor-graph-rerun"))
                .on_hover_text(lang_text(lang, "ui-editor-graph-rerun-hint"))
                .clicked()
            {
                out.push(Msg::Graph(MsgGraph::GraphRestart));
            }
            ui.weak(lang_text(lang, "ui-editor-graph-help"));
        });
    });
    if n == 0 {
        ui.label(lang_text(lang, "ui-editor-graph-empty"));
        return;
    }
    match g.section {
        GraphSection::Map => {
            canvas(g, ui, out);
            ui.add_space(6.0);
            if let Some(i) = g.hovered {
                ui.label(lang_text_args(
                    lang,
                    "ui-editor-graph-hover",
                    &[("title", &g.graph.nodes[i].title)],
                ));
            }
            item_list(lang, g, ui, out, false);
        }
        GraphSection::List => item_list(lang, g, ui, out, true),
    }
}

/// The screen title on the gradient panel (EPIC-070).
fn headline(lang: &LangState, ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(lang_text(lang, "ui-editor-graph-title"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
}

/// The canvas cannot be read by a screen reader, so the same items are offered as links.
fn item_list(lang: &LangState, g: &GraphState, ui: &mut egui::Ui, out: &mut Vec<Msg>, open: bool) {
    let open_hint = lang_text(lang, "ui-editor-graph-open-hint");
    egui::CollapsingHeader::new(lang_text(lang, "ui-editor-graph-list-heading"))
        .default_open(open)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(160.0)
                .show(ui, |ui| {
                    for node in g.graph.nodes.iter().take(LIST_LIMIT) {
                        if ui.link(&node.title).on_hover_text(&open_hint).clicked() {
                            out.push(Msg::Browse(MsgBrowse::OpenItem(node.uid)));
                        }
                    }
                    if g.graph.nodes.len() > LIST_LIMIT {
                        let rem = (g.graph.nodes.len() - LIST_LIMIT).to_string();
                        ui.weak(lang_text_args(
                            lang,
                            "ui-editor-graph-more",
                            &[("count", &rem)],
                        ));
                    }
                });
        });
}
