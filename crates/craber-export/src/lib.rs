//! A laid-out [`Schema`] as a file: the formats `craber export` writes.
//!
//! This crate is the dispatch that `--format` selects, and the one place a new
//! output format has to be taught about. It is deliberately the only crate that
//! knows the whole set: the binary knows where to put the bytes and nothing
//! about how they were produced.
//!
//! There is no image format. The diagram is drawn in one place, the browser
//! (`craber serve` / `craber build`); a second renderer here drew a different
//! picture of the same schema.
//!
//! Everything here takes a schema that has already been laid out. Positions are
//! read, never computed — layout runs in `craber-layout` — so a schema that
//! never went through it encodes as a diagram with every table at the origin.

mod format;
mod markdown;

pub use crate::format::{Format, UnknownFormat};

use craber_core::{Flows, Schema};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("serializing JSON")]
    Json(#[from] serde_json::Error),
}

/// The schema as Markdown: [`Format::Markdown`] without the `Result`, since
/// writing text cannot fail. A site publishes this beside its `schema.json`.
pub fn markdown(schema: &Schema) -> String {
    markdown::encode(schema)
}

/// Encode a laid-out schema in `format`.
///
/// `flows` is read only by [`Format::Flows`]; every other format is a drawing
/// of the schema alone.
pub fn encode(schema: &Schema, flows: &Flows, format: Format) -> Result<String, Error> {
    match format {
        Format::Json => Ok(serde_json::to_string_pretty(schema)?),
        Format::Markdown => Ok(markdown(schema)),
        Format::Flows => Ok(serde_json::to_string_pretty(flows)?),
    }
}

#[cfg(test)]
mod tests {
    use super::{Format, encode};
    use craber_core::{Flows, Schema};

    #[test]
    fn json_is_the_schema_itself() {
        let encoded = encode(&Schema::new("shop"), &Flows::default(), Format::Json).expect("json");
        assert!(encoded.contains(r#""name": "shop""#), "{encoded}");
    }

    #[test]
    fn flows_is_the_workflows() {
        let encoded =
            encode(&Schema::new("shop"), &Flows::default(), Format::Flows).expect("flows");
        assert!(encoded.contains(r#""flowsVersion": 2"#), "{encoded}");
    }
}
