//! `SchemaIndex::resolve` against `cases/resolve.json`.
//!
//! This is the only place a name is resolved: `--depth` and the parser go
//! through it, and `link` writes what it found into `schema.json` and
//! `flows.json` for the web app to follow. The cases are a table rather than
//! tests so that the rule can be read in one sitting.

use craber_core::{Schema, SchemaIndex, Table, TableRef};
use serde::Deserialize;

#[derive(Deserialize)]
struct Example {
    case: String,
    tables: Vec<TableRef>,
    #[serde(rename = "ref")]
    reference: TableRef,
    expect: Option<String>,
}

#[test]
fn resolves_every_shared_case() {
    let cases: Vec<Example> =
        serde_json::from_str(include_str!("cases/resolve.json")).expect("cases/resolve.json");
    assert!(!cases.is_empty());

    for case in cases {
        let mut schema = Schema::new("cases");
        for table in &case.tables {
            let mut t = Table::new(table.name.clone());
            t.schema.clone_from(&table.schema);
            schema.tables.push(t);
        }

        let resolved = SchemaIndex::build(&schema)
            .resolve(&case.reference)
            .and_then(|id| schema.get(id))
            .map(craber_core::Table::qualified_name);
        assert_eq!(resolved, case.expect, "{}", case.case);
    }
}
