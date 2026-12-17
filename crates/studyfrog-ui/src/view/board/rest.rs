use super::*;

/// Returns the column name with its card count, and its work-in-progress limit when one is set.
pub(in crate::view::board) fn count_text(col: &Column) -> String {
    let n = col.cards.len();
    match col.wip_limit {
        Some(limit) => format!("{} {n}/{limit}", col.name),
        None => format!("{} {n}", col.name),
    }
}

/// One column in a redesign card. The card is the drop zone; while a card is dragged, the zone gets the accent outline.
pub(in crate::view::board) fn column(
    state: &State,
    col: &Column,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let over = state
        .kanban
        .board
        .as_ref()
        .is_some_and(|b| over_limit(b).contains(&col.id));
    let pal = palette_of(ui);
    let dragging = egui::DragAndDrop::has_payload_of_type::<Uid>(ui.ctx());
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut title = RichText::new(count_text(col)).strong();
        if over {
            title = title.color(ui.visuals().error_fg_color);
        }
        ui.label(title);
        if over {
            ui.colored_label(ui.visuals().error_fg_color, "Over the WIP limit");
        }
        let mut rects = Vec::new();
        let (zone, dropped) = ui.dnd_drop_zone::<Uid, ()>(Frame::new(), |ui| {
            ui.set_min_height(MIN_COLUMN_HEIGHT);
            ui.set_width(ui.available_width());
            for card in &col.cards {
                rects.push(card_view(state, card, ui, out).rect);
            }
        });
        if dragging {
            let outline = Stroke::new(1.0, pal.accent);
            ui.painter().rect_stroke(
                zone.response.rect,
                CornerRadius::same(CARD_RADIUS),
                outline,
                egui::StrokeKind::Outside,
            );
        }
        if let Some(card) = dropped {
            let y = ui
                .input(|i| i.pointer.interact_pos())
                .map_or(f32::MAX, |p| p.y);
            let index = rects.iter().filter(|r| r.center().y < y).count();
            send(
                out,
                BoardMsg::Move {
                    card: *card,
                    to: col.id,
                    index,
                },
            );
        }
    });
}

/// Returns the title of the stack with the given id, when the vault has it.
pub(in crate::view::board) fn stack_name(state: &State, uid: Option<Uid>) -> Option<String> {
    let v = state.vault.as_ref()?;
    let uid = uid?;
    v.overview
        .stacks
        .iter()
        .find(|s| s.uid == uid)
        .map(|s| s.title.clone())
}

/// Draws one board card with its title, stack and points and its buttons, shows a grab cursor over it, and returns its response.
pub(in crate::view::board) fn card_view(
    state: &State,
    card: &Card,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) -> egui::Response {
    let pal = palette_of(ui);
    Frame::new()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let face = ui.dnd_drag_source(Id::unique(("card", card.id)), card.id, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(&card.title).strong());
                let extra = [
                    stack_name(state, card.stack),
                    card.points.map(|p| format!("{p} pts")),
                ];
                let line: Vec<String> = extra.into_iter().flatten().collect();
                if !line.is_empty() {
                    ui.label(RichText::new(line.join(" · ")).small().color(pal.text_weak));
                }
            });
            if face.response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            ui.horizontal_wrapped(|ui| card_buttons(card, ui, out));
        })
        .response
}
