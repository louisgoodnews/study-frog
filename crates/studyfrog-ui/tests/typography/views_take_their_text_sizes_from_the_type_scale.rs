use super::*;

#[test]
pub(super) fn views_take_their_text_sizes_from_the_type_scale() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("src");
    let mut stack = vec![root.clone()];
    let mut bad = Vec::new();
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let rel = p
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if GLYPHS.contains(&rel.as_str()) || !rel.ends_with(".rs") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            for (n, line) in text.lines().enumerate() {
                let literal = |pat: &str| {
                    line.match_indices(pat).any(|(i, _)| {
                        line[i + pat.len()..].starts_with(|c: char| c.is_ascii_digit())
                    })
                };
                if [".size(", "FontId::proportional(", "FontId::monospace("]
                    .iter()
                    .any(|p| literal(p))
                {
                    bad.push(format!("{rel}:{}: {}", n + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "text sizes outside the type scale:\n{}",
        bad.join("\n")
    );
}

#[test]
pub(super) fn a_ticking_number_never_outgrows_its_template() {
    with_ui(100, |ui| {
        let font = typo::font(ui, Tier::Caption);
        let w = |s: &str| typo::text_width(ui.ctx(), s, &font);
        assert_eq!(typo::figure_template("Time left 04:12"), "Time left 00:00");
        for (a, b) in [("0.6 s", "9.9 s"), ("12:59", "07:01"), ("3 / 10", "9 / 10")] {
            assert!((w(a) - w(b)).abs() < 0.01, "{a} and {b} differ");
        }
        // The run's seconds pill reserves "000.0 s", wider than any time under 1000 s.
        assert!(w("000.0 s") >= w("999.9 s") - 0.01 && w("000.0 s") > w("12.3 s"));
    });
}
