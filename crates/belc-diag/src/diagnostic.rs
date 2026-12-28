use crate::Span;

/// An error reported by the compiler.
///
/// A diagnostic does not hold its final text. It holds the identifier of a
/// message and the arguments of that message, so that the text can be
/// produced in the language chosen by the user when it is rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// The identifier of the message in the translation files.
    pub id: &'static str,
    /// The named arguments substituted into the message.
    pub args: Vec<(&'static str, String)>,
    /// The part of the source the diagnostic points at, if any.
    pub span: Option<Span>,
}

impl Diagnostic {
    /// Creates an error with the message identified by `id`.
    pub fn error(id: &'static str) -> Self {
        Self {
            id,
            args: Vec::new(),
            span: None,
        }
    }

    /// Adds a named argument to the message.
    pub fn with_arg(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.args.push((name, value.into()));
        self
    }

    /// Sets the part of the source the diagnostic points at.
    pub fn with_span(mut self, span: Span) -> Self {
        self.span = Some(span);
        self
    }
}
