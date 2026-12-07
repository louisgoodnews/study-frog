use crate::scope::{Scope, Site, matches, specificity};

fn site<'a>(module: Option<&'a str>, file: Option<&'a str>) -> Site<'a> {
    Site { module, file }
}

#[test]
fn application_matches_everything() {
    assert!(matches(&Scope::Application, &site(None, None)));
}

#[test]
fn crate_matches_by_first_path_segment() {
    let scope = Scope::Crate("my_crate".to_string());
    assert!(matches(&scope, &site(Some("my_crate::x"), None)));
    assert!(matches(&scope, &site(Some("my_crate"), None)));
    assert!(!matches(&scope, &site(Some("my_crate_extra::x"), None)));
    assert!(!matches(&scope, &site(None, None)));
}

#[test]
fn module_matches_the_module_and_its_children_only() {
    let scope = Scope::Module("my_crate::parser".to_string());
    assert!(matches(&scope, &site(Some("my_crate::parser"), None)));
    assert!(matches(
        &scope,
        &site(Some("my_crate::parser::tokens"), None)
    ));
    assert!(!matches(&scope, &site(Some("my_crate::parserx"), None)));
}

#[test]
fn file_matches_on_a_path_boundary() {
    let scope = Scope::File("src/parser/tokens.rs".to_string());
    assert!(matches(&scope, &site(None, Some("src/parser/tokens.rs"))));
    assert!(matches(
        &scope,
        &site(None, Some("crates/a/src/parser/tokens.rs"))
    ));
    assert!(!matches(&scope, &site(None, Some("xsrc/parser/tokens.rs"))));
    assert!(!matches(
        &scope,
        &site(None, Some("src/parser/tokens.rs.bak"))
    ));
    assert!(!matches(&scope, &site(Some("src::parser::tokens"), None)));
}

#[test]
fn specificity_orders_file_over_module_over_crate_over_application() {
    let app = specificity(&Scope::Application);
    let krate = specificity(&Scope::Crate("a".to_string()));
    let module = specificity(&Scope::Module("a::b".to_string()));
    let file = specificity(&Scope::File("b.rs".to_string()));
    assert!(app < krate);
    assert!(krate < module);
    assert!(module < file);
}

#[test]
fn longer_module_paths_are_more_specific() {
    let short = specificity(&Scope::Module("a::b".to_string()));
    let long = specificity(&Scope::Module("a::b::c".to_string()));
    assert!(short < long);
}
