use super::*;
use crate::model::ui_language::{label, label_args};

/// A chip let go of: which entry, and where.
pub struct Dropped {
    pub(super) stack: Option<Uid>,
    pub(super) from: i64,
    pub(super) at: Pos2,
}

/// Pushes a review message, wrapped as a plan message, onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ReviewMsg) {
    out.push(Msg::Plan(PlanMsg::Reviews(m)));
}

/// The stack's title, or "Inbox".
pub fn title_of(state: &State, stack: Option<Uid>) -> String {
    let found = stack.and_then(|u| {
        let stacks = &state.vault.as_ref()?.overview.stacks;
        stacks.iter().find(|s| s.uid == u).map(|s| s.title.clone())
    });
    found.unwrap_or_else(|| label(&state.lang, "calendar-reviews-inbox").into_owned())
}

/// Returns the planned review entries falling on the day, limited to the scope stack when one is given.
pub(in super::super) fn on_day(state: &State, day: Date, scope: Option<Uid>) -> Vec<&PlanEntry> {
    let n = date_to_days(day);
    state
        .planner
        .reviews
        .iter()
        .filter(|e| e.day == n && scope.is_none_or(|u| e.stack == Some(u)))
        .collect()
}

/// Describes a planned review in one line: the stack's title and how many of its items are due out of the stack's size.
pub(in super::super) fn line(state: &State, e: &PlanEntry) -> String {
    label_args(
        &state.lang,
        "calendar-reviews-line",
        &[
            ("title", &title_of(state, e.stack)),
            ("due", &e.items.len().to_string()),
            ("total", &e.stack_size.to_string()),
        ],
    )
}

/// Draws the clickable chip of a planned review in its cell, named by its description, and returns its response.
pub(in super::super) fn chip(
    state: &State,
    e: &PlanEntry,
    rect: Rect,
    ui: &mut egui::Ui,
) -> egui::Response {
    let pal = palette_of(ui);
    let id = ui.scope_id().with(("review-chip", e.stack, e.day));
    let r = ui.interact(rect, id, Sense::click_and_drag());
    let fill = if r.hovered() {
        tint(pal.accent, 50)
    } else {
        tint(pal.accent, 20)
    };
    ui.painter().rect(
        rect,
        3.0,
        fill,
        Stroke::new(1.0, pal.accent),
        egui::StrokeKind::Inside,
    );
    let line_text = line(state, e);
    ui.painter().with_clip_rect(rect).text(
        rect.left_center() + vec2(4.0, 0.0),
        Align2::LEFT_CENTER,
        &line_text,
        crate::typo::font(ui, crate::typo::Tier::Caption),
        pal.text,
    );
    let name = label_args(
        &state.lang,
        "calendar-reviews-chip-name",
        &[("line", &line_text)],
    );
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name.clone()));
    r
}

/// The chips of the planned reviews of `day`, from line `first` down. Returns the chips let go of.
pub fn day_chips(
    state: &State,
    day: Date,
    (cell, first): (Rect, usize),
    scope: Option<Uid>,
    (ui, out): (&mut egui::Ui, &mut Vec<Msg>),
) -> Vec<Dropped> {
    let mut dropped = Vec::new();
    for (i, e) in on_day(state, day, scope).into_iter().enumerate() {
        let top = cell.top() + 24.0 + (first + i) as f32 * 17.0;
        let rect = Rect::from_min_size(
            egui::pos2(cell.left() + 4.0, top),
            vec2(cell.width() - 8.0, 15.0),
        );
        if rect.bottom() > cell.bottom() {
            break;
        }
        let r = chip(state, e, rect, ui);
        if r.clicked() {
            send(out, ReviewMsg::OpenStack(e.stack));
        }
        if r.drag_stopped()
            && let Some(at) = ui.input(|i| i.pointer.interact_pos())
        {
            dropped.push(Dropped {
                stack: e.stack,
                from: e.day,
                at,
            });
        }
        if r.dragged() {
            r.clone().on_hover_text(label_args(
                &state.lang,
                "calendar-reviews-drop-hint",
                &[("line", &line(state, e))],
            ));
        }
        r.context_menu(|ui| {
            let lang = &state.lang;
            if let Some(stack_uid) = e.stack
                && ui
                    .button(label(lang, "calendar-reviews-rehearse-stack"))
                    .on_hover_text(label(lang, "calendar-reviews-rehearse-stack-hint"))
                    .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Rehearse(stack_uid)));
                ui.close();
            }
            if ui
                .button(label(lang, "calendar-reviews-move-other"))
                .on_hover_text(label(lang, "calendar-reviews-move-other-hint"))
                .clicked()
            {
                out.push(Msg::Plan(PlanMsg::Select(day)));
                send(out, ReviewMsg::OpenMove(e.stack, e.day));
                ui.close();
            }
        });
    }
    dropped
}
