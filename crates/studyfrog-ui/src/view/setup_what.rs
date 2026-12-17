//! Step 1 of the run setup: which stacks, kinds and tags.
use crate::msg::MsgRehearsal;

use eframe::egui::{self, RichText};
use studyfrog_core::plan::ItemKind;

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::setup::SetupEdit;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

/// The kinds of item, each with its label key.
const KINDS: [(ItemKind, &str); 3] = [
    (ItemKind::Note, "setup-kind-notes"),
    (ItemKind::Card, "setup-kind-cards"),
    (ItemKind::Question, "setup-kind-questions"),
];

/// Pushes a setup edit onto the output as a rehearsal message.
fn edit(out: &mut Vec<Msg>, e: SetupEdit) {
    out.push(Msg::Rehearsal(MsgRehearsal::Setup(e)));
}

/// Whether `folder` is somewhere inside `outer`.
pub fn inside(folder: &str, outer: &str) -> bool {
    folder.starts_with(&format!("{outer}/")) && folder != outer
}

/// Stacks in a card, then the kinds and the tags in another.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let form = &state.rehearse.form;
    let lang = &state.lang;
    kit::group(ui, &label(lang, "setup-stacks-group"), |ui| {
        let Some(vault) = &state.vault else { return };
        let stacks = &vault.overview.stacks;
        for s in stacks {
            let nested: Vec<_> = stacks
                .iter()
                .filter(|x| inside(&x.folder, &s.folder))
                .collect();
            let mut on = form.stacks.contains(&s.uid);
            let items = (s.notes + s.cards + s.questions).to_string();
            ui.horizontal(|ui| {
                ui.add_space(18.0 * super::library::depth(stacks, s) as f32);
                if ui.checkbox(&mut on, &s.title).changed() {
                    let mut uids = vec![s.uid];
                    uids.extend(nested.iter().map(|x| x.uid));
                    edit(out, SetupEdit::Stacks(uids, on));
                }
                let weak = palette_of(ui).text_weak;
                let inside = if nested.is_empty() {
                    String::new()
                } else {
                    let count = nested.len().to_string();
                    label_args(lang, "setup-stacks-nested", &[("count", &count)])
                };
                let text = label_args(
                    lang,
                    "setup-stacks-items",
                    &[("items", &items), ("inside", &inside)],
                );
                ui.label(RichText::new(text).color(weak));
            });
        }
        if stacks.is_empty() {
            ui.label(label(lang, "setup-stacks-empty"));
        }
    });
    kit::group(ui, &label(lang, "setup-narrow-group"), |ui| {
        ui.label(label(lang, "setup-kinds-label"));
        ui.horizontal(|ui| {
            for (kind, key) in KINDS {
                let mut on = form.kinds.contains(&kind);
                if ui.checkbox(&mut on, label(lang, key)).changed() {
                    edit(out, SetupEdit::Kind(kind, on));
                }
            }
            ui.weak(label(lang, "setup-kinds-none-note"));
        });
        ui.add_space(6.0);
        if let Some(text) = text_field(
            ui,
            &label(lang, "setup-tags-field"),
            &form.tags,
            &label(lang, "setup-tags-placeholder"),
            1,
        ) {
            edit(out, SetupEdit::Tags(text));
        }
    });
}

/// The timing of a memory game: open-ended, or a countdown of each option in seconds.
pub(super) fn timing_choice(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    use studyfrog_rehearsal::memory_summary::{MemoryTimer, TIME_ATTACK_OPTIONS_SEC};
    let lang = &state.lang;
    let current = state.rehearse.memory_timer;
    let options = std::iter::once((
        MemoryTimer::Stopwatch,
        label(lang, "setup-timing-stopwatch").into_owned(),
    ))
    .chain(TIME_ATTACK_OPTIONS_SEC.iter().map(|s| {
        let seconds = s.to_string();
        (
            MemoryTimer::TimeAttack(*s),
            label_args(lang, "setup-timing-seconds", &[("seconds", &seconds)]),
        )
    }));
    for (option, text) in options {
        let hint = match option {
            MemoryTimer::Stopwatch => label(lang, "setup-timing-stopwatch-hint").into_owned(),
            MemoryTimer::TimeAttack(s) => {
                let seconds = s.to_string();
                label_args(
                    lang,
                    "setup-timing-countdown-hint",
                    &[("seconds", &seconds)],
                )
            }
        };
        if ui
            .selectable_label(current == option, text)
            .on_hover_text(hint)
            .clicked()
        {
            out.push(Msg::Memory(crate::setup::memory::MemoryMsg::Mode(option)));
        }
    }
}
