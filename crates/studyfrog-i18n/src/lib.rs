//! Translation catalogue for StudyFrog: one Fluent bundle per language, built once, with lookup
//! that falls back to English and then to the key itself. Pure: no egui and no other `studyfrog-*`
//! crate. The default bundle is not `Send`, so the UI thread owns the catalogue.

#![forbid(unsafe_code)]

pub mod bundle;
pub mod catalogue;
pub mod embedded;
pub mod error;
pub mod lookup;
pub mod negotiate;
pub mod registry;
pub mod resolve;
mod shape;
pub mod visual;

pub use catalogue::{Catalogue, is_selected_rtl, load_catalogue};
pub use embedded::load_embedded;
pub use error::I18nError;
pub use lookup::{t, t_args, t_count_args, t_with, try_t};
pub use resolve::{AUTO, normalise_locale, requested_tag};
