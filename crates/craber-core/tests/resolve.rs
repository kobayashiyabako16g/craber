//! `SchemaIndex::resolve` against `cases/resolve.json`.
//!
//! This is the only place a name is resolved: `--depth` and the parser go
//! through it, and finishing a draft writes what it found into `schema.json` and
//! `flows.json` for the web app to follow. The cases are a table rather than
//! tests so that the rule can be read in one sitting.

use craber_core::{SchemaIndex, Table, TableRef};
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
        let tables: Vec<Table> = case
            .tables
            .iter()
            .map(|table| {
                let mut t = Table::new(table.name.clone());
                t.schema.clone_from(&table.schema);
                t
            })
            .collect();

        let resolved = SchemaIndex::over(&tables)
            .resolve(&case.reference)
            .map(|id| tables[id.index()].qualified_name());
        assert_eq!(resolved, case.expect, "{}", case.case);
    }
}
