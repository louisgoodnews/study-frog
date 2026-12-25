use super::*;
use crate::model::ui_language::{LangState, label_args};

/// Draws one day cell of the month grid with its sessions and planned reviews for the scope, and returns its rectangle and any reviews dropped onto it.
pub(in super::super) fn day_cell(
    state: &State,
    (day, scope): (Date, Option<Uid>),
    size: egui::Vec2,
    (ui, out): (&mut egui::Ui, &mut Vec<Msg>),
) -> (Rect, Vec<calendar_reviews::Dropped>) {
    let p = &state.planner;
    let pal = palette_of(ui);
    let entries: Vec<(&Occurrence, &Session)> = p
        .shown
        .iter()
        .filter(|o| o.date == day)
        .filter_map(|o| {
            p.sessions
                .iter()
                .find(|s| s.id == o.session)
                .map(|s| (o, s))
        })
        .filter(|(_, s)| scope.is_none_or(|u| s.stack == Some(u)))
        .collect();
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let name = if entries.is_empty() {
        day.day.to_string()
    } else {
        format!("{} · {}", day.day, entries.len())
    };
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name.clone()));
    let selected = day == p.selected;
    let fill = if selected {
        tint(pal.accent, 40)
    } else if response.hovered() {
        pal.surface_hover
    } else {
        pal.surface
    };
    let edge = if day == p.today {
        pal.accent
    } else {
        pal.border
    };
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        6.0,
        fill,
        Stroke::new(if day == p.today { 1.5 } else { 1.0 }, edge),
        egui::StrokeKind::Inside,
    );
    let in_month = (day.year, day.month) == p.month;
    let ink = if in_month { pal.text } else { pal.text_weak };
    painter.text(
        rect.left_top() + vec2(6.0, 4.0),
        Align2::LEFT_TOP,
        day.day.to_string(),
        crate::typo::font(ui, crate::typo::Tier::Label),
        ink,
    );
    let used = chips(&painter, rect, &entries, &pal, &state.lang);
    let reviews = calendar_reviews::day_chips(state, day, (rect, used), scope, (ui, out));
    let due = homework_marks::due_for(p, day, scope);
    let tip = match p.homework_now {
        Some(now) if !due.is_empty() => {
            format!(
                "{}\n{}",
                format_date(day),
                homework_marks::tooltip(&due, now)
            )
        }
        _ => format_date(day),
    };
    if let Some(now) = p.homework_now {
        homework_marks::draw_dots(&painter, rect, &due, now, &pal);
    }
    if response.on_hover_text(tip).clicked() {
        plan(out, PlanMsg::Select(day));
    }
    (rect, reviews)
}

/// Draws the session chips and returns how many lines they took.
pub(in super::super) fn chips(
    painter: &egui::Painter,
    rect: Rect,
    entries: &[(&Occurrence, &Session)],
    pal: &Palette,
    lang: &LangState,
) -> usize {
    for (i, (_, s)) in entries.iter().take(CHIPS).enumerate() {
        let top = rect.top() + 24.0 + i as f32 * 17.0;
        let chip = Rect::from_min_size(
            egui::pos2(rect.left() + 4.0, top),
            vec2(rect.width() - 8.0, 15.0),
        );
        if chip.bottom() > rect.bottom() {
            return i;
        }
        let color = kind_color(pal, s.kind);
        painter.rect_filled(chip, 3.0, tint(color, 60));
        let clipped = painter.with_clip_rect(chip);
        clipped.text(
            chip.left_center() + vec2(4.0, 0.0),
            Align2::LEFT_CENTER,
            &s.title,
            crate::typo::painter_font(painter, crate::typo::Tier::Caption),
            pal.text,
        );
    }
    if entries.len() > CHIPS {
        let count = (entries.len() - CHIPS).to_string();
        let more = label_args(lang, "calendar-grid-more", &[("count", &count)]);
        painter.text(
            rect.right_bottom() - vec2(6.0, 3.0),
            Align2::RIGHT_BOTTOM,
            more,
            crate::typo::painter_font(painter, crate::typo::Tier::Caption),
            pal.text_weak,
        );
    }
    entries.len().min(CHIPS)
}
