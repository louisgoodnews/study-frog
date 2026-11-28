#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Headless and `egui_kittest` tests for Match Mode debrief, anti-farming nudge, and drill launch.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::views::{assert_all_named, harness};
use egui_kittest::kittest::Queryable;
use studyfrog_core::plan::ScheduleEffect;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunMode;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_rehearsal::match_mode::{TileKind, match_session_new};
use studyfrog_service::match_pairs::MatchFilter;
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::open_vault;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};
use studyfrog_ui::effect::{Effect, EffectVault};
use studyfrog_ui::exec::{Worker, execute, worker_new};
use studyfrog_ui::match_ui::MatchMsg;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::Screen;

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const DAY_MS: i64 = 86_400_000;
const T0: i64 = 1_800_000_000_000;

fn temp_vault(label: &str) -> Dir {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sf_{label}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    Dir(dir)
}

fn put_card(root: &Path, rel: &str, uid: u128, front: &str, back: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let id = format_ulid(Uid(uid));
    let body = format!("---\nid: {id}\nkind: card\ntitle: {front}\n---\n{front}\n???\n{back}\n");
    fs::write(path, body).unwrap();
}

fn put_stack(root: &Path, rel: &str, uid: u128, title: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let id = format_ulid(Uid(uid));
    fs::write(
        path,
        format!("---\nid: {id}\nkind: stack\ntitle: {title}\n---\n"),
    )
    .unwrap();
}

fn run_effects(model: &mut Model, worker: &mut Worker, effects: Vec<Effect>, now_ns: i64) {
    let mut queue = effects;
    while !queue.is_empty() {
        let mut next = Vec::new();
        for fx in queue {
            for msg in execute(worker, fx, now_ns) {
                next.extend(apply(model, msg));
            }
        }
        queue = next;
    }
}

fn open_and_enter_match(dir: &Path, now_ns: i64) -> (Model, Worker) {
    let mut worker = worker_new(None);
    let mut model = Model::default();
    model.state.app.tutorial_offered = true;
    let open = vec![Effect::Vault(EffectVault::OpenVault(
        dir.to_str().unwrap().into(),
    ))];
    run_effects(&mut model, &mut worker, open, now_ns);
    let nav_fx = apply(&mut model, Msg::Vault(MsgVault::Navigate(Screen::Match)));
    run_effects(&mut model, &mut worker, nav_fx, now_ns);
    (model, worker)
}

fn seed_mastered(session: &studyfrog_service::session::VaultSession, uid: Uid) {
    let params = params_default();
    let mut prev = None;
    for day in [0, 2, 7] {
        let (r, mem) = apply_rating(
            prev.as_ref(),
            uid,
            Rating::Easy,
            UnixMs(T0 + day * DAY_MS),
            &params,
        );
        insert_review(&session.conn, &r).unwrap();
        save_mem_state(&session.conn, uid, &mem).unwrap();
        prev = Some(mem);
    }
}

fn tile_idx(model: &Model, pair_id: usize, kind: TileKind) -> usize {
    let tiles = &model.state.match_state.as_ref().unwrap().session.tiles;
    tiles
        .iter()
        .position(|t| t.pair_id == pair_id && t.kind == kind)
        .unwrap()
}

fn match_all(model: &mut Model, count: usize) {
    for pid in 0..count {
        let (p, a) = (
            tile_idx(model, pid, TileKind::Prompt),
            tile_idx(model, pid, TileKind::Answer),
        );
        let _ = apply(model, Msg::Match(MatchMsg::SelectTile(p)));
        let _ = apply(model, Msg::Match(MatchMsg::SelectTile(a)));
    }
}

