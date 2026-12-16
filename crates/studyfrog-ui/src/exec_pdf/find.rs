//! Searching PDFs: the pages of one PDF that contain a text, and the PDFs for the global search.
use studyfrog_service::pdfs::find_pdfs;
use studyfrog_store::pdf_search::pages_containing;

use crate::chrome::{ChromeMsg, MAX_RESULTS};
use crate::exec::Worker;
use crate::msg::Msg;
use crate::pdf_types::PdfMsg;

/// The pages of one PDF that contain a text, from the index.
pub fn find(w: &Worker, rel: &str, query: &str) -> Msg {
    let result = match &w.session {
        Some(s) => pages_containing(&s.conn, rel, query).map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    };
    Msg::Pdf(PdfMsg::Found(rel.to_owned(), query.to_owned(), result))
}

/// PDFs and pages for the global search.
pub fn search(w: &Worker, query: String) -> Msg {
    let result = match &w.session {
        Some(s) => find_pdfs(s, &query, MAX_RESULTS).map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    };
    Msg::Chrome(ChromeMsg::PdfResults(query, result))
}
