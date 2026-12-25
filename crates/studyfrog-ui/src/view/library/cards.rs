//! The stack cards of the overview: a grid of three per row, each with its counts and daily limits.

use eframe::egui::{self, RichText};
use studyfrog_core::scheduler::{Scheduler, scheduler_name};
use studyfrog_store::overview::{StackRow, VaultOverview};

use crate::library_ui::LibraryMsg;
use crate::model::ui_language::{LangState, label, label_args};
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
fn scheduler_text(lang: &LangState, row: &StackRow, default: Scheduler) -> String {
    match row.scheduler {
        Some(s) => scheduler_name(s).to_owned(),
        None => label_args(
            lang,
            "library-cards-scheduler-default",
            &[("name", scheduler_name(default))],
        ),
    }
}

/// The grid of stack cards; a click opens the stack, and a dropped item moves into it.
pub(super) fn stack_cards(
    lang: &LangState,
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
                        if kit::card_button(ui, &id, |ui| stack_card(lang, o, s, default, ui)) {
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
fn stack_card(
    lang: &LangState,
    o: &VaultOverview,
    s: &StackRow,
    default: Scheduler,
    ui: &mut egui::Ui,
) {
    let p = palette_of(ui);
    ui.set_min_height(86.0);
    ui.label(
        RichText::new(&s.title)
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    let place = match &s.parent {
        Some(f) => o.stacks.iter().find(|x| x.folder == *f).map_or_else(
            || label(lang, "library-cards-inside-other").into_owned(),
            |x| x.title.clone(),
        ),
        None => String::new(),
    };
    if !place.is_empty() {
        ui.label(
            RichText::new(label_args(
                lang,
                "library-cards-in-place",
                &[("place", &place)],
            ))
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
        for (n, key, color) in [
            (s.cards, "library-cards-count-cards", p.accent),
            (s.notes, "library-cards-count-notes", p.text_weak),
            (s.questions, "library-cards-count-questions", p.text_weak),
        ] {
            if n > 0 {
                let count = n.to_string();
                kit::pill(ui, &label_args(lang, key, &[("n", &count)]), color);
            }
        }
        if s.cards + s.notes + s.questions == 0 {
            kit::pill(ui, label(lang, "library-cards-empty").as_ref(), p.text_weak);
        }
    });
    let sched = scheduler_text(lang, s, default);
    let new_lim = limit(s.daily_new_limit);
    let rev_lim = limit(s.daily_review_limit);
    let limits_text = label_args(
        lang,
        "library-cards-limits",
        &[
            ("scheduler", &sched),
            ("new", &new_lim),
            ("review", &rev_lim),
        ],
    );
    ui.label(RichText::new(limits_text).small().color(p.text_weak));
}
