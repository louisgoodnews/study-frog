use super::*;

/// Whether a use of `name` after `at` is the argument of an `add` or `add_enabled` that has a hover
/// text in its chain.
pub(super) fn used_with_hover(text: &str, at: usize, name: &str) -> bool {
    let b = text.as_bytes();
    let end = (at + 4000).min(text.len());
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    for (off, _) in text[at..end].match_indices(name) {
        let u = at + off;
        let before = if u == 0 { b' ' } else { b[u - 1] };
        let after = b.get(u + name.len()).copied().unwrap_or(b' ');
        if is_word(before) || is_word(after) {
            continue;
        }
        let Some(open) = enclosing_open(b, u) else {
            continue;
        };
        if !(text[..open].ends_with(".add") || text[..open].ends_with(".add_enabled")) {
            continue;
        }
        let chain = &text[open..chain_end(b, close_of(b, open))];
        if HOVER.iter().any(|h| chain.contains(h)) {
            return true;
        }
    }
    false
}

/// Whether the call at `at` (its pattern `call`) is explained: its text, with the chain on it, or, for
/// a `Button::new` or `Button::selectable` passed to `add`, the chain on that `add`, names a hover text. A
/// `Button::` call bound to a name is explained when that name is added with a hover text.
pub(super) fn explained(text: &str, at: usize, call: &str) -> bool {
    let b = text.as_bytes();
    let (start, close) = if call.starts_with("Button::") {
        match enclosing_open(b, at) {
            Some(open)
                if text[..open].ends_with(".add") || text[..open].ends_with(".add_enabled") =>
            {
                let head = text[..open].rfind('.').unwrap_or(open);
                (head, close_of(b, open))
            }
            _ => (at, close_of(b, at + call.len() - 1)),
        }
    } else {
        (at, close_of(b, at + call.len() - 1))
    };
    let window = &text[start..chain_end(b, close)];
    if HOVER.iter().any(|h| window.contains(h)) {
        return true;
    }
    call.starts_with("Button::")
        && bound_name(text, at).is_some_and(|n| used_with_hover(text, at, &n))
}

/// Every call in the UI source that has no explanation: "file:line".
pub(super) fn unexplained() -> Vec<String> {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    files.sort();
    let mut missing = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        for call in CALLS {
            for (at, _) in text.match_indices(call) {
                let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
                let line_end = text[at..].find('\n').map_or(text.len(), |i| at + i);
                let line = &text[line_start..line_end];
                if line.trim_start().starts_with("//") || line.contains("fn ") {
                    continue;
                }
                if line.contains(CALLER_HOVER) {
                    continue;
                }
                if !explained(&text, at, call) {
                    let n = text[..at].matches('\n').count() + 1;
                    let shown = file.strip_prefix(&root).unwrap_or(&file).display();
                    missing.push(format!("{shown}:{n}"));
                }
            }
        }
    }
    missing
}

#[test]
pub(super) fn no_new_text_button_goes_without_a_hover_explanation() {
    let missing = unexplained();
    assert!(
        missing.is_empty(),
        "{} text buttons have no hover explanation; add `.on_hover_text(...)` from `view::tips` to each:\n{}",
        missing.len(),
        missing.join("\n")
    );
}

#[test]
pub(super) fn the_scan_finds_a_button_without_an_explanation() {
    let sample = "fn draw(ui: &mut Ui) {\n    if ui.button(\"Plain\").clicked() {\n    }\n    let btn = egui::Button::new(\"Bound\");\n    ui.add(btn).on_hover_text(\"w\");\n    ui.button(\"Explained\").on_hover_text(\"x\");\n    ui.add(egui::Button::new(\"Wrapped\")).on_hover_text(\"y\");\n    ui.menu_button(\"Menu\", |ui| {\n        ui.label(\"x\");\n    }).response.on_hover_text(\"z\");\n}\n";
    let mut found = Vec::new();
    for call in CALLS {
        for (at, _) in sample.match_indices(call) {
            if !explained(sample, at, call) {
                found.push(at);
            }
        }
    }
    assert_eq!(found.len(), 1, "only the plain button is unexplained");
}
