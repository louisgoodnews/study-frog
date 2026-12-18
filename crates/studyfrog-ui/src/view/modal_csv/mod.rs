//! The CSV settings under the preview: delimiter, encoding, header, what each column means, the first rows and the
//! problems of the file, all at once.

use eframe::egui::{self, ComboBox, RichText};
use studyfrog_service::xfer_adapters::CSV_LAYOUT;
use studyfrog_service::xfer_csv_map::{ai_message, problem_text};
use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::prompt_run::PromptRunMsg;
use crate::prompts_ui::PromptsMsg;
use crate::transfer_csv::{CsvChange, Role};
use crate::transfer_ui::{CsvInfo, TransferMsg};

mod delimiters;
mod problems;

pub(super) use delimiters::*;
pub use problems::*;
