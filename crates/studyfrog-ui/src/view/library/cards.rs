//! The stack cards of the overview: a grid of three per row, each with its counts and daily limits.

use eframe::egui::{self, RichText};
use studyfrog_core::scheduler::{Scheduler, scheduler_name};
use studyfrog_store::overview::{StackRow, VaultOverview};

use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::msg::MsgBrowse;
use crate::state::Selection;
use crate::theme::palette_of;
use crate::view::kit;

/// How many stack cards sit in one row of the overview.
const COLUMNS: usize = 3;

/// A daily limit as text, or a dash when the stack has none.
fn limit(n: Option<u32>) -> String {
    n.map_or_else(|| "–".to_owned(), |v| v.to_string())
}

/// The scheduler's name, marked "(default)" when the stack uses the vault's choice.
fn scheduler_text(row: &StackRow, default: Scheduler) -> String {
    match row.scheduler {
        Some(s) => scheduler_name(s).to_owned(),
        None => format!("{} (default)", scheduler_name(default)),
    }
}

/// The grid of stack cards; a click opens the stack, and a dropped item moves into it.
pub(super) fn stack_cards(
    o: &VaultOverview,
    default: Scheduler,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    for row in o.stacks.chunks(COLUMNS) {
        ui.columns(COLUMNS, |cols| {
            for (col, s) in cols.iter_mut().zip(row) {
                let id = format!("stack-card-{}", s.folder);
                let (_, dropped) =
                    col.dnd_drop_zone::<studyfrog_core::uid::Uid, ()>(egui::Frame::new(), |ui| {
                        if kit::card_button(ui, &id, |ui| stack_card(o, s, default, ui)) {
                            out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
                                s.folder.clone(),
                            ))));
                        }
                    });
                if let Some(uid) = dropped {
                    out.push(Msg::Library(LibraryMsg::Bulk(
                        crate::library_bulk::BulkMsg::MoveOne(
                            *uid,
                            studyfrog_service::bulk::BulkEdit::AddTo(s.folder.clone()),
                        ),
                    )));
                }
            }
        });
        ui.add_space(4.0);
    }
}

/// The contents of one stack card: title, parent, subjects, counts and daily limits.
fn stack_card(o: &VaultOverview, s: &StackRow, default: Scheduler, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    ui.set_min_height(86.0);
    ui.label(
        RichText::new(&s.title)
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    let place = match &s.parent {
        Some(f) => o
            .stacks
            .iter()
            .find(|x| x.folder == *f)
            .map_or("inside another stack", |x| x.title.as_str()),
        None => "",
    };
    if !place.is_empty() {
        ui.label(
            RichText::new(format!("in {place}"))
                .small()
                .color(p.text_weak),
        );
    }
    if !s.subjects.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for name in &s.subjects {
                kit::pill(ui, name, p.success);
            }
        });
    }
    ui.horizontal_wrapped(|ui| {
        for (n, word, color) in [
            (s.cards, "cards", p.accent),
            (s.notes, "notes", p.text_weak),
            (s.questions, "questions", p.text_weak),
        ] {
            if n > 0 {
                kit::pill(ui, &format!("{n} {word}"), color);
            }
        }
        if s.cards + s.notes + s.questions == 0 {
            kit::pill(ui, "empty", p.text_weak);
        }
    });
    ui.label(
        RichText::new(format!(
            "{} · {} new / {} reviews a day",
            scheduler_text(s, default),
            limit(s.daily_new_limit),
            limit(s.daily_review_limit)
        ))
        .small()
        .color(p.text_weak),
    );
}
