use super::*;

#[test]
pub(super) fn items_and_stacks_are_read_by_id_and_bad_ids_are_refused() {
    let vault = sample_vault("mcp-read");
    let mut c = ctx(&vault.path);
    let read = |c: &mut VaultCtx, uri: &str| {
        session(
            c,
            McpPolicy::default(),
            &[request(1, "resources/read", &json!({"uri": uri}))],
        )
        .remove(0)
    };
    let item = read(
        &mut c,
        &format!("studyfrog://items/{}", format_ulid(Uid(10))),
    );
    assert_eq!(item["result"]["contents"][0]["mimeType"], "text/markdown");
    let text = item["result"]["contents"][0]["text"].as_str().unwrap();
    assert!(text.contains("title: A") && text.contains("???"), "{text}");
    let stack = read(
        &mut c,
        &format!("studyfrog://stacks/{}", format_ulid(Uid(1))),
    );
    let stack: Value =
        serde_json::from_str(stack["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(stack["title"], "French");
    assert_eq!(stack["items"].as_array().unwrap().len(), 3);
    assert_eq!(
        read(
            &mut c,
            &format!("studyfrog://items/{}", format_ulid(Uid(999)))
        )["error"]["code"],
        -32002
    );
    assert_eq!(
        read(
            &mut c,
            &format!("studyfrog://stacks/{}", format_ulid(Uid(999)))
        )["error"]["code"],
        -32002
    );
    assert_eq!(
        read(&mut c, "studyfrog://items/not-an-id")["error"]["code"],
        -32002,
        "not an id, and no item has it as its key"
    );
    assert_eq!(
        read(&mut c, "studyfrog://diary/not-a-date")["error"]["code"],
        -32602
    );
    assert_eq!(
        read(&mut c, "studyfrog://nothing/here")["error"]["code"],
        -32002
    );
}
