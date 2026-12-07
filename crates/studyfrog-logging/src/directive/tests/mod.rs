use tracing::level_filters::LevelFilter;

use crate::error::DirectiveError;
use crate::parse_directives;
use crate::rule::Rule;
use crate::scope::Scope;

#[test]
fn bare_level_sets_the_application_scope() {
    let rules = parse_directives("info").expect("valid");
    assert_eq!(
        rules,
        vec![Rule {
            scope: Scope::Application,
            level: LevelFilter::INFO
        }]
    );
}

#[test]
fn targets_are_classified_by_shape() {
    let rules = parse_directives("my_crate=debug,my_crate::parser=trace,file:src/a.rs=warn")
        .expect("valid");
    assert_eq!(rules[0].scope, Scope::Crate("my_crate".into()));
    assert_eq!(rules[1].scope, Scope::Module("my_crate::parser".into()));
    assert_eq!(rules[2].scope, Scope::File("src/a.rs".into()));
    assert_eq!(rules[2].level, LevelFilter::WARN);
}

#[test]
fn hyphens_in_crate_names_become_underscores() {
    let rules = parse_directives("my-crate=error").expect("valid");
    assert_eq!(rules[0].scope, Scope::Crate("my_crate".into()));
}

#[test]
fn whitespace_and_empty_parts_are_ignored() {
    let rules = parse_directives(" info , my_crate = debug ,, ").expect("valid");
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[1].scope, Scope::Crate("my_crate".into()));
}

#[test]
fn empty_text_gives_no_rules() {
    assert_eq!(parse_directives("").expect("valid"), Vec::new());
}

#[test]
fn empty_target_is_an_error() {
    assert_eq!(parse_directives("=debug"), Err(DirectiveError::EmptyTarget));
    assert_eq!(
        parse_directives("file:=debug"),
        Err(DirectiveError::EmptyTarget)
    );
}

#[test]
fn unknown_level_is_an_error_naming_the_level() {
    assert_eq!(
        parse_directives("info,foo=loud"),
        Err(DirectiveError::UnknownLevel("loud".into()))
    );
}

#[test]
fn a_path_to_a_source_file_is_a_file_scope_without_the_prefix() {
    let rules = parse_directives("src/parser/tokens.rs=trace").expect("valid");
    assert_eq!(rules[0].scope, Scope::File("src/parser/tokens.rs".into()));
    assert_eq!(rules[0].level, LevelFilter::TRACE);
}
