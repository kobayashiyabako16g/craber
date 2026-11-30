//! Workflows: DML read as a sequence of steps over the schema, the root of
//! `flows.json`.
//!
//! A workflow is a script of `SELECT`/`INSERT`/`UPDATE`/`DELETE` statements,
//! and each step records which tables and columns its statement reads, writes
//! or deletes. Nothing is executed — this is what the SQL says it touches, so
//! the viewer can play a workflow back over the diagram one step at a time.
//!
//! This is its own file rather than a field of [`Schema`](crate::Schema)
//! because `schema.json` is a public format that older sites read, and a
//! diagram without workflows is the common case. `flows.json` carries its own
//! [`FLOWS_VERSION`] for the same reason `schema.json` does.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::index::SchemaIndex;
use crate::ir::{Schema, TableRef};

/// Bumped whenever `flows.json` changes shape incompatibly.
pub const FLOWS_VERSION: u32 = 2;

/// The name a site serves the workflows under, and the web app fetches.
pub const FLOWS_FILE: &str = "flows.json";

/// Every workflow given to one run. The root of `flows.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Flows {
    pub flows_version: u32,
    pub workflows: Vec<Workflow>,
}

impl Flows {
    pub fn new(workflows: Vec<Workflow>) -> Self {
        Self {
            flows_version: FLOWS_VERSION,
            workflows,
        }
    }
}

impl Default for Flows {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

/// One script of DML, in the order it runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Workflow {
    /// Display name — normally the source filename.
    pub name: String,
    /// What the workflow is for: the comment at the top of its file, when one
    /// stands apart from the first statement. Added after `flowsVersion` 1
    /// shipped; a reader that predates it ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub steps: Vec<Step>,
}

impl Workflow {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            steps: Vec::new(),
        }
    }
}

impl Workflow {
    /// Say which table on the diagram each name in this workflow means.
    ///
    /// A workflow is parsed without a schema in reach, so its statements name
    /// tables the way the SQL did. This resolves each name once, against the
    /// schema the workflow is published beside, by the same rule a foreign key
    /// is resolved with — which is what lets the viewer follow ids and hold no
    /// copy of that rule.
    pub fn link(&mut self, schema: &Schema, index: &SchemaIndex) {
        for step in &mut self.steps {
            for touch in &mut step.touches {
                touch.table_id = index.table_id(schema, &touch.table);
            }
            for join in &mut step.joins {
                for end in [&mut join.left, &mut join.right] {
                    end.table_id = index.table_id(schema, &end.table);
                }
            }
        }
    }
}

/// One statement and what it touches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Step {
    pub kind: StepKind,
    /// The comment written directly above the statement, with no blank line
    /// between. Added after `flowsVersion` 1 shipped, like `description` on
    /// [`Workflow`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The statement, re-rendered from the parse rather than copied from the
    /// source and pretty-printed, so it is laid out over lines the same way
    /// however it was written.
    pub sql: String,
    pub touches: Vec<Touch>,
    pub joins: Vec<Join>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum StepKind {
    Select,
    Insert,
    Update,
    Delete,
}

/// A table a step reads, writes or deletes from, and the columns involved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Touch {
    /// The table as the statement named it.
    pub table: TableRef,
    /// The [`Table::id`](crate::Table::id) that name means on the diagram, or
    /// absent when the diagram has no such table — a typo, or one `--exclude`
    /// dropped. Written by [`Workflow::link`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table_id: Option<String>,
    pub access: Access,
    /// Empty when the statement names no columns (`SELECT *`, `DELETE`).
    pub columns: Vec<String>,
    /// The values the SQL itself writes into or filters these columns by.
    /// Added after `flowsVersion` 1 shipped; a reader that predates it
    /// ignores it, so it did not need a version of its own.
    pub values: Vec<ColumnValue>,
}

/// A value a statement names for one column, as written — nothing is
/// evaluated, so `total + 1` stays `total + 1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ColumnValue {
    pub column: String,
    pub kind: ValueKind,
    /// For [`ValueKind::Set`], the value: `59.80`, `'paid'`, `o.id`. For
    /// [`ValueKind::Filter`], the condition with the column left out:
    /// `= 100`, `IN (1, 2)`, `IS NULL`.
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ValueKind {
    /// Written by `INSERT … VALUES`, `INSERT … SELECT` or `UPDATE … SET`.
    Set,
    /// A condition from `WHERE` or `ON`, against something that is not a column.
    Filter,
}

/// What a step does to a table. A table both read and written in one statement
/// (`UPDATE … WHERE`) is touched once, as the stronger of the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Access {
    Read,
    Write,
    Delete,
}

/// An equality join, `left = right`, as written in an `ON` clause.
///
/// The viewer lights the relationship this matches, when there is one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Join {
    pub left: ColumnRef,
    pub right: ColumnRef,
}

/// A column of a table.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ColumnRef {
    pub table: TableRef,
    /// As [`Touch::table_id`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table_id: Option<String>,
    pub column: String,
}
