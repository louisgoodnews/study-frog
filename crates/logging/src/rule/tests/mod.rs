use tracing::level_filters::LevelFilter;

use crate::rule::{Rule, decide};
use crate::scope::{Scope, Site};

fn rules() -> Vec<Rule> {
    vec![
        Rule {
            scope: Scope::Application,
            level: LevelFilter::INFO,
        },
        Rule {
            scope: Scope::Crate("my_crate".into()),
            level: LevelFilter::WARN,
        },
        Rule {
            scope: Scope::Module("my_crate::parser".into()),
            level: LevelFilter::DEBUG,
        },
        Rule {
            scope: Scope::File("src/parser/tokens.rs".into()),
            level: LevelFilter::TRACE,
        },
    ]
}

#[test]
fn file_rule_beats_module_rule() {
    let site = Site {
        module: Some("my_crate::parser::tokens"),
        file: Some("crates/my_crate/src/parser/tokens.rs"),
    };
    assert_eq!(
        decide(&rules(), LevelFilter::OFF, &site),
        LevelFilter::TRACE
    );
}

#[test]
fn module_rule_beats_crate_rule() {
    let site = Site {
        module: Some("my_crate::parser::grammar"),
        file: Some("src/parser/grammar.rs"),
    };
    assert_eq!(
        decide(&rules(), LevelFilter::OFF, &site),
        LevelFilter::DEBUG
    );
}

#[test]
fn crate_rule_applies_to_the_rest_of_the_crate() {
    let site = Site {
        module: Some("my_crate::other"),
        file: None,
    };
    assert_eq!(decide(&rules(), LevelFilter::OFF, &site), LevelFilter::WARN);
}

#[test]
fn application_rule_applies_to_other_crates() {
    let site = Site {
        module: Some("other::thing"),
        file: None,
    };
    assert_eq!(decide(&rules(), LevelFilter::OFF, &site), LevelFilter::INFO);
}

#[test]
fn default_applies_when_no_rule_matches() {
    let site = Site {
        module: None,
        file: None,
    };
    assert_eq!(decide(&[], LevelFilter::ERROR, &site), LevelFilter::ERROR);
}

#[test]
fn later_rule_wins_between_equally_specific_rules() {
    let rules = vec![
        Rule {
            scope: Scope::Crate("a".into()),
            level: LevelFilter::ERROR,
        },
        Rule {
            scope: Scope::Crate("a".into()),
            level: LevelFilter::TRACE,
        },
    ];
    let site = Site {
        module: Some("a::b"),
        file: None,
    };
    assert_eq!(decide(&rules, LevelFilter::OFF, &site), LevelFilter::TRACE);
}
