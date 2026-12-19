//! The choices each prompt offers, such as the depth of an explanation or the output language.

/// A choice in a prompt: `{{key}}` in the text becomes the text of the chosen option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptParam {
    /// The name in the prompt file.
    pub key: &'static str,
    /// What the selector is called.
    pub label: &'static str,
    /// The options as (name on the selector, text put into the prompt); the first is the default.
    pub options: &'static [(&'static str, &'static str)],
}

/// Standard language parameter available across prompts.
pub const LANGUAGE_PARAM: PromptParam = PromptParam {
    key: "language",
    label: "Language",
    options: &[
        (
            "Auto (same as doc)",
            "Match the language of the source document or notes provided.",
        ),
        (
            "Ask user first",
            "MANDATORY: Before generating cards or questions, ask the user in which language they want the output to be written, and wait for their confirmation.",
        ),
        (
            "German (Deutsch)",
            "Write the entire output, questions, answers, and tags in German (Deutsch).",
        ),
        (
            "English",
            "Write the entire output, questions, answers, and tags in English.",
        ),
        (
            "French (Français)",
            "Write the entire output, questions, answers, and tags in French (Français).",
        ),
        (
            "Spanish (Español)",
            "Write the entire output, questions, answers, and tags in Spanish (Español).",
        ),
        (
            "Bilingual",
            "Provide bilingual cards: the front or key term in the original language, and the explanation or answer in both German and English.",
        ),
    ],
};

/// The choices a prompt without its own list offers: only the language.
const DEFAULT_PARAMS: &[PromptParam] = &[LANGUAGE_PARAM];

/// The choices of the explanation prompt: the depth of the explanation, then the language.
const EXPLAIN: &[PromptParam] = &[
    PromptParam {
        key: "depth",
        label: "Depth",
        options: &[
            ("All three levels", "all three levels"),
            (
                "Intuitive (ELI5)",
                "the intuitive level only (write only that one note)",
            ),
            (
                "Core concepts",
                "the core concepts level only (write only that one note)",
            ),
            (
                "Technical",
                "the technical level only (write only that one note)",
            ),
        ],
    },
    LANGUAGE_PARAM,
];

/// The intake of a question prompt: the text put in when the user asks for it (`_intake.md`), or the write-now text.
pub const INTAKE_PARAM: PromptParam = PromptParam {
    key: "intake",
    label: "Intake",
    options: &[
        (
            "Write now",
            "Write the file straight away. Do not ask the user anything first.",
        ),
        (
            "Ask first",
            include_str!("../../../../assets/prompts/_intake.md"),
        ),
    ],
};

/// The choices of the question prompts: the intake, then the language.
const QUESTIONS: &[PromptParam] = &[INTAKE_PARAM, LANGUAGE_PARAM];

/// The choices of the exam prompt: the number of questions, then the language.
const EXAM: &[PromptParam] = &[
    PromptParam {
        key: "count",
        label: "Questions",
        options: &[("3 questions", "3"), ("5 questions", "5")],
    },
    LANGUAGE_PARAM,
];

/// The choices the prompt `id` offers.
pub fn params_of(id: &str) -> &'static [PromptParam] {
    match id {
        "explain" => EXPLAIN,
        "exam" => EXAM,
        "questions" | "questions_single" | "questions_multiple" => QUESTIONS,
        _ => DEFAULT_PARAMS,
    }
}
