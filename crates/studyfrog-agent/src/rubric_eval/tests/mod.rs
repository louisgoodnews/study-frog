#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn the_json_is_found_inside_prose() {
    let reply =
        "Stage one: the choice matches. {\"choice_valid\": true, \"criteria_results\": []} Done.";
    assert_eq!(
        json_span(reply),
        Some("{\"choice_valid\": true, \"criteria_results\": []}")
    );
    assert_eq!(json_span("no json here"), None);
}

#[test]
fn a_model_report_with_caveats_is_read_and_its_caveats_kept() {
    let json = r#"{"choice_valid": true, "criteria_results": [{"criterion_text": "addresses scoring speed", "met": true, "feedback": "Quoted."}], "caveats": "Check the norms."}"#;
    let r = parse_model_report(json, &["addresses scoring speed".to_owned()]).unwrap();
    assert!(r.from_model && r.choice_valid);
    assert_eq!(r.caveats.as_deref(), Some("Check the norms."));
}
