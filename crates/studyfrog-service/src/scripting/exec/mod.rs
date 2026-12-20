//! Run one script as a child process: no standard input, standard output and error captured (each
//! kept up to [`MAX_OUTPUT`] bytes), killed when it runs over its timeout. The pause between looks at
//! the child is passed in, so tests and the runner choose how to wait.

mod limits;
mod output;
mod process;
mod tree;
mod types;

pub use limits::MAX_OUTPUT;
pub use process::run_script;
pub use types::{ScriptOutcome, ScriptRun, succeeded};
