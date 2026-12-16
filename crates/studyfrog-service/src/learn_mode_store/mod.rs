//! Learn modes stored in the vault as data (STORY-0198): one TOML file per mode in `learn_modes/`. A graph
//! that the rules refuse is not saved, and the reasons are returned.

mod codec;
mod files;
mod schema;

pub use codec::{from_toml, kind_name, to_toml};
pub use files::{
    file_name, graph_hash, list, load, load_layout, read_text, save, save_laid_out, stored_version,
};
pub use schema::{FOLDER, Layout};
