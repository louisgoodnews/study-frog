use super::*;
use crate::model::ui_language::{LangState, label_args};

/// Draws one hour row of the week grid: its time label and a clickable slot for each day.
pub(in super::super) fn draw_hour_row(
    params: &WeekRowParams<'_>,
    hour: u16,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let row_min = hour * 60;
    let row_max = row_min + 60;

    ui.horizontal(|ui| {
        // Time label column (e.g. 09:00)
        let (t_rect, _) = ui.allocate_exact_size(vec2(TIME_COL_WIDTH, ROW_HEIGHT), Sense::hover());
        ui.painter().text(
            t_rect.center_top(),
            egui::Align2::CENTER_TOP,
            format!("{hour:02}:00"),
            egui::FontId::monospace(crate::typo::size(ui, crate::typo::Tier::Caption)),
            pal.text_weak,
        );

        // 7 day slots
        for &day in params.days {
            let (rect, resp) =
                ui.allocate_exact_size(vec2(params.col_width, ROW_HEIGHT), Sense::click());
            if resp.clicked() {
                out.push(Msg::Plan(PlanMsg::Select(day)));
            }
            ui.painter().rect_stroke(
                rect,
                0.0,
                egui::Stroke::new(0.5, pal.border.gamma_multiply(0.3)),
                egui::StrokeKind::Inside,
            );

            // Filter occurrences for this day & hour slot
            let slot_events: Vec<&Occurrence> = params
                .occurrences
                .iter()
                .filter(|o| o.date == day && o.start_minute >= row_min && o.start_minute < row_max)
                .filter(|o| {
                    params.scope.is_none_or(|u| {
                        params
                            .state
                            .planner
                            .sessions
                            .iter()
                            .any(|s| s.id == o.session && s.stack == Some(u))
                    })
                })
                .collect();

            for (idx, &occ) in slot_events.iter().enumerate() {
                if let Some(session) = params
                    .state
                    .planner
                    .sessions
                    .iter()
                    .find(|s| s.id == occ.session)
                {
                    draw_event_chip(&params.state.lang, rect, idx, session, occ, (ui, out));
                }
            }
        }
    });
}

/// Draws the chip of one event in its cell at the given stacking index, coloured by its kind and labelled with its time and title.
pub(in super::super) fn draw_event_chip(
    lang: &LangState,
    cell: egui::Rect,
    idx: usize,
    s: &Session,
    occ: &Occurrence,
    (ui, out): (&mut egui::Ui, &mut Vec<Msg>),
) {
    let pal = palette_of(ui);
    let offset_y = (idx as f32) * 20.0;
    if offset_y + 18.0 > cell.height() {
        return;
    }
    let chip_rect = egui::Rect::from_min_size(
        egui::pos2(cell.min.x + 2.0, cell.min.y + 2.0 + offset_y),
        vec2(cell.width() - 4.0, 18.0),
    );

    let base_color = kind_color(&pal, s.kind);
    ui.painter()
        .rect_filled(chip_rect, 3.0, base_color.gamma_multiply(0.22));
    ui.painter().rect_stroke(
        chip_rect,
        3.0,
        egui::Stroke::new(1.0, base_color),
        egui::StrokeKind::Inside,
    );

    let time_str = format_minute(occ.start_minute);
    let text = format!("{time_str} {}", s.title);
    let resp = ui.allocate_rect(chip_rect, Sense::click());
    if resp.clicked() {
        out.push(Msg::Plan(PlanMsg::Select(occ.date)));
        out.push(Msg::Plan(PlanMsg::Edit(s.id)));
    }
    resp.on_hover_ui(|ui| {
        kit::pill(ui, event_kind_name(s.kind), base_color);
        ui.label(RichText::new(&s.title).strong());
        let date = format_date(occ.date);
        let minutes = occ.duration_min.to_string();
        ui.label(label_args(
            lang,
            "calendar-week-duration-row",
            &[("date", &date), ("minutes", &minutes)],
        ));
        if !s.notes.is_empty() {
            ui.label(&s.notes);
        }
    });

    let text_rect = chip_rect.shrink2(vec2(3.0, 1.0));
    ui.painter().text(
        text_rect.left_center(),
        egui::Align2::LEFT_CENTER,
        text,
        crate::typo::font(ui, crate::typo::Tier::Caption),
        pal.text,
    );
}
