use studyfrog_logging::{LevelFilter, Rule, Scope};

use crate::commands::log::{describe_rule, describe_scope, last_lines, parse, rule_value, tail};

#[test]
fn parse_prints_one_line_per_rule() {
    let outcome = parse("info,my_crate=debug,my_crate::parser=trace").expect("parses");
    let lines: Vec<&str> = outcome.text.lines().collect();
    assert_eq!(
        lines,
        vec![
            "application -> info",
            "crate my_crate -> debug",
            "module my_crate::parser -> trace",
        ]
    );
    assert_eq!(outcome.data.as_array().map(Vec::len), Some(3));
}

#[test]
fn parse_reports_invalid_directives_as_errors() {
    assert!(parse("=debug").is_err());
}

#[test]
fn describe_scope_names_each_kind() {
    assert_eq!(describe_scope(&Scope::Application), "application");
    assert_eq!(describe_scope(&Scope::Crate("a".into())), "crate a");
    assert_eq!(describe_scope(&Scope::Module("a::b".into())), "module a::b");
    assert_eq!(
        describe_scope(&Scope::File("src/x.rs".into())),
        "file src/x.rs"
    );
}

#[test]
fn describe_rule_and_rule_value_agree() {
    let rule = Rule {
        scope: Scope::File("src/x.rs".into()),
        level: LevelFilter::TRACE,
    };
    assert_eq!(describe_rule(&rule), "file src/x.rs -> trace");
    assert_eq!(rule_value(&rule)["level"], "trace");
}

#[test]
fn last_lines_takes_the_tail_and_tolerates_short_input() {
    assert_eq!(last_lines("a\nb\nc\n", 2), vec!["b", "c"]);
    assert_eq!(last_lines("a\n", 5), vec!["a"]);
    assert!(last_lines("", 3).is_empty());
}

#[test]
fn tail_reads_the_end_of_a_file() {
    let path = std::env::temp_dir().join(format!("cli-tail-{}.log", std::process::id()));
    std::fs::write(&path, "one\ntwo\nthree\n").expect("writes");
    let outcome = tail(&path, 2).expect("reads");
    assert_eq!(outcome.text, "two\nthree");
    std::fs::remove_file(&path).expect("cleanup");
}
