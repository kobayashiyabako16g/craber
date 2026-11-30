//! The CrabER schema IR.
//!
//! Every CrabER output — the static site, `serve`, `export` — is rendered from
//! the [`Schema`] defined here, serialized as
//! `schema.json`. That makes these types a public wire format rather than an
//! internal convenience: see [`SCHEMA_VERSION`].

// Private, and re-exported below: one path to each item, `craber_core::Table`,
// rather than three.
mod diagnostic;
mod dialect;
mod draft;
mod filter;
mod flow;
mod geometry;
mod index;
mod ir;
mod normalize;

pub use diagnostic::{Diagnostic, Outcome};
pub use dialect::{Dialect, UnknownDialect};
pub use draft::SchemaDraft;
pub use filter::{Filter, FilterError};
pub use flow::{
    Access, ColumnRef, ColumnValue, FLOWS_FILE, FLOWS_VERSION, Flows, Join, Step, StepKind, Touch,
    ValueKind, Workflow,
};
pub use geometry::{metrics, node_size};
pub use index::{Edge, SchemaIndex, TableId};
pub use ir::{
    Action, Cardinality, Column, EnumType, ForeignKey, Position, SCHEMA_FILE, SCHEMA_VERSION,
    Schema, Table, TableIndex, TableRef,
};
