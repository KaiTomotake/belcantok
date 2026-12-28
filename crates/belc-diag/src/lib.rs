//! Diagnostics for the Belcantok compiler.
//!
//! This crate defines the types shared by every compiler stage to describe
//! source locations and errors, the translation of messages into the
//! language chosen by the user, and the rendering of diagnostics as text.

mod diagnostic;
mod render;
mod source;
mod span;
mod translate;

pub use diagnostic::Diagnostic;
pub use render::render;
pub use source::SourceFile;
pub use span::Span;
pub use translate::{Lang, Translator, UnknownLangError};
