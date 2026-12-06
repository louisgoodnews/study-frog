//! The retention report carries true retention and the tier curves (STORY-0118).
use super::*;

#[test]
fn the_retention_report_carries_true_retention_and_the_tier_curves() {
    let vault = sample_vault("mcp-true-retention");
    let mut c = ctx(&vault.path);
    with_history(&c);
    let r = call(
        &mut c,
        McpPolicy::default(),
        "analytics_get_report",
        json!({"kind": "retention"}),
    );
    let t = &r["report"]["true_retention"];
    assert_eq!(t["stability_tiers"].as_array().unwrap().len(), 4);
    let young = &t["young"];
    assert_eq!(
        young["reviews"], 7,
        "every spaced review of A and B is young"
    );
    assert!(young["predicted"].as_f64().unwrap() > 0.0);
    let bins = t["stability_tiers"][0]["by_elapsed_over_stability"]
        .as_array()
        .unwrap();
    assert_eq!(bins.len(), 5);
    assert!(t["model_half_life_days"].is_number());
    let resource = content(&read(&mut c, "studyfrog://reports/retention"), 0);
    assert_eq!(resource["true_retention"], *t);
}
