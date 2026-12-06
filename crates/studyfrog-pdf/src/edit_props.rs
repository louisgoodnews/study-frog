//! Document properties: the Info dictionary of a PDF and the text strings written into it.

use lopdf::{Dictionary, Object, StringFormat};

use crate::PdfBytes;
use crate::edit::{Properties, bad};
use crate::error::PdfError;
use crate::limits::{FILE_TIME_LIMIT_SECS, check_size, guarded_for};

/// A PDF text string for `s`.
pub fn pdf_text_object(s: &str) -> Object {
    if s.is_ascii() {
        return Object::String(s.as_bytes().to_vec(), StringFormat::Literal);
    }
    let mut v = vec![0xFE, 0xFF];
    v.extend(s.encode_utf16().flat_map(u16::to_be_bytes));
    Object::String(v, StringFormat::Literal)
}

/// Set title, author or subject; the rest of the file is kept as it is.
pub fn pdf_set_properties(bytes: &PdfBytes, props: &Properties) -> Result<Vec<u8>, PdfError> {
    check_size(bytes)?;
    let (bytes, props) = (bytes.clone(), props.clone());
    guarded_for(FILE_TIME_LIMIT_SECS, move || {
        let mut doc = lopdf::Document::load_mem(&bytes).map_err(bad)?;
        write_properties(&mut doc, &props)?;
        let mut out = Vec::new();
        doc.save_to(&mut out).map_err(bad)?;
        Ok(out)
    })
}

/// Put `props` into the document's Info dictionary, creating it when there is none.
pub fn write_properties(doc: &mut lopdf::Document, props: &Properties) -> Result<(), PdfError> {
    let id = match doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|o| o.as_reference().ok())
    {
        Some(id) => id,
        None => {
            let id = doc.add_object(Dictionary::new());
            doc.trailer.set("Info", Object::Reference(id));
            id
        }
    };
    let info = doc.get_dictionary_mut(id).map_err(bad)?;
    for (key, value) in [
        ("Title", &props.title),
        ("Author", &props.author),
        ("Subject", &props.subject),
    ] {
        if let Some(v) = value {
            info.set(key, pdf_text_object(v.trim()));
        }
    }
    Ok(())
}
