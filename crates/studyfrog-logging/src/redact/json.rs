//! The JSON sink's event formatter: one JSON object per line, with listed field names replaced by
//! the placeholder in both the event fields and the span fields.

use std::fmt::{self, Debug};

use serde_json::{Map, Value};
use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::fmt::time::{FormatTime, SystemTime};
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormattedFields, format::Writer};
use tracing_subscriber::registry::LookupSpan;

use super::PLACEHOLDER;
use super::fields::RedactingFields;
use super::names::is_listed;

/// Writes each event as one JSON object. Build it with the same names as the sink's field formatter.
#[derive(Clone, Debug, Default)]
pub(crate) struct RedactingJson {
    /// The field names to hide. Matching ignores ASCII case.
    pub names: Vec<String>,
}

impl<S> FormatEvent<S, RedactingFields> for RedactingJson
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, RedactingFields>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let mut fields = JsonVisitor {
            names: &self.names,
            map: Map::new(),
        };
        event.record(&mut fields);
        let meta = event.metadata();
        let mut line = Map::new();
        line.insert("timestamp".into(), Value::String(stamp()?));
        line.insert("level".into(), Value::String(meta.level().to_string()));
        line.insert("fields".into(), Value::Object(fields.map));
        line.insert("target".into(), Value::String(meta.target().to_string()));
        line.insert("spans".into(), Value::Array(spans(ctx)));
        let text = serde_json::to_string(&Value::Object(line)).map_err(|_| fmt::Error)?;
        writeln!(writer, "{text}")
    }
}

/// The current time as text, in the same form the default JSON format uses.
fn stamp() -> Result<String, fmt::Error> {
    let mut text = String::new();
    SystemTime.format_time(&mut Writer::new(&mut text))?;
    Ok(text)
}

/// The enclosing spans, outermost first, each with its name and its already-redacted fields.
fn spans<S>(ctx: &FmtContext<'_, S, RedactingFields>) -> Vec<Value>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    let Some(scope) = ctx.event_scope() else {
        return Vec::new();
    };
    scope
        .from_root()
        .map(|span| {
            let fields = span
                .extensions()
                .get::<FormattedFields<RedactingFields>>()
                .map(|formatted| formatted.fields.clone())
                .unwrap_or_default();
            let mut entry = Map::new();
            entry.insert("name".into(), Value::String(span.name().to_string()));
            entry.insert("fields".into(), Value::String(fields));
            Value::Object(entry)
        })
        .collect()
}

/// Records event fields into a JSON object, replacing listed names by the placeholder.
struct JsonVisitor<'a> {
    /// The names to hide.
    names: &'a [String],
    /// The fields recorded so far.
    map: Map<String, Value>,
}

impl Visit for JsonVisitor<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let shown = if is_listed(self.names, field.name()) {
            PLACEHOLDER.to_string()
        } else {
            format!("{value:?}")
        };
        self.map.insert(field.name().into(), Value::String(shown));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        let shown = if is_listed(self.names, field.name()) {
            Value::String(PLACEHOLDER.into())
        } else {
            Value::String(value.into())
        };
        self.map.insert(field.name().into(), shown);
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        put(self, field, value.into());
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        put(self, field, value.into());
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        put(self, field, value.into());
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        put(self, field, value.into());
    }
}

/// Stores `value` under the field's name, or the placeholder when the name is listed.
fn put(visitor: &mut JsonVisitor<'_>, field: &Field, value: Value) {
    let shown = if is_listed(visitor.names, field.name()) {
        Value::String(PLACEHOLDER.into())
    } else {
        value
    };
    visitor.map.insert(field.name().into(), shown);
}
