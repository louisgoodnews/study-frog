//! The link graph canvas: nodes and edges drawn from the screen positions computed in `update`.
//!
//! The map is painted in `canvas`; this module lays out the headline, the rail, the stats and the list.

use crate::msg::MsgBrowse;
use crate::msg::MsgGraph;
use crate::msg::graph::GraphSection;
use crate::view::rail;

use eframe::egui;

use crate::graph::GraphState;
use crate::msg::Msg;
use crate::state::State;
use crate::view::{gradient_panel, home_hero};

mod canvas;

use self::canvas::canvas;

/// The height of the headline panel, in points.
const HEADLINE_HEIGHT: f32 = 64.0;
/// How many items the accessible list offers.
const LIST_LIMIT: usize = 200;

/// The rail: the drawn graph, or the same items as a list.
const SECTIONS: [rail::Item<GraphSection>; 2] = [
    (
        GraphSection::Map,
        "Map",
        "Shows the items as a drawn graph.",
    ),
    (
        GraphSection::List,
        "List",
        "Shows the items as a list you can read and open.",
    ),
];

/// The headline, the rail, the stats card, then the map or the list.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "graph draw");
    studyfrog_logging::debug!("graph shown");
    headline(ui);
    ui.add_space(8.0);
    let Some(g) = &state.graph else {
        ui.label("Loading the graph…");
        return;
    };
    if let Some(section) = rail::buttons(ui, &SECTIONS, g.section) {
        out.push(Msg::Graph(MsgGraph::Section(section)));
    }
    ui.add_space(6.0);
    let (n, m) = (g.graph.nodes.len(), g.graph.edges.len());
    home_hero::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{n} items, {m} links"));
            if ui
                .button("Re-run layout")
                .on_hover_text("Lays out the page again.")
                .clicked()
            {
                out.push(Msg::Graph(MsgGraph::GraphRestart));
            }
            ui.weak("Drag to pan, scroll to zoom, click an item to open it.");
        });
    });
    if n == 0 {
        ui.label("There are no items yet.");
        return;
    }
    match g.section {
        GraphSection::Map => {
            canvas(g, ui, out);
            ui.add_space(6.0);
            if let Some(i) = g.hovered {
                ui.label(format!("Pointing at: {}", g.graph.nodes[i].title));
            }
            item_list(g, ui, out, false);
        }
        GraphSection::List => item_list(g, ui, out, true),
    }
}

/// The screen title on the gradient panel (EPIC-070).
fn headline(ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| {
        ui.label(
            egui::RichText::new("Link graph")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
}

/// The canvas cannot be read by a screen reader, so the same items are offered as links.
fn item_list(g: &GraphState, ui: &mut egui::Ui, out: &mut Vec<Msg>, open: bool) {
    egui::CollapsingHeader::new("Items as a list")
        .default_open(open)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(160.0)
                .show(ui, |ui| {
                    for node in g.graph.nodes.iter().take(LIST_LIMIT) {
                        if ui
                            .link(&node.title)
                            .on_hover_text("Opens this item.")
                            .clicked()
                        {
                            out.push(Msg::Browse(MsgBrowse::OpenItem(node.uid)));
                        }
                    }
                    if g.graph.nodes.len() > LIST_LIMIT {
                        ui.weak(format!(
                            "… and {} more (use the graph or the stack browser)",
                            g.graph.nodes.len() - LIST_LIMIT
                        ));
                    }
                });
        });
}
