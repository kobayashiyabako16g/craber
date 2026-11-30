//! Partial-failure plumbing.
//!
//! A real schema will contain syntax CrabER cannot yet parse, and a diagram of
//! the 95% we understood is far more useful than an error. So the parsing and
//! introspection layers return an [`Outcome`] — a value *plus* the things that
//! went wrong — instead of a `Result` that throws the whole schema away. The
//! `Result` is still there, around it, for the source nothing could be read
//! from.

/// One thing that was skipped or dropped while building a schema.
///
/// Always a warning: the value it came with is intact apart from what this
/// names. A source that could not be read at all is not a diagnostic — it is
/// the `Err` of whichever function was reading it, so that there is one way to
/// fail and a caller cannot go on with a value nobody produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    /// The offending SQL statement or object name, when we have one.
    pub context: Option<String>,
}

impl Diagnostic {
    pub fn warning(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            context: None,
        }
    }

    #[must_use]
    pub fn with_context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "warning: {}", self.message)?;
        if let Some(context) = &self.context {
            write!(f, " ({context})")?;
        }
        Ok(())
    }
}

/// A value produced alongside what was skipped producing it.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome<T> {
    pub value: T,
    pub diagnostics: Vec<Diagnostic>,
}

impl<T> Outcome<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            diagnostics: Vec::new(),
        }
    }

    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    pub fn into_parts(self) -> (T, Vec<Diagnostic>) {
        (self.value, self.diagnostics)
    }
}
