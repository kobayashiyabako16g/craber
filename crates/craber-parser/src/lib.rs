//! DDL → [`Schema`], and DML → [`Workflow`].
//!
//! Parsing is deliberately forgiving. Real schema dumps are full of statements
//! CrabER has no opinion about (grants, functions, extensions) and of syntax
//! sqlparser-rs does not cover yet. A statement that does not parse is skipped
//! (see `statements`), and one that parses but cannot become part of a table is
//! reported as a [`craber_core::Diagnostic`], so a single unsupported statement
//! never costs the user the whole diagram.
//!
//! What is left for [`ParseError`] is the script of which nothing could be
//! read: there is no diagram to draw the rest of.

mod comments;
mod dialect;
mod flow;
mod names;
mod statements;
mod translate;

use std::fmt;

use craber_core::{Diagnostic, Dialect, Outcome, Schema, SchemaIndex, Workflow};
use sqlparser::ast::Statement;
use sqlparser::parser::Parser;

use crate::dialect::sqlparser_dialect;

/// Nothing could be read: the script does not tokenize, or not one statement
/// of it parsed — and, for several scripts, that was true of every one.
///
/// One line per script that failed, each ending in the script's label when it
/// has one, so a directory of migrations says which files it means.
#[derive(Debug)]
pub struct ParseError {
    dialect: Dialect,
    /// `(label, reason)` per script.
    failures: Vec<(Option<String>, String)>,
}

impl ParseError {
    fn one(dialect: Dialect, reason: &impl ToString) -> Self {
        Self {
            dialect,
            failures: vec![(None, reason.to_string())],
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, (label, reason)) in self.failures.iter().enumerate() {
            if i > 0 {
                f.write_str("\n")?;
            }
            f.write_str(&unreadable(self.dialect, reason))?;
            if let Some(label) = label {
                write!(f, " ({label})")?;
            }
        }
        Ok(())
    }
}

impl std::error::Error for ParseError {}

/// The sentence for a script nothing could be read from, whether it ends up as
/// the error or — one file among several — as a warning.
fn unreadable(dialect: Dialect, reason: &str) -> String {
    format!("could not parse SQL as {dialect}: {reason}")
}

/// Parse a DDL script into a schema, collecting warnings for what was skipped.
///
/// `name` becomes [`Schema::name`] — normally the source filename.
///
/// # Errors
///
/// When nothing of the script could be read.
pub fn parse(
    sql: &str,
    dialect: Dialect,
    name: impl Into<String>,
) -> Result<Outcome<Schema>, ParseError> {
    let mut outcome = Outcome::new(Schema::new(name));
    let statements = statements::read(sql, dialect, &mut outcome.diagnostics)
        .map_err(|error| ParseError::one(dialect, &error))?;
    translate_all(&statements, dialect, &mut outcome);
    Ok(outcome)
}

/// Parse several DDL scripts — a directory of migrations, say — into one
/// schema, as if they were one script in the order given.
///
/// Each source is `(label, sql)`; the label, normally the file's path, is put
/// in front of the context of whatever reading that source raised, so that a
/// `line 12` says which file it is line 12 of. Read as one script, a later
/// file's `ALTER TABLE` amends a table an earlier one created.
///
/// One source that cannot be read at all loses only that source, as one
/// statement that cannot be read loses only that statement: it is a warning.
///
/// # Errors
///
/// When not one source could be read.
pub fn parse_files(
    sources: &[(String, String)],
    dialect: Dialect,
    name: impl Into<String>,
) -> Result<Outcome<Schema>, ParseError> {
    let mut outcome = Outcome::new(Schema::new(name));

    let mut statements = Vec::new();
    let mut failures = Vec::new();
    for (label, sql) in sources {
        let mut warnings = Vec::new();
        match statements::read(sql, dialect, &mut warnings) {
            Ok(read) => statements.extend(read),
            Err(error) => {
                let reason = error.to_string();
                warnings.push(Diagnostic::warning(unreadable(dialect, &reason)));
                failures.push((Some(label.clone()), reason));
            }
        }
        outcome
            .diagnostics
            .extend(warnings.into_iter().map(|mut diagnostic| {
                diagnostic.context = Some(match diagnostic.context.take() {
                    Some(context) => format!("{label} {context}"),
                    None => label.clone(),
                });
                diagnostic
            }));
    }
    if !sources.is_empty() && failures.len() == sources.len() {
        return Err(ParseError { dialect, failures });
    }

    translate_all(&statements, dialect, &mut outcome);
    Ok(outcome)
}

/// Turn the statements that were read into the schema on `outcome`.
fn translate_all(statements: &[Statement], dialect: Dialect, outcome: &mut Outcome<Schema>) {
    // Two passes: define tables and types, then apply the statements that
    // amend them. See `translate` for why the order matters.
    for statement in statements {
        translate::define(statement, dialect, outcome);
    }
    let index = SchemaIndex::build(&outcome.value);
    for statement in statements {
        translate::amend(statement, &index, outcome);
    }

    let diagnostics = craber_core::normalize(&mut outcome.value);
    outcome.diagnostics.extend(diagnostics);
}

/// Parse a script of DML into a workflow, one step per statement.
///
/// `name` becomes [`Workflow::name`] — normally the source filename. A
/// statement that is not DML is a warning and is skipped.
///
/// # Errors
///
/// When the script does not parse.
pub fn parse_flow(
    sql: &str,
    dialect: Dialect,
    name: impl Into<String>,
) -> Result<Outcome<Workflow>, ParseError> {
    let parser_dialect = sqlparser_dialect(dialect);
    let statements = Parser::parse_sql(parser_dialect.as_ref(), sql)
        .map_err(|error| ParseError::one(dialect, &error))?;
    let comments = comments::Comments::read(sql, parser_dialect.as_ref(), statements.len());
    Ok(flow::workflow(&statements, name.into(), &comments))
}
