//! The abstract syntax tree of the Belcantok language.

use belc_diag::Span;

/// An expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    /// What the expression is.
    pub kind: ExprKind,
    /// Where the expression is in the source text.
    pub span: Span,
}

/// The kind of an [`Expr`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    /// An integer literal, such as `42`.
    Int(IntLiteral),
    /// A unary operation, such as `-1`.
    Unary {
        /// The operator.
        op: UnaryOp,
        /// The expression the operator applies to.
        operand: Box<Expr>,
    },
    /// A binary operation, such as `1 + 2`.
    Binary {
        /// The operator.
        op: BinaryOp,
        /// The left operand.
        lhs: Box<Expr>,
        /// The right operand.
        rhs: Box<Expr>,
    },
    /// An expression enclosed in parentheses, such as `(1)`.
    Paren(Box<Expr>),
    /// A placeholder for an expression that could not be parsed.
    Error,
}

/// An integer literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntLiteral {
    /// The decimal digits of the literal as written in the source text.
    pub digits: String,
}

impl IntLiteral {
    /// Returns the value of the literal, or `None` if it does not fit in a
    /// `u64`.
    pub fn magnitude(&self) -> Option<u64> {
        self.digits.parse().ok()
    }
}

/// A unary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// Negation: `-`.
    Neg,
}

impl UnaryOp {
    /// Returns the operator as written in the source text.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Neg => "-",
        }
    }
}

/// A binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    /// Addition: `+`.
    Add,
    /// Subtraction: `-`.
    Sub,
    /// Multiplication: `*`.
    Mul,
    /// Division: `/`.
    Div,
    /// Remainder: `%`.
    Rem,
}

impl BinaryOp {
    /// Returns the operator as written in the source text.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Rem => "%",
        }
    }
}