#[test]
fn vault_match_defaults_due_first_renders_debrief_and_launches_practice_drill() {
    let dir = temp_vault("match_debrief_ui");
    put_stack(&dir.0, "stack/_stack.md", 1, "Core");
    for i in 1..=3u128 {
        put_card(
            &dir.0,
            &format!("stack/c{i}.md"),
            10 + i,
            &format!("Prompt {i}"),
            &format!("Answer {i}"),
        );
    }

    let now_ns = T0 * 1_000_000;
    let (mut model, mut worker) = open_and_enter_match(&dir.0, now_ns);
    let ms = model.state.match_state.as_ref().unwrap();
    assert_eq!(ms.filter, MatchFilter::DueFirst);
    assert_eq!(ms.entry_pool.len(), 3);
    assert_eq!(ms.round_entries.len(), 3);

    let (p0, a1) = (
        tile_idx(&model, 0, TileKind::Prompt),
        tile_idx(&model, 1, TileKind::Answer),
    );
    let _ = apply(&mut model, Msg::Match(MatchMsg::SelectTile(p0)));
    let _ = apply(&mut model, Msg::Match(MatchMsg::SelectTile(a1)));
    match_all(&mut model, 3);

    let ms_done = model.state.match_state.as_ref().unwrap();
    let debrief = ms_done.debrief.as_ref().expect("debrief built");
    let expected_uids: Vec<Uid> = debrief
        .missed_pair_ids
        .iter()
        .map(|&pid| ms_done.round_entries[pid].uid)
        .collect();
    assert_eq!(expected_uids.len(), 2);

    let mut h = harness(model);
    h.run_steps(4);
    assert!(h.query_by_label("Match Complete").is_some());
    assert!(
        h.query_by_label_contains("First-try accuracy: 33%")
            .is_some()
    );
    assert_eq!(h.query_all_by_label_contains("Confused with:").count(), 2);
    assert!(h.query_by_label("Drill missed items (2)").is_some());
    assert_all_named(&h, "match debrief screen");

    h.get_by_label("Drill missed items (2)").click();
    h.run_steps(2);
    let (mut model, effects) = h.into_state();
    run_effects(&mut model, &mut worker, effects, now_ns);

    assert_eq!(model.state.screen, Screen::Rehearse);
    let run = &model.state.rehearse.run.as_ref().unwrap().session.run;
    assert_eq!(run.mode, RunMode::Flip);
    assert_eq!(run.plan.effect, ScheduleEffect::PracticeOnly);
    assert_eq!(run.queue, expected_uids);
}

#[test]
fn mastered_only_round_shows_anti_farming_nudge_and_switches_to_due_first() {
    let dir = temp_vault("match_nudge_ui");
    put_stack(&dir.0, "mastered/_stack.md", 1, "Mastered");
    put_stack(&dir.0, "due/_stack.md", 2, "Due");
    put_card(&dir.0, "mastered/m1.md", 21, "Mastered P1", "Mastered A1");
    put_card(&dir.0, "mastered/m2.md", 22, "Mastered P2", "Mastered A2");
    put_card(&dir.0, "due/d1.md", 30, "Due P1", "Due A1");
    {
        let (session, _) = open_vault(dir.0.to_str().unwrap()).unwrap();
        seed_mastered(&session, Uid(21));
        seed_mastered(&session, Uid(22));
    }

    let now_ns = (T0 + 8 * DAY_MS) * 1_000_000;
    let (mut model, mut worker) = open_and_enter_match(&dir.0, now_ns);
    let fx = apply(
        &mut model,
        Msg::Match(MatchMsg::SetFilter(MatchFilter::All)),
    );
    run_effects(&mut model, &mut worker, fx, now_ns);

    let ms = model.state.match_state.as_mut().unwrap();
    ms.round_entries = ms
        .entry_pool
        .iter()
        .filter(|e| e.uid != Uid(30))
        .cloned()
        .collect();
    ms.pairs_source = ms
        .round_entries
        .iter()
        .map(|e| (e.prompt.clone(), e.answer.clone()))
        .collect();
    ms.session = match_session_new(&ms.pairs_source, 0, 5);
    match_all(&mut model, 2);

    let mut h = harness(model);
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("This round covered mastered items only")
            .is_some()
    );
    assert!(h.query_by_label("Switch to Due first").is_some());
    assert_all_named(&h, "match mastered-only anti-farming nudge");

    h.get_by_label("Switch to Due first").click();
    h.run_steps(2);
    let (model, _) = h.into_state();
    assert_eq!(
        model.state.match_state.as_ref().unwrap().filter,
        MatchFilter::DueFirst
    );
}
