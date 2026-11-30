//! The schema objects `schema.json` carries: what the database said.
//!
//! Where a table is drawn and how much of it shows are a different kind of fact
//! and live in [`layout`](super::layout).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ir::Position;

/// Bumped whenever `schema.json` changes shape incompatibly.
///
/// The same file is read by sites published earlier, which are versioned
/// independently of the binary that wrote it — so the
/// reader needs a way to reject a file it does not understand.
pub const SCHEMA_VERSION: u32 = 3;

/// The name a site serves the schema under, and the web app fetches.
pub const SCHEMA_FILE: &str = "schema.json";

/// A whole database, normalized. The root of `schema.json`.
///
/// `tables` and `enums` are read through [`tables`](Self::tables) and
/// [`enums`](Self::enums) and cannot be changed from outside this crate. A
/// schema with tables in it comes from [`SchemaDraft::finish`](crate::SchemaDraft::finish)
/// and nowhere else, so every one a caller can hold has been through the pass
/// that fills in the relationship ends and resolves the references — and stays
/// that way, because the only things that can still change the set of tables
/// ([`Filter`](crate::Filter)) redo the part that depends on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Schema {
    pub schema_version: u32,
    /// Display name for the diagram — the database name, or the input filename.
    pub name: String,
    pub(crate) tables: Vec<Table>,
    pub(crate) enums: Vec<EnumType>,
}

impl Schema {
    /// A schema with nothing in it. One with tables is a
    /// [`SchemaDraft`](crate::SchemaDraft), finished.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            name: name.into(),
            tables: Vec::new(),
            enums: Vec::new(),
        }
    }

    /// The table whose [`qualified_name`](Table::qualified_name) is `name`, or
    /// failing that the one table
    /// whose bare name it is.
    ///
    /// A convenience for looking a table up by what a reader would type. It
    /// compares whole names rather than splitting `name` on a dot, so a quoted
    /// identifier containing one is still found. Resolving a [`TableRef`] is
    /// [`SchemaIndex::resolve`](crate::SchemaIndex::resolve)'s job.
    pub fn table(&self, name: &str) -> Option<&Table> {
        if let Some(table) = self.tables.iter().find(|t| t.qualified_name() == name) {
            return Some(table);
        }
        let mut bare = self.tables.iter().filter(|t| t.name == name);
        let first = bare.next()?;
        bare.next().is_none().then_some(first)
    }

    /// The table an id from [`SchemaIndex`](crate::SchemaIndex) names.
    pub fn get(&self, id: crate::TableId) -> Option<&Table> {
        self.tables.get(id.index())
    }

    pub fn tables(&self) -> &[Table] {
        &self.tables
    }

    pub fn enums(&self) -> &[EnumType] {
        &self.enums
    }

    /// Put the table at `index` of [`tables`](Self::tables) on the canvas.
    ///
    /// The one thing about a finished schema a layout is for changing.
    ///
    /// # Panics
    ///
    /// If there is no such table.
    pub fn place(&mut self, index: usize, position: Position) {
        self.tables[index].position = Some(position);
    }
}

impl Default for Schema {
    fn default() -> Self {
        Self::new("")
    }
}

/// A table (or view) and everything drawn on its node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Table {
    /// What the rest of the file, and `flows.json`, call this table: its
    /// [`qualified_name`](Self::qualified_name). The web app keys its nodes by
    /// it and never works it out for itself.
    ///
    /// Derived, so it is written when a draft is finished, and again by
    /// [`Filter`](crate::Filter), rather than by whoever builds the table.
    pub id: String,
    /// The namespace (`public`, `dbo`, …). Absent for dialects without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub columns: Vec<Column>,
    pub indexes: Vec<TableIndex>,
    /// Primary key column names, in key order.
    pub pk: Vec<String>,
    pub fks: Vec<ForeignKey>,
    /// Assigned by `craber-layout`; absent until layout has run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
}

impl Table {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            id: name.clone(),
            schema: None,
            name,
            comment: None,
            columns: Vec::new(),
            indexes: Vec::new(),
            pk: Vec::new(),
            fks: Vec::new(),
            position: None,
        }
    }

    /// `schema.name` when namespaced, otherwise just `name`.
    pub fn qualified_name(&self) -> String {
        qualified_name(self.schema.as_deref(), &self.name)
    }

    /// A reference to this table.
    pub fn to_ref(&self) -> TableRef {
        TableRef {
            schema: self.schema.clone(),
            name: self.name.clone(),
        }
        .normalized()
    }

    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }

    /// True if `columns` is exactly the primary key or exactly a unique index —
    /// i.e. at most one row can carry any given value tuple.
    pub fn is_unique_tuple(&self, columns: &[String]) -> bool {
        if columns.is_empty() {
            return false;
        }
        let same = |other: &[String]| {
            other.len() == columns.len() && other.iter().all(|c| columns.contains(c))
        };
        same(&self.pk) || self.indexes.iter().any(|i| i.unique && same(&i.columns))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Column {
    pub name: String,
    /// Rendered as written in the source dialect, e.g. `character varying(255)`.
    pub data_type: String,
    pub nullable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

impl Column {
    pub fn new(name: impl Into<String>, data_type: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data_type: data_type.into(),
            nullable: true,
            default: None,
            comment: None,
        }
    }
}

/// A database index on a table.
///
/// Named `TableIndex` rather than `Index` so the generated TypeScript file does
/// not collide with a barrel `index.ts` on case-insensitive filesystems, and so
/// it is not confused with [`SchemaIndex`](crate::SchemaIndex), which is a
/// lookup structure rather than a schema object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TableIndex {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub columns: Vec<String>,
    pub unique: bool,
}

