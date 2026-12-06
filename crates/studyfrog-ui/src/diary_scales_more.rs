//! Standard scale definitions 7 to 13 (see `docs/specs/diary.md`); stress, motivation and sleep are in `wellbeing`.

use crate::diary_scales::StandardScaleInfo;

/// Satisfaction & Retention scale.
pub const SATISFACTION: StandardScaleInfo = StandardScaleInfo {
    id: "satisfaction",
    name: "Satisfaction & Retention",
    question: "How satisfied are you with your session and how well it will stick?",
    levels: [
        (
            "Disappointed",
            "Frustrated; feeling that time was largely wasted.",
        ),
        (
            "Unsatisfied",
            "Discontented; doubt that the material will stick.",
        ),
        (
            "Content",
            "Reasonable progress; adequately satisfied with the outcome.",
        ),
        (
            "Satisfied",
            "Solid accomplishment; confident the knowledge will stick.",
        ),
        (
            "Delighted",
            "Thrilled with progress; deep sense of fulfillment and durable memory.",
        ),
    ],
};

/// Conceptual understanding scale.
pub const UNDERSTANDING: StandardScaleInfo = StandardScaleInfo {
    id: "understanding",
    name: "Conceptual understanding",
    question: "How deeply did you comprehend the underlying concepts?",
    levels: [
        (
            "Surface rote",
            "Pure surface memorization without grasping the underlying logic.",
        ),
        (
            "Vague grasp",
            "Foggy comprehension; can recognize patterns but cannot explain why.",
        ),
        (
            "Working understanding",
            "Understand the main mechanisms and standard cases.",
        ),
        (
            "Thorough comprehension",
            "Clear understanding of concepts and their relations.",
        ),
        (
            "Deep insight",
            "Comprehensive mastery; can explain, synthesize, and transfer easily.",
        ),
    ],
};

/// Mood scale.
pub const MOOD: StandardScaleInfo = StandardScaleInfo {
    id: "mood",
    name: "Mood",
    question: "What was your emotional disposition while studying?",
    levels: [
        (
            "Frustrated / Negative",
            "Irritable, bored, or resentful toward studying.",
        ),
        (
            "Subdued",
            "Unenthusiastic or flat; treating study as a chore.",
        ),
        (
            "Neutral",
            "Calm and even-keeled; steady emotional baseline.",
        ),
        ("Positive", "Cheerful and receptive; enjoying the process."),
        (
            "Joyful / Inspired",
            "Enthusiastic, curious, and excited by learning.",
        ),
    ],
};

mod wellbeing;
pub use wellbeing::{MOTIVATION, SLEEP, STRESS};
