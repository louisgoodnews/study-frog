//! The human sink's field formatter: a field whose name is listed prints as the placeholder.

use std::fmt::{self, Debug};

use tracing::field::{Field, Visit};
use tracing_subscriber::field::RecordFields;
use tracing_subscriber::fmt::FormatFields;
use tracing_subscriber::fmt::format::Writer;

use super::PLACEHOLDER;
use super::names::is_listed;

/// Formats event and span fields as `name=value`, printing listed names as the placeholder.
#[derive(Clone, Debug, Default)]
pub(crate) struct RedactingFields {
    /// The field names to hide. Matching ignores ASCII case.
    pub names: Vec<String>,
}

impl<'writer> FormatFields<'writer> for RedactingFields {
    fn format_fields<R: RecordFields>(&self, writer: Writer<'writer>, fields: R) -> fmt::Result {
        let mut visitor = TextVisitor {
            writer,
            names: &self.names,
            first: true,
            result: Ok(()),
        };
        fields.record(&mut visitor);
        visitor.result
    }
}

/// Writes the fields one after another, separated by spaces, as the default human format does.
struct TextVisitor<'a, 'w> {
    /// Where the text goes.
    writer: Writer<'w>,
    /// The names to hide.
    names: &'a [String],
    /// True until the first field is written, so that no separator comes before it.
    first: bool,
    /// The first write error, if any. Later fields are skipped after it.
    result: fmt::Result,
}

impl Visit for TextVisitor<'_, '_> {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let text = if is_listed(self.names, field.name()) {
            PLACEHOLDER.to_string()
        } else {
            format!("{value:?}")
        };
        add(self, field.name(), &text);
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        if is_listed(self.names, field.name()) {
            add(self, field.name(), PLACEHOLDER);
        } else {
            add(self, field.name(), value);
        }
    }
}

/// Writes one `name=text` pair, or bare `text` for the message, after a separator when needed.
fn add(visitor: &mut TextVisitor<'_, '_>, name: &str, text: &str) {
    if visitor.result.is_err() {
        return;
    }
    let separator = if visitor.first { "" } else { " " };
    visitor.first = false;
    visitor.result = if name == "message" {
        write!(visitor.writer, "{separator}{text}")
    } else {
        write!(visitor.writer, "{separator}{name}={text}")
    };
}
