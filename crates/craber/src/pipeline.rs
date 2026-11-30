//! Input → `Schema` → layout.
//!
//! Every command routes through here, which is what keeps `serve`, `build` and
//! `export` showing the same diagram: they differ only in how they package the
//! schema this module produces.
//!
//! What to read and how is decided before this is called, in
//! [`crate::options`]. By the time a command gets here the invocation has been
//! checked; what is left is the reading itself.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use craber_core::{Diagnostic, Filter, Flows, Outcome, Schema, SchemaIndex, Workflow};
use craber_layout::{Layout, SugiyamaLayout};

use crate::options::{Input, Source};
use crate::{sql_files, workflows};

/// What a run draws: the laid-out schema, the workflows to play over it, and
/// what was skipped reading either.
pub(crate) struct Loaded {
    pub schema: Schema,
    pub flows: Flows,
    pub diagnostics: Vec<Diagnostic>,
}

/// Read the source, narrow it, lay it out, and read the workflows against it.
///
/// Diagnostics are returned rather than printed so that `serve` can eventually
/// surface them in the UI instead of only on the terminal.
pub(crate) fn load(input: &Input) -> Result<Loaded> {
    let (mut schema, mut diagnostics) = read_schema(input)?.into_parts();

    let filter = Filter::new(&input.include, &input.exclude, input.depth)?;
    filter.apply(&mut schema);

    SugiyamaLayout::default().apply(&mut schema);

    let (flows, found) = read_workflows(input, &schema)?.into_parts();
    diagnostics.extend(found);

    Ok(Loaded {
        schema,
        flows,
        diagnostics,
    })
}

/// Every file [`load`] reads for `input`, without reading any of them.
///
/// This is what `--watch` polls. It is the same listing `load` reads from —
/// [`schema_files`] and [`workflows::files`] — rather than a second account of
/// it, so a kind of input `load` learns to read is watched without being
/// taught twice. Directories are listed afresh on every call, which is what
/// lets a file that was added, or taken out, count as a change.
pub(crate) fn input_files(input: &Input) -> Result<Vec<PathBuf>> {
    let mut files = match &input.source {
        Source::File(path) => schema_files(path)?,
        Source::Dsn(_) => Vec::new(),
    };
    let flows = workflows::files(&input.flows)?.value;
    files.extend(flows.into_iter().map(|file| file.path));
    Ok(files)
}

/// The schema as its source gives it: every table, nowhere yet.
fn read_schema(input: &Input) -> Result<Outcome<Schema>> {
    match &input.source {
        Source::File(path) if path.is_dir() => from_directory(path, input),
        Source::File(path) => from_file(path, input),
        Source::Dsn(dsn) => from_dsn(dsn, input),
    }
}

/// The workflows `--flow` names, each read against the tables that are left
/// on the diagram.
fn read_workflows(input: &Input, schema: &Schema) -> Result<Outcome<Flows>> {
    let (files, mut diagnostics) = workflows::files(&input.flows)?.into_parts();
    let diagram = SchemaIndex::build(schema);
    let mut read: Vec<Workflow> = Vec::with_capacity(files.len());
    for file in &files {
        if read.iter().any(|w| w.name == file.name) {
            diagnostics.push(Diagnostic::warning(format!(
                "two workflows are named {}; the viewer opens only the first",
                file.name
            )));
        }
        let (workflow, found) =
            workflows::read(file, input.dialect, schema, &diagram)?.into_parts();
        diagnostics.extend(found);
        read.push(workflow);
    }
    Ok(Outcome {
        value: Flows::new(read),
        diagnostics,
    })
}

/// The files a `--file` path stands for: the file itself, or — for a
/// directory — the `.sql` files beneath it that make up a schema (see
/// [`sql_files::schema_under`]).
fn schema_files(path: &Path) -> Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    sql_files::schema_under(path)
        .with_context(|| format!("reading schema directory {}", path.display()))
}

fn from_file(path: &Path, input: &Input) -> Result<Outcome<Schema>> {
    let sql = std::fs::read_to_string(path)
        .with_context(|| format!("reading schema file {}", path.display()))?;

    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("schema");
    craber_parser::parse(&sql, input.dialect, name)
        .with_context(|| format!("could not read {}", path.display()))
}

/// Every `.sql` file beneath `dir`, read as one script in order of their paths
/// — so a directory of numbered migrations can be pointed at as it is, its down
/// migrations passed over (see [`sql_files::schema_under`]). The schema is named
/// after the directory, and each file after its path from it, which is what a
/// warning about one of them says.
fn from_directory(dir: &Path, input: &Input) -> Result<Outcome<Schema>> {
    let files = schema_files(dir)?;
    if files.is_empty() {
        bail!(
            "no .sql files under schema directory {} other than down migrations",
            dir.display()
        );
    }
    let mut sources = Vec::with_capacity(files.len());
    for file in &files {
        let sql = std::fs::read_to_string(file)
            .with_context(|| format!("reading schema file {}", file.display()))?;
        sources.push((format!("{}.sql", sql_files::name_within(dir, file)), sql));
    }

    let name = dir.file_name().and_then(|s| s.to_str()).unwrap_or("schema");
    craber_parser::parse_files(&sources, input.dialect, name)
        .with_context(|| format!("could not read {}", dir.display()))
}

/// Connect and read the schema.
///
/// Nothing here may put `dsn` in a message. A connection string carries a
/// password, and CrabER's errors go to stderr and from there into CI logs —
/// which is why this says "the postgres database" where [`from_file`] says
/// which file it could not read.
fn from_dsn(dsn: &str, input: &Input) -> Result<Outcome<Schema>> {
    let dialect = input.dialect;
    craber_introspect::introspect(dsn, dialect)
        .with_context(|| format!("reading the {dialect} database"))
}
