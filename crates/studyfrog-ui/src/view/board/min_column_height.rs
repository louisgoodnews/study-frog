use super::*;
use crate::model::ui_language::label;

/// The smallest height of a board column, in points.
pub(in super::super) const MIN_COLUMN_HEIGHT: f32 = 320.0;

/// The height of the board headline, in points.
pub(in super::super) const HEADER_HEIGHT: f32 = 64.0;

/// Pushes a board message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: BoardMsg) {
    out.push(Msg::Board(m));
}

/// Headline, controls, the columns, and the card editor when a card is open.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "board draw");
    studyfrog_logging::debug!(view = %"board", "board view shown");
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(label(&state.lang, "calendar-board-heading"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
    ui.add_space(4.0);
    let k = &state.kanban;
    let Some(board) = &k.board else {
        ui.label(label(&state.lang, "calendar-board-loading"));
        return;
    };
    ui.horizontal(|ui| {
        let mut force = k.force;
        if ui
            .checkbox(&mut force, label(&state.lang, "calendar-board-allow-wip"))
            .changed()
        {
            send(out, BoardMsg::Force(force));
        }
    });
    ui.horizontal(|ui| {
        let field_label = ui.label(label(&state.lang, "calendar-board-new-title"));
        let mut title = k.new_title.clone();
        // The button must stay on screen: the field takes what is left of the row.
        let room = (ui.available_width() - 110.0).max(120.0);
        let field = egui::TextEdit::singleline(&mut title)
            .hint_text(label(&state.lang, "calendar-board-new-title-hint"))
            .desired_width(room);
        ui.add(field).labelled_by(field_label.id);
        if title != k.new_title {
            send(out, BoardMsg::NewTitle(title));
        }
        if kit::primary_button(ui, &label(&state.lang, "calendar-board-add-card"))
            .on_hover_text(label(&state.lang, "calendar-board-add-card-hint"))
            .clicked()
        {
            send(out, BoardMsg::Add);
        }
    });
    if let Some(edit) = &k.edit {
        card_editor(state, edit, ui, out);
    }
    if board.columns.is_empty() {
        return;
    }
    // Every column gets an equal share of the width there is (less the scroll bar's room), so none runs off the edge.
    let n = board.columns.len() as f32;
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - 16.0 - gap * (n - 1.0)) / n).max(160.0);
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for col in &board.columns {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(width);
                            column(state, col, ui, out);
                        },
                    );
                }
            });
        });
}

/// Returns the column name with its card count, and its work-in-progress limit when one is set.
pub(in super::super) fn count_text(col: &Column) -> String {
    let n = col.cards.len();
    match col.wip_limit {
        Some(limit) => format!("{} {n}/{limit}", col.name),
        None => format!("{} {n}", col.name),
    }
}
