//! Performing the import and export jobs of the dialog. Thin: the formats and the rules live in the service.
use crate::exec::Worker;
use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::transfer_ui::{TransferJob, TransferMsg};

mod example;
mod export;
mod import;
mod preview;
mod read;

use example::save_example;
use export::export;
use import::import;
use preview::preview;

/// The file extensions the transfer dialog offers when it picks a file to read.
const EXTENSIONS: [&str; 8] = ["json", "toml", "ron", "zip", "csv", "tsv", "txt", "apkg"];

/// Wrap a transfer message for the library.
fn msg(m: TransferMsg) -> Msg {
    Msg::Library(LibraryMsg::Transfer(m))
}

/// Perform one job and report.
pub fn run(w: &mut Worker, job: TransferJob, now_ns: i64) -> Msg {
    match job {
        TransferJob::ReportCsv(choose) => msg(TransferMsg::Exported(
            crate::exec_report_csv::report_csv_to(w, now_ns, choose),
        )),
        TransferJob::Discover => crate::transfer_found::look(),
        TransferJob::Browse(folder) => {
            let picked = if folder {
                w.folder_picker.and_then(|p| p())
            } else {
                w.file_picker.and_then(|p| p(&EXTENSIONS))
            };
            msg(TransferMsg::Browsed(
                folder,
                picked.map(|p| p.display().to_string()),
            ))
        }
        TransferJob::SaveExample { folder, file, text } => msg(TransferMsg::ExampleSaved(
            save_example(&folder, &file, &text),
        )),
        TransferJob::Preview(path, target, csv) => msg(TransferMsg::Previewed(preview(
            w,
            &path,
            (target.as_deref(), &csv),
        ))),
        TransferJob::Import {
            path,
            target,
            policy,
            with_schedule,
            csv,
        } => msg(TransferMsg::Imported(import(
            w,
            (&path, target.as_deref(), policy, with_schedule, &csv),
            now_ns,
        ))),
        TransferJob::Export {
            folder,
            scope,
            format,
            scheduling,
        } => msg(TransferMsg::Exported(export(
            w,
            (&folder, scope.as_deref(), format, scheduling),
            now_ns,
        ))),
    }
}