/// Points at a table that may or may not exist in this schema.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TableRef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub name: String,
}

impl TableRef {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            schema: None,
            name: name.into(),
        }
    }

    pub fn qualified(schema: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            schema: Some(schema.into()),
            name: name.into(),
        }
    }

    /// `schema.name` when namespaced, otherwise just `name`.
    pub fn qualified_name(&self) -> String {
        qualified_name(self.schema.as_deref(), &self.name)
    }

    /// The same reference with an empty schema read as no schema.
    #[must_use]
    pub fn normalized(&self) -> Self {
        Self {
            schema: self.schema.clone().filter(|schema| !schema.is_empty()),
            name: self.name.clone(),
        }
    }
}

/// `schema.name`, or `name` when there is no schema — or an empty one, which
/// names no namespace either.
fn qualified_name(schema: Option<&str>, name: &str) -> String {
    match schema {
        Some(schema) if !schema.is_empty() => format!("{schema}.{name}"),
        _ => name.to_owned(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ForeignKey {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub columns: Vec<String>,
    /// The table as the source named it, which may be unqualified, ambiguous
    /// or not in the schema at all.
    pub ref_table: TableRef,
    /// The [`Table::id`] that name means in this schema, or absent when it
    /// means none or more than one — in which case no line is drawn.
    ///
    /// Written when a draft is finished, by the one rule there is for it
    /// ([`SchemaIndex::resolve`](crate::SchemaIndex::resolve)), so that a
    /// reader of the file follows an id instead of resolving names again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_table_id: Option<String>,
    pub ref_columns: Vec<String>,
    #[serde(default)]
    pub on_delete: Action,
    #[serde(default)]
    pub on_update: Action,
    #[serde(default)]
    pub cardinality: Cardinality,
    /// True when the foreign key's own columns are nullable, so a row need not
    /// have a parent at all.
    ///
    /// This is the difference between `zero or one` and `one and only one` at
    /// the referenced end of the line, and it is a fact about the schema rather
    /// than about the drawing: `orders.coupon_id NULL` means an order may have
    /// no coupon, and the diagram should say so.
    #[serde(default)]
    pub optional: bool,
}

impl ForeignKey {
    /// A key exactly as the source declared it, with the facts that are not
    /// declared anywhere left at their defaults.
    ///
    /// [`cardinality`](Self::cardinality) and [`optional`](Self::optional) are
    /// filled in by
    /// [`SchemaDraft::finish`](crate::SchemaDraft::finish),
    /// which needs the whole table — the FK's own columns decide both, and
    /// neither is knowable from the constraint alone. Every producer builds
    /// keys through here and lets that pass finish them, which is what stops
    /// one of them from guessing and drawing a relationship the others do not.
    pub fn declared(columns: Vec<String>, ref_table: TableRef, ref_columns: Vec<String>) -> Self {
        Self {
            name: None,
            columns,
            ref_table,
            ref_table_id: None,
            ref_columns,
            on_delete: Action::default(),
            on_update: Action::default(),
            cardinality: Cardinality::default(),
            optional: false,
        }
    }

    /// The constraint's own name.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// What `ON DELETE` and `ON UPDATE` do.
    #[must_use]
    pub fn with_actions(mut self, on_delete: Action, on_update: Action) -> Self {
        self.on_delete = on_delete;
        self.on_update = on_update;
        self
    }

    /// [`declared`](Self::declared) for the common single-column case.
    pub fn new(
        column: impl Into<String>,
        ref_table: TableRef,
        ref_column: impl Into<String>,
    ) -> Self {
        Self::declared(vec![column.into()], ref_table, vec![ref_column.into()])
    }
}

/// Referential action for `ON DELETE` / `ON UPDATE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Action {
    #[default]
    NoAction,
    Restrict,
    Cascade,
    SetNull,
    SetDefault,
}

impl Action {
    /// The action SQL spells as `words` — `NO ACTION`, `SET NULL` and so on,
    /// in any case — or `None` for anything else.
    ///
    /// Empty reads as `NO ACTION`: it is what a catalog reports for a key that
    /// never said.
    pub fn from_sql(words: &str) -> Option<Self> {
        match words.trim().to_ascii_uppercase().as_str() {
            "NO ACTION" | "" => Some(Self::NoAction),
            "RESTRICT" => Some(Self::Restrict),
            "CASCADE" => Some(Self::Cascade),
            "SET NULL" => Some(Self::SetNull),
            "SET DEFAULT" => Some(Self::SetDefault),
            _ => None,
        }
    }
}

/// Which crow's-foot marker to draw at each end of an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Cardinality {
    OneToOne,
    /// The default: many rows on the referencing side, one on the referenced.
    #[default]
    ManyToOne,
}

/// A named enum type, so `status` columns show their allowed values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EnumType {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub name: String,
    pub values: Vec<String>,
}

impl EnumType {
    /// `schema.name` when namespaced, otherwise just `name`.
    pub fn qualified_name(&self) -> String {
        qualified_name(self.schema.as_deref(), &self.name)
    }
}
