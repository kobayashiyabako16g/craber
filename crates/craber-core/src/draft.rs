//! A schema while it is still being read.

use crate::diagnostic::Outcome;
use crate::index::TableId;
use crate::ir::{EnumType, Schema, Table};
use crate::normalize::normalize;

/// What a producer — the parser, a live connection — builds, and may change
/// freely: tables in the order they were found, with only what the source
/// stated outright.
///
/// It is a different type from [`Schema`] because it is a different thing. A
/// draft's foreign keys have no cardinality yet, its `REFERENCES t` have no
/// columns, its table ids are unset and it may define a table twice; nothing
/// downstream can draw that. [`finish`](Self::finish) is the only way from one
/// to the other, so a producer cannot forget the step — which used to yield a
/// diagram whose every relationship read many-to-one: wrong, but not wrong
/// enough to look broken.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SchemaDraft {
    /// Display name for the diagram — the database name, or the input filename.
    pub name: String,
    pub tables: Vec<Table>,
    pub enums: Vec<EnumType>,
}

impl SchemaDraft {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tables: Vec::new(),
            enums: Vec::new(),
        }
    }

    /// The table an id from a [`SchemaIndex`](crate::SchemaIndex) built over
    /// [`tables`](Self::tables) names, to amend it.
    pub fn get_mut(&mut self, id: TableId) -> Option<&mut Table> {
        self.tables.get_mut(id.index())
    }

    /// The drawable schema, and what had to be dropped to make it one.
    #[must_use = "the diagnostics name what was dropped"]
    pub fn finish(self) -> Outcome<Schema> {
        let mut schema = Schema::new(self.name);
        schema.tables = self.tables;
        schema.enums = self.enums;
        let diagnostics = normalize(&mut schema);
        Outcome {
            value: schema,
            diagnostics,
        }
    }
}
