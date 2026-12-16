//! `subjects.toml` (vault root, optional): the teachers and the subjects of this vault. A subject has
//! one teacher; a teacher can have several subjects. Stacks name their subjects in their front matter.

mod check;
mod edit;
mod model;
mod parse;
mod render;

pub use check::book_problem;
pub use edit::without_unknown_teachers;
pub use model::{SUBJECTS_FILE, Subject, SubjectBook};
pub use parse::parse_subjects;
pub(crate) use render::quoted;
pub use render::render_subjects;
