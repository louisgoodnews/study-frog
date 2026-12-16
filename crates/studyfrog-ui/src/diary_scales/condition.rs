//! The standard scales of the learner's condition during a session: effort, focus, energy and difficulty.

use super::StandardScaleInfo;

/// The standard scale for how much mental exertion the session took.
pub(super) const EFFORT: StandardScaleInfo = StandardScaleInfo {
    id: "effort",
    name: "Mental effort",
    question: "How much mental exertion was required?",
    levels: [
        ("Minimal effort", "Breezed through without active strain."),
        (
            "Light effort",
            "Modest concentration required; smooth pacing.",
        ),
        (
            "Moderate effort",
            "Balanced mental exertion; healthy working engagement.",
        ),
        (
            "High effort",
            "Intensive cognitive strain; sustained hard concentration.",
        ),
        (
            "Exhausting effort",
            "Maximum cognitive exertion; pushed mental capacity to the limit.",
        ),
    ],
};

/// The standard scale for how well the learner kept concentration and resisted distractions.
pub(super) const FOCUS: StandardScaleInfo = StandardScaleInfo {
    id: "focus",
    name: "Focus & Attention",
    question: "How well did you maintain concentration and resist distractions?",
    levels: [
        (
            "Highly distracted",
            "Constant interruptions, daydreaming, or multitasking.",
        ),
        (
            "Wandering",
            "Frequent lapses in focus; difficult to stay on track.",
        ),
        (
            "Moderate focus",
            "Mostly on task with periodic brief distractions.",
        ),
        (
            "Sharp focus",
            "Sustained attention; easily ignored minor distractions.",
        ),
        (
            "Deep immersion",
            "Total immersion / flow state; completely undivided attention.",
        ),
    ],
};

/// The standard scale for the learner's energy and vitality during the session.
pub(super) const ENERGY: StandardScaleInfo = StandardScaleInfo {
    id: "energy",
    name: "Energy level",
    question: "What was your energy and vitality level during the session?",
    levels: [
        (
            "Drained",
            "Exhausted and fatigued; struggling to stay awake.",
        ),
        (
            "Low",
            "Sluggish and lethargic; low physical/mental stamina.",
        ),
        (
            "Steady",
            "Normal baseline energy; sufficient to study comfortably.",
        ),
        ("Energetic", "Lively and alert; active mental presence."),
        (
            "Peaked",
            "High vigor and peak alertness; brimming with vitality.",
        ),
    ],
};

/// The standard scale for how challenging the session content felt.
pub(super) const DIFFICULTY: StandardScaleInfo = StandardScaleInfo {
    id: "difficulty",
    name: "Perceived difficulty",
    question: "How challenging did the session content feel?",
    levels: [
        (
            "Very easy",
            "Trivial; basic recall requiring no problem-solving.",
        ),
        (
            "Easy",
            "Straightforward; comfortable material with few obstacles.",
        ),
        (
            "Moderate",
            "Balanced; appropriate level of challenge and friction.",
        ),
        (
            "Hard",
            "Demanding; complex concepts requiring deliberate analysis.",
        ),
        (
            "Very hard",
            "Extremely difficult; conceptually dense or unfamiliar obstacles.",
        ),
    ],
};
