use super::*;

#[test]
pub(super) fn the_link_brings_back_answers_logs_and_events_from_the_instance() {
    let (vault, logs) = (sample_vault("console-link"), temp_dir("console-link-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let bus = bus_new();
    e.events = Some(bus.clone());
    let (inbox, jobs) = channel();
    let mut ctx = conn_ctx(inbox, &logs.path, || {});
    ctx.events = Some(bus);
    #[cfg(unix)]
    let link = link_new(Some(ctx), None);
    #[cfg(not(unix))]
    let link = link_new(Some(ctx));
    let serve = |e: &mut Engine| {
        if let Job::Run(req, reply) = jobs.recv().unwrap() {
            reply.send(handle(e, &req)).unwrap();
        }
    };
    submit(&link, "item create note Hello --stack french");
    serve(&mut e);
    submit(&link, "bogus words");
    submit(&link, "logs --tail 1 --level warn");
    let mut lines = Vec::new();
    for _ in 0..200 {
        lines.extend(poll(&link));
        if lines.len() >= 4 {
            break;
        }
        let _ = channel::<()>()
            .1
            .recv_timeout(std::time::Duration::from_millis(10));
    }
    let entries: Vec<_> = lines
        .into_iter()
        .map(|m| match m {
            Msg::Console(ConsoleMsg::Line(l)) => entry_of(&l, 0.0),
            other => panic!("{other:?}"),
        })
        .collect();
    let kinds: Vec<EntryKind> = entries.iter().map(|x| x.kind).collect();
    assert!(kinds.contains(&EntryKind::Event), "{entries:?}");
    assert!(kinds.contains(&EntryKind::Answer), "{entries:?}");
    assert!(
        entries.iter().any(|x| x.text.contains("\"entries\"")),
        "logs served: {entries:?}"
    );
    assert!(
        entries
            .iter()
            .any(|x| x.kind == EntryKind::Error && x.text.contains("unknown command bogus")),
        "{entries:?}"
    );
}
