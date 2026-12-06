//! Mock exam messages, effects, and UI state data types (STORY-0186, STORY-0187, STORY-0207).

mod effect;
mod msg;
mod source;
mod ui;

pub use effect::MockExamEffect;
pub use msg::MockExamMsg;
pub use source::{ExamSource, SlideChoice};
pub use ui::MockExamUi;
