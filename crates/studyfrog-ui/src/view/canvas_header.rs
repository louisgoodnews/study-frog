//! The FrogCanvas headline and zoom toolbar in the redesign style (EPIC-073, STORY-0240): the title and the counts
//! on the gradient panel, the zoom controls in a card. The same buttons, messages and zoom readout as before.

use eframe::egui::{self, RichText};

use crate::canvas_types::{CanvasMsg, CanvasState, CanvasStatus};
use crate::msg::Msg;
use crate::theme::style::Style;
use crate::view::games::{ui_text, ui_text_args};
use crate::view::{gradient_panel, home_hero};

/// The height of the headline panel, in points.
const HEADLINE_HEIGHT: f32 = 64.0;

/// Symbol shown on the zoom-out button.
const ZOOM_OUT_SYMBOL: &str = "-";

/// Symbol shown on the zoom-in button.
const ZOOM_IN_SYMBOL: &str = "+";

/// The headline and the counts on the gradient panel, then the zoom controls in a card.
pub(super) fn draw(canvas: &CanvasState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let counts = counts_text(canvas);
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| headline(&counts, ui, s));
    ui.add_space(8.0);
    home_hero::card(ui, |ui| zoom_row(canvas, ui, out));
}

/// The same headline with no counts, and the hint for opening a canvas in a card (no canvas is open yet).
pub(super) fn draw_empty(ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| headline("", ui, s));
    ui.add_space(8.0);
    home_hero::card(ui, |ui| {
        ui.label(ui_text("ui-editor-canvas-empty-hint"));
    });
}

/// Draws the canvas headline: the FrogCanvas title with the counts of its nodes, edges and frames.
fn headline(counts: &str, ui: &mut egui::Ui, s: Style) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(ui_text("ui-editor-canvas-title"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
        ui.label(RichText::new(counts).color(s.gradient_text));
    });
}

/// Returns the text counting the nodes, edges and frames of the canvas.
fn counts_text(canvas: &CanvasState) -> String {
    let n = canvas.doc.nodes.len().to_string();
    let e = canvas.doc.edges.len().to_string();
    let f = canvas.doc.frames.len().to_string();
    ui_text_args(
        "ui-editor-canvas-counts",
        &[("nodes", &n), ("edges", &e), ("frames", &f)],
    )
}

/// The zoom controls, aligned to the right of the card, with the zoom readout last.
fn zoom_row(canvas: &CanvasState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    // A row of its own: a right-to-left layout directly in the card would take all the height left below it.
    ui.horizontal(|ui| {
        ui.set_width(ui.available_width());
        zoom_buttons(canvas, ui, out);
    });
}

/// Draws the canvas edit buttons, the reset-view button, the zoom out and in buttons, and the current zoom percentage.
fn zoom_buttons(canvas: &CanvasState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
        edit_buttons(canvas, ui, out);
        if ui
            .button(ui_text("ui-editor-canvas-reset-view"))
            .on_hover_text(ui_text("ui-editor-canvas-reset-view-hint"))
            .clicked()
        {
            out.push(Msg::Canvas(CanvasMsg::ResetView));
        }
        if ui
            .button(ZOOM_OUT_SYMBOL)
            .on_hover_text(ui_text("ui-editor-canvas-zoom-out-hint"))
            .clicked()
        {
            out.push(Msg::Canvas(CanvasMsg::Zoom(0.8)));
        }
        if ui
            .button(ZOOM_IN_SYMBOL)
            .on_hover_text(ui_text("ui-editor-canvas-zoom-in-hint"))
            .clicked()
        {
            out.push(Msg::Canvas(CanvasMsg::Zoom(1.25)));
        }
        let pct = format!("{:.0}", canvas.transform.zoom * 100.0);
        ui.label(ui_text_args(
            "ui-editor-canvas-zoom-percent",
            &[("percent", &pct)],
        ));
    });
}

/// Add note, link and delete. Each needs a canvas that can be edited; link and delete need a selected node.
fn edit_buttons(canvas: &CanvasState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let ready = canvas.status == CanvasStatus::Ready;
    let selected = canvas.selected_node.is_some();
    if canvas.link_from.is_some() {
        if ui
            .button(ui_text("ui-editor-canvas-cancel-link"))
            .on_hover_text(ui_text("ui-editor-canvas-cancel-link-hint"))
            .clicked()
        {
            out.push(Msg::Canvas(CanvasMsg::LinkTo(None)));
        }
    } else if ui
        .add_enabled(
            ready && selected,
            egui::Button::new(ui_text("ui-editor-canvas-link")),
        )
        .on_hover_text(ui_text("ui-editor-canvas-link-hint"))
        .clicked()
    {
        out.push(Msg::Canvas(CanvasMsg::LinkStart));
    }
    if ui
        .add_enabled(
            ready && selected,
            egui::Button::new(ui_text("ui-editor-canvas-delete")),
        )
        .on_hover_text(ui_text("ui-editor-canvas-delete-hint"))
        .clicked()
    {
        out.push(Msg::Canvas(CanvasMsg::RemoveSelected));
    }
    if ui
        .add_enabled(
            ready,
            egui::Button::new(ui_text("ui-editor-canvas-add-note")),
        )
        .on_hover_text(ui_text("ui-editor-canvas-add-note-hint"))
        .clicked()
    {
        out.push(Msg::Canvas(CanvasMsg::AddNote));
    }
}
