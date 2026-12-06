//! Default weights, the effective-priority formula, its bounds, clamping and NaN handling.

use studyfrog_srs::priority_slice::{
    PriorityWeights, calculate_effective_priority, default_priority_weights,
};

#[test]
fn default_weights_have_expected_distribution() {
    let weights = default_priority_weights();
    assert!((weights.priority_weight - 0.40).abs() < 1e-6);
    assert!((weights.retrievability_weight - 0.35).abs() < 1e-6);
    assert!((weights.familiarity_weight - 0.25).abs() < 1e-6);
    let sum = weights.priority_weight + weights.retrievability_weight + weights.familiarity_weight;
    assert!((sum - 1.0).abs() < 1e-6);

    let default_trait: PriorityWeights = Default::default();
    assert_eq!(weights, default_trait);
}

#[test]
fn bounds_extremes() {
    let weights = default_priority_weights();

    // Max priority, min retrievability (completely forgotten), min familiarity (brand new)
    let max_score = calculate_effective_priority(1.0, 0.0, 0.0, &weights);
    assert!((max_score - 1.0).abs() < 1e-6);

    // Min priority, max retrievability (fully retained), max familiarity (mastered)
    let min_score = calculate_effective_priority(0.0, 1.0, 1.0, &weights);
    assert!((min_score - 0.0).abs() < 1e-6);
}

#[test]
fn exact_formula_verification() {
    let weights = default_priority_weights();
    // Formula: 0.40 * 0.5 + 0.35 * (1.0 - 0.8) + 0.25 * (1.0 - 0.6)
    //        = 0.20 + 0.35 * 0.2 + 0.25 * 0.4
    //        = 0.20 + 0.07 + 0.10 = 0.37
    let score = calculate_effective_priority(0.5, 0.8, 0.6, &weights);
    assert!((score - 0.37).abs() < 1e-6);
}

#[test]
fn input_and_output_clamping() {
    let weights = default_priority_weights();

    // Inputs outside [0.0, 1.0] are clamped
    let clamped_high = calculate_effective_priority(2.5, -0.5, -1.0, &weights);
    assert!((clamped_high - 1.0).abs() < 1e-6);

    let clamped_low = calculate_effective_priority(-1.0, 1.5, 2.0, &weights);
    assert!((clamped_low - 0.0).abs() < 1e-6);

    // Extreme weights clamping
    let high_weights = PriorityWeights {
        priority_weight: 2.0,
        retrievability_weight: 2.0,
        familiarity_weight: 2.0,
    };
    let score_high = calculate_effective_priority(1.0, 0.0, 0.0, &high_weights);
    assert_eq!(score_high, 1.0);

    let neg_weights = PriorityWeights {
        priority_weight: -1.0,
        retrievability_weight: -1.0,
        familiarity_weight: -1.0,
    };
    let score_low = calculate_effective_priority(1.0, 0.0, 0.0, &neg_weights);
    assert_eq!(score_low, 0.0);
}

#[test]
fn nan_inputs_handled_safely() {
    let weights = default_priority_weights();
    let score = calculate_effective_priority(f64::NAN, f64::NAN, f64::NAN, &weights);
    assert!((0.0..=1.0).contains(&score));
}
