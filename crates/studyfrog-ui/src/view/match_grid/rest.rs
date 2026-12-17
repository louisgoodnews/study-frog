use super::*;

/// Returns the number of tile columns: two on a narrow width, otherwise a count that depends on how many tiles there are.
pub(in crate::view::match_grid) fn grid_columns(tile_count: usize, avail_width: f32) -> usize {
    if avail_width < 520.0 {
        return 2;
    }
    match tile_count {
        0..=8 => 4.min(tile_count.max(1)),
        9..=12 => {
            if avail_width >= 760.0 {
                4
            } else {
                3
            }
        }
        _ => 4,
    }
}

/// Draws the match tiles in rows of columns sized to the width, centred when there is room, with the gaps between them.
pub(in crate::view::match_grid) fn draw_tile_grid(
    session: &MatchModeSession,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    p: &Palette,
    s: &Style,
) {
    let avail = ui.available_width();
    let cols = grid_columns(session.tiles.len(), avail);
    let gaps = TILE_GAP * cols.saturating_sub(1) as f32;
    let col_width = ((avail - gaps) / cols as f32).clamp(120.0, 280.0);
    let grid_width = col_width * cols as f32 + gaps;
    let left_pad = ((avail - grid_width) * 0.5).max(0.0);
    let tile_size = Vec2::new(col_width, TILE_HEIGHT);
    let rows = session.tiles.len().div_ceil(cols);

    for row in 0..rows {
        ui.horizontal(|ui| {
            if left_pad > 0.0 {
                ui.add_space(left_pad);
            }
            ui.spacing_mut().item_spacing.x = TILE_GAP;
            for col in 0..cols {
                let idx = row * cols + col;
                if let Some(tile) = session.tiles.get(idx) {
                    draw_tile(tile, tile_size, ui, out, p, s);
                }
            }
        });
        ui.add_space(TILE_GAP);
    }
}

/// Draws the full match mode screen: headline, scope/filter controls, HUD, and tile grid or empty/victory state.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(match_state) = state.match_state.as_deref() else {
        out.push(Msg::Match(MatchMsg::StartFromVault));
        return;
    };

    let pal = palette_of(ui);
    let s = style_of(&pal);

    headline(ui);
    ui.add_space(8.0);
    match_controls::draw_controls(state, match_state, ui, out, &pal);
    ui.add_space(8.0);

    if match_state.loading || match_state.error.is_some() || match_state.pairs_source.len() < 2 {
        match_controls::draw_empty_state(match_state, ui, out, &pal);
        return;
    }

    let session = &match_state.session;
    if !session.completed {
        ui.ctx().request_repaint();
    }
    match_controls::draw_hud(match_state, ui, out, &pal);
    ui.add_space(12.0);

    if session.completed {
        match_victory::draw(state, match_state, ui, out, &pal);
    } else {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                draw_tile_grid(session, ui, out, &pal, &s);
            });
    }
}
