use super::*;

fn arm(format: ComparedFormat, n: usize, correct: usize) -> Arm {
    Arm { format, n, correct }
}

#[test]
fn tallies_count_each_format() {
    let outcomes = [
        (ComparedFormat::Flip, true),
        (ComparedFormat::Flip, false),
        (ComparedFormat::Type, true),
    ];
    let tallies = arms(&outcomes);
    assert_eq!(tallies[0], arm(ComparedFormat::Flip, 2, 1));
    assert_eq!(tallies[1], arm(ComparedFormat::Type, 1, 1));
    assert_eq!(tallies[3], arm(ComparedFormat::Match, 0, 0));
}

#[test]
fn below_the_minimum_no_figure_is_shown() {
    let line = benefit_line(
        &arm(ComparedFormat::Flip, MIN_ARM_SAMPLE - 1, MIN_ARM_SAMPLE - 1),
        &arm(ComparedFormat::Type, 100, 10),
    );
    assert!(line.contains("not enough yet"), "{line}");
    assert!(line.contains("No benefit is shown"), "{line}");
    assert!(!line.contains('%') && !line.contains("points"), "{line}");
    assert!(!line.contains("so far"), "{line}");
}

#[test]
fn at_the_minimum_the_figure_has_an_interval_and_the_so_far_words() {
    let line = benefit_line(
        &arm(ComparedFormat::Flip, MIN_ARM_SAMPLE, MIN_ARM_SAMPLE),
        &arm(ComparedFormat::Type, MIN_ARM_SAMPLE, 0),
    );
    assert!(line.contains("95% interval"), "{line}");
    assert!(line.contains("for your items, so far"), "{line}");
    assert!(line.contains("+100.0 points"), "{line}");
}

#[test]
fn an_even_split_gives_zero_difference_with_an_interval_around_it() {
    let line = benefit_line(
        &arm(ComparedFormat::Flip, 40, 20),
        &arm(ComparedFormat::Type, 40, 20),
    );
    assert!(line.contains("+0.0 points"), "{line}");
    let (lo, hi) = (
        line.split("interval ").nth(1).unwrap_or_default(),
        line.split(" to ").nth(1).unwrap_or_default(),
    );
    assert!(lo.starts_with("-") && hi.starts_with("+"), "{line}");
}

#[test]
fn wilson_stays_in_bounds_at_the_extremes() {
    let (p, lo, hi) = wilson(0, 20);
    assert!(p == 0.0 && lo == 0.0 && hi > 0.0 && hi < 1.0);
    let (p, lo, hi) = wilson(20, 20);
    assert!(p == 1.0 && lo > 0.0 && hi == 1.0);
}

#[test]
fn comparison_lines_cover_each_pair_once() {
    assert_eq!(comparison_lines(&[]).len(), 6);
}
