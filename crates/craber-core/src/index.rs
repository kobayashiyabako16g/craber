//! Resolving [`TableRef`]s to concrete tables, and the FK graph built from that.

use std::collections::HashMap;

use crate::ir::{Schema, Table, TableRef};

/// Position of a table in [`Schema::tables`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TableId(pub(crate) usize);

impl TableId {
    /// The table's position in [`Schema::tables`].
    pub fn index(self) -> usize {
        self.0
    }
}

/// One resolved foreign key, as a graph edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    /// The referencing table.
    pub from: TableId,
    /// The referenced table.
    pub to: TableId,
    /// Index into the referencing table's `fks`.
    pub fk: usize,
}

/// Name lookup over a [`Schema`].
///
/// DDL files reference tables inconsistently — sometimes `public.users`,
/// sometimes bare `users` — so:
///
/// - a qualified reference matches that exact table, and failing that the one
///   *unqualified* table of that name: an unqualified table lives in whatever
///   the default schema is, which may well be the one named. A table in a
///   different named schema is a different table, and never matches;
/// - an unqualified reference matches by bare name, but only when that name is
///   unambiguous across schemas.
///
/// Every lookup in CrabER goes through here — the parser's `ALTER TABLE`
/// included — so a reference and an amendment never disagree about which
/// table a name means. The web app does not look names up at all: finishing a
/// draft writes what each one resolved to into the file, as
/// [`ForeignKey::ref_table_id`](crate::ForeignKey::ref_table_id).
/// `tests/cases/resolve.json` is the table of cases the rule is held to.
pub struct SchemaIndex {
    exact: HashMap<TableRef, Vec<usize>>,
    bare: HashMap<String, Vec<usize>>,
}

impl SchemaIndex {
    pub fn build(schema: &Schema) -> Self {
        Self::over(&schema.tables)
    }

    /// [`build`](Self::build) for tables not yet in a [`Schema`] — a
    /// [`SchemaDraft`](crate::SchemaDraft)'s, which a producer amends by the
    /// ids this gives. Adding or removing a table afterwards leaves those ids
    /// pointing at the wrong one, so the index is rebuilt when that happens.
    pub fn over(tables: &[Table]) -> Self {
        let mut exact: HashMap<TableRef, Vec<usize>> = HashMap::new();
        let mut bare: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, table) in tables.iter().enumerate() {
            exact.entry(table.to_ref()).or_default().push(i);
            bare.entry(table.name.clone()).or_default().push(i);
        }
        Self { exact, bare }
    }

    /// Resolve a reference, or `None` if the target is missing or ambiguous.
    pub fn resolve(&self, target: &TableRef) -> Option<TableId> {
        let target = target.normalized();
        let candidates = if target.schema.is_some() {
            match self.exact.get(&target) {
                Some(candidates) => candidates,
                None => self.exact.get(&TableRef::new(target.name))?,
            }
        } else {
            self.bare.get(&target.name)?
        };
        match candidates.as_slice() {
            [only] => Some(TableId(*only)),
            _ => None,
        }
    }

    /// [`resolve`](Self::resolve), as the [`Table::id`](crate::Table::id) the
    /// wire format refers to a table by.
    pub fn table_id(&self, schema: &Schema, target: &TableRef) -> Option<String> {
        let table = schema.get(self.resolve(target)?)?;
        Some(table.id.clone())
    }

    /// Every foreign key whose target exists in this schema. Dangling
    /// references are silently dropped: there is nothing to draw an edge to.
    pub fn edges(&self, schema: &Schema) -> Vec<Edge> {
        let mut edges = Vec::new();
        for (i, table) in schema.tables.iter().enumerate() {
            for (fk_index, fk) in table.fks.iter().enumerate() {
                if let Some(to) = self.resolve(&fk.ref_table) {
                    edges.push(Edge {
                        from: TableId(i),
                        to,
                        fk: fk_index,
                    });
                }
            }
        }
        edges
    }

    /// Undirected adjacency over the FK graph. Relationships are navigated in
    /// both directions in the UI, so `--depth` must not care about direction.
    pub fn adjacency(&self, schema: &Schema) -> Vec<Vec<TableId>> {
        let mut adjacency = vec![Vec::new(); schema.tables.len()];
        for edge in self.edges(schema) {
            if edge.from == edge.to {
                continue;
            }
            adjacency[edge.from.0].push(edge.to);
            adjacency[edge.to.0].push(edge.from);
        }
        adjacency
    }
}
