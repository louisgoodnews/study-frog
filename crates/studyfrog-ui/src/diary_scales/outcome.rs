//! The standard scales of how a session went: performance, goal success and confidence.

use super::StandardScaleInfo;

/// The standard scale for how well the learner performed overall in the session.
pub(super) const PERFORMANCE: StandardScaleInfo = StandardScaleInfo {
    id: "performance",
    name: "Performance",
    question: "How well did you perform overall during this session?",
    levels: [
        (
            "Poor",
            "Struggled significantly; remembered very little and made frequent errors.",
        ),
        (
            "Below average",
            "Below expectations; hesitant recall with notable gaps.",
        ),
        (
            "Average",
            "Acceptable performance; remembered core material with expected slip-ups.",
        ),
        (
            "Good",
            "Strong performance; prompt and accurate responses across most material.",
        ),
        (
            "Outstanding",
            "Flawless recall; effortless mastery and immediate recall throughout.",
        ),
    ],
};

/// The standard scale for whether the session met the learner's study goal.
pub(super) const SUCCESS: StandardScaleInfo = StandardScaleInfo {
    id: "success",
    name: "Goal success",
    question: "Did you achieve your intended study goal for this session?",
    levels: [
        (
            "Not achieved",
            "Abandoned early or failed to complete intended targets.",
        ),
        (
            "Partially achieved",
            "Completed less than half of what was planned.",
        ),
        (
            "Mostly achieved",
            "Finished the core task, leaving minor items unfinished.",
        ),
        (
            "Fully achieved",
            "Completed all planned items and reviews as intended.",
        ),
        (
            "Exceeded",
            "Surpassed the study goal, completing extra material or deep reviews.",
        ),
    ],
};

/// The standard scale for how sure the learner is of the material.
pub(super) const CONFIDENCE: StandardScaleInfo = StandardScaleInfo {
    id: "confidence",
    name: "Confidence",
    question: "How certain and confident are you in your grasp of the material?",
    levels: [
        (
            "Very doubtful",
            "Constantly guessing; low belief in retention.",
        ),
        ("Insecure", "Unsteady grasp; frequent second-guessing."),
        (
            "Moderately confident",
            "Reasonable confidence in familiar areas, uncertain on edges.",
        ),
        (
            "Confident",
            "Solid assurance; sure of answers without hesitation.",
        ),
        (
            "Fully confident",
            "Complete conviction; total trust in retention and mastery.",
        ),
    ],
};
