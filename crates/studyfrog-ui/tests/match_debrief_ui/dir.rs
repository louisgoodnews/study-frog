use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) const DAY_MS: i64 = 86_400_000;

pub(super) const T0: i64 = 1_800_000_000_000;

pub(super) fn temp_vault(label: &str) -> Dir {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sf_{label}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    Dir(dir)
}

pub(super) fn put_card(root: &Path, rel: &str, uid: u128, front: &str, back: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let id = format_ulid(Uid(uid));
    let body = format!("---\nid: {id}\nkind: card\ntitle: {front}\n---\n{front}\n???\n{back}\n");
    fs::write(path, body).unwrap();
}

pub(super) fn put_stack(root: &Path, rel: &str, uid: u128, title: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let id = format_ulid(Uid(uid));
    fs::write(
        path,
        format!("---\nid: {id}\nkind: stack\ntitle: {title}\n---\n"),
    )
    .unwrap();
}

pub(super) fn run_effects(
    model: &mut Model,
    worker: &mut Worker,
    effects: Vec<Effect>,
    now_ns: i64,
) {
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

pub(super) fn open_and_enter_match(dir: &Path, now_ns: i64) -> (Model, Worker) {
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

pub(super) fn seed_mastered(session: &studyfrog_service::session::VaultSession, uid: Uid) {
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

pub(super) fn tile_idx(model: &Model, pair_id: usize, kind: TileKind) -> usize {
    let tiles = &model.state.match_state.as_ref().unwrap().session.tiles;
    tiles
        .iter()
        .position(|t| t.pair_id == pair_id && t.kind == kind)
        .unwrap()
}

pub(super) fn match_all(model: &mut Model, count: usize) {
    for pid in 0..count {
        let (p, a) = (
            tile_idx(model, pid, TileKind::Prompt),
            tile_idx(model, pid, TileKind::Answer),
        );
        let _ = apply(model, Msg::Match(MatchMsg::SelectTile(p)));
        let _ = apply(model, Msg::Match(MatchMsg::SelectTile(a)));
    }
}
