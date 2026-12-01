#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Helpers for the headless view tests.
use studyfrog_ui::msg::MsgRehearsal;
use studyfrog_ui::msg::MsgVault;

use egui_kittest::Harness;
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::settings::vault_settings_default;
use studyfrog_core::uid::Uid;
use studyfrog_store::overview::{Problem, StackRow, VaultOverview};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply, frame};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::VaultInfo;

pub type App = (Model, Vec<Effect>);

pub fn harness(model: Model) -> Harness<'static, App> {
    Harness::builder()
        .with_size(eframe::egui::vec2(1000.0, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (model, Vec::new()),
        )
}

pub fn stack(title: &str, folder: &str, notes: usize, cards: usize) -> StackRow {
    StackRow {
        uid: Uid(1),
        title: title.into(),
        folder: folder.into(),
        parent: None,
        subjects: Vec::new(),
        notes,
        cards,
        questions: 0,
        scheduler: None,
        daily_new_limit: Some(20),
        daily_review_limit: None,
        status: None,
        key: None,
        presentation: None,
        format_comparison: false,
    }
}

pub fn info() -> VaultInfo {
    VaultInfo {
        root: "/v/notes".into(),
        name: "notes".into(),
        overview: VaultOverview {
            stacks: vec![
                stack("French", "french", 1, 2),
                StackRow {
                    scheduler: Some(Scheduler::Sm2),
                    ..stack("Maths", "maths", 0, 5)
                },
            ],
            inbox_items: 3,
            problems: vec![Problem {
                path: "broken.md".into(),
                message: "missing `---` front-matter block".into(),
            }],
        },
        settings: vault_settings_default(),
        settings_error: None,
    }
}

pub fn open_model() -> Model {
    let mut m = Model::default();
    m.state.app.tutorial_offered = true; // the first-run offer has its own tests
    apply(&mut m, Msg::Vault(MsgVault::VaultOpened(Ok(info()))));
    apply(
        &mut m,
        Msg::Vault(MsgVault::Navigate(studyfrog_ui::state::Screen::Library)),
    );
    m
}

/// A model with a two-card run on screen (Paris / 7x8), content loaded, the first item shown.
pub fn running_model(mode: studyfrog_core::run::RunMode) -> Model {
    use studyfrog_core::plan::plan_spaced;
    use studyfrog_core::run::{Run, RunState};
    use studyfrog_service::content::ItemContent;
    let run = Run {
        uid: Uid(100),
        mode,
        plan: plan_spaced(),
        queue: vec![Uid(1), Uid(2)],
        state: RunState::Idle,
        started_at: None,
    };
    let mut m = open_model();
    apply(
        &mut m,
        Msg::Vault(MsgVault::Navigate(studyfrog_ui::state::Screen::Rehearse)),
    );
    m.state.now = 0.0;
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::RunReady(Ok(
            studyfrog_ui::msg::rehearsal::StartedRun {
                run,
                formats: Default::default(),
            },
        ))),
    );
    for (uid, prompt, answer) in [(1, "Capital of France?", "Paris"), (2, "7 x 8?", "56")] {
        let content = ItemContent {
            case: None,
            title: prompt.into(),
            prompt: prompt.into(),
            answer: answer.into(),
            previous: None,
            source: None,
            color: None,
            expected: None,
            occlusion: None,
            is_note: false,
            answer_type: None,
            comments: Vec::new(),
        };
        apply(
            &mut m,
            Msg::Rehearsal(MsgRehearsal::ItemLoaded(Uid(uid), Ok(content))),
        );
    }
    m
}

/// Every control must be reachable by a screen reader, so it needs a name.
pub fn assert_all_named(h: &Harness<'_, App>, screen: &str) {
    use eframe::egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    for role in [Role::Button, Role::TextInput, Role::Label] {
        for node in h.query_all_by_role(role) {
            // Static text carries its content as `value`; controls must have a real `label`.
            let n = node.accesskit_node();
            let name = if role == Role::Label {
                n.label().or_else(|| n.value())
            } else {
                n.label()
            };
            assert!(
                !name.unwrap_or_default().trim().is_empty(),
                "{screen}: a {role:?} has no accessible name"
            );
        }
    }
}

/// A row of the library list for tests: a card in the "french" stack with plain values.
pub fn lib_item(n: u128, title: &str) -> studyfrog_service::library_rows::LibraryItem {
    use studyfrog_core::plan::ItemKind;
    use studyfrog_core::priority::Priority;
    use studyfrog_core::query_eval::Row;
    use studyfrog_core::status::Status;
    studyfrog_service::library_rows::LibraryItem {
        references: Vec::new(),
        color: None,
        uid: Uid(n),
        row: Row {
            path: format!("french/{n}.md"),
            title: title.into(),
            body: String::new(),
            kind: ItemKind::Card,
            status: Status::New,
            stacks: vec!["french".into(), "French".into()],
            also_in: Vec::new(),
            subjects: Vec::new(),
            teachers: Vec::new(),
            tags: Vec::new(),
            priority: Priority::Medium,
            difficulty: None,
            familiarity: None,
            due_day: None,
            reviews: 0,
            created_day: None,
            updated_day: None,
            key: None,
        },
    }
}

/// A vault whose stacks have the given uids and folders (one card each), for the rehearse setup's
/// stack picks.
pub fn vault_with_stacks(stacks: &[(u128, &str)]) -> studyfrog_ui::state::VaultInfo {
    let mut info = info();
    info.overview.stacks = stacks
        .iter()
        .map(|(uid, folder)| StackRow {
            uid: Uid(*uid),
            ..stack(folder, folder, 1, 1)
        })
        .collect();
    info
}
