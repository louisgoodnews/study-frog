use super::*;

/// The height of the match headline, in points.
pub(in super::super) const HEADER_HEIGHT: f32 = 64.0;

/// The space between match tiles, in points.
pub(in super::super) const TILE_GAP: f32 = 10.0;

/// The height of a match tile, in points.
pub(in super::super) const TILE_HEIGHT: f32 = 96.0;

/// Draws the Match headline panel.
pub(in super::super) fn headline(ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(crate::view::games::ui_text("setup-mode-match"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
}

/// Returns the fill, stroke and text colour of a match tile for its status: idle, selected, mismatch or matched.
pub(in super::super) fn tile_visuals(
    status: TileStatus,
    p: &Palette,
    s: &Style,
) -> (Color32, Stroke, Color32) {
    match status {
        TileStatus::Idle => (s.card, Stroke::new(1.0, s.card_edge), p.text),
        TileStatus::Selected => (
            crate::theme::tint(p.accent, 40),
            Stroke::new(2.5, p.accent),
            p.accent,
        ),
        TileStatus::Mismatch { .. } => (
            crate::theme::tint(p.danger, 40),
            Stroke::new(2.5, p.danger),
            p.danger,
        ),
        TileStatus::Matched => (Color32::TRANSPARENT, Stroke::NONE, Color32::TRANSPARENT),
    }
}

/// Shortens tile text to the maximum number of characters, cutting at a word boundary when one is near, and tells whether it was cut.
pub(in super::super) fn truncate_tile_text(text: &str, max_chars: usize) -> (String, bool) {
    let count = text.chars().count();
    if count <= max_chars {
        return (text.to_owned(), false);
    }
    let keep = max_chars.saturating_sub(3);
    let mut clipped: String = text.chars().take(keep).collect();
    if let Some(pos) = clipped.rfind(' ')
        && pos > keep / 2
    {
        clipped.truncate(pos);
    }
    clipped.push_str("...");
    (clipped, true)
}

/// Draws one match tile with its badge and text, or leaves its space empty once the tile is matched.
pub(in super::super) fn draw_tile(
    tile: &MatchTile,
    size: Vec2,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    p: &Palette,
    s: &Style,
) {
    if tile.status == TileStatus::Matched {
        ui.allocate_exact_size(size, Sense::hover());
        return;
    }

    let (bg, stroke, text_color) = tile_visuals(tile.status, p, s);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &tile.text));

    let fill = if resp.hovered() && tile.status == TileStatus::Idle {
        p.surface_hover
    } else {
        bg
    };

    let radius = CornerRadius::same(CARD_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter()
        .rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);

    let badge = crate::view::games::ui_text(match tile.kind {
        TileKind::Prompt => "games-match-badge-prompt",
        TileKind::Answer => "games-match-badge-answer",
    });
    let badge_font = crate::typo::font(ui, crate::typo::Tier::Caption);
    let badge_pos = egui::pos2(rect.left() + 10.0, rect.top() + 6.0);
    ui.painter().text(
        badge_pos,
        egui::Align2::LEFT_TOP,
        badge,
        badge_font,
        p.text_weak,
    );

    let inner = rect.shrink2(Vec2::new(10.0, 18.0));
    let max_chars = ((inner.width() / 7.5).max(16.0) * 3.0) as usize;
    let (shown, truncated) = truncate_tile_text(&tile.text, max_chars);

    let body_size = crate::typo::size(ui, crate::typo::Tier::Body);
    let galley = ui.painter().layout(
        shown,
        egui::FontId::proportional(body_size),
        text_color,
        inner.width().max(24.0),
    );
    let clipped_painter = ui.painter().with_clip_rect(inner);
    let y = (inner.center().y - galley.size().y * 0.5).max(inner.top());
    let x = inner.center().x - galley.size().x * 0.5;
    clipped_painter.galley(egui::pos2(x, y), galley, text_color);

    let clicked = if truncated {
        resp.on_hover_text(&tile.text).clicked()
    } else {
        resp.clicked()
    };
    if clicked {
        out.push(Msg::Match(MatchMsg::SelectTile(tile.id)));
    }
}

/// Returns the number of tile columns: two on a narrow width, otherwise a count that depends on how many tiles there are.
pub(in super::super) fn grid_columns(tile_count: usize, avail_width: f32) -> usize {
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
