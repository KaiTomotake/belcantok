//! The syntax trees of the Belcantok language.
//!
//! The items of this module form the abstract syntax tree produced by the
//! parser. The [`hir`] module holds the tree produced by semantic analysis,
//! in which names are resolved and every expression has a type.

pub mod hir;
mod types;

use belc_diag::Span;
pub use types::{IntType, Type};

/// A whole source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The definitions of the file, in source order.
    pub items: Vec<Item>,
    /// The position of the end of the file.
    pub end: Span,
}

/// A top-level definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A function definition.
    Function(Function),
    /// A type alias definition.
    TypeAlias(TypeAlias),
}

/// A name written in the source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ident {
    /// The name.
    pub name: String,
    /// Where the name is in the source text.
    pub span: Span,
}

/// A function definition, such as `fn add(a: int, b: int) -> int { ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    /// The name of the function.
    pub name: Ident,
    /// The parameters.
    pub params: Vec<Param>,
    /// The type of the value the function returns, if it returns one.
    pub return_type: Option<TypeExpr>,
    /// The statements of the function.
    pub body: Block,
}

/// A parameter of a function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// The name of the parameter.
    pub name: Ident,
    /// The type of the parameter.
    pub ty: TypeExpr,
}

/// A type alias definition, such as `type Meters = int64;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeAlias {
    /// The new name.
    pub name: Ident,
    /// The type the name stands for.
    pub ty: TypeExpr,
}

/// A type written in the source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeExpr {
    /// What the type is.
    pub kind: TypeExprKind,
    /// Where the type is in the source text.
    pub span: Span,
}

/// The kind of a [`TypeExpr`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeExprKind {
    /// A built-in type, such as `int`.
    Builtin(Type),
    /// The name of a type alias.
    Named(String),
}

/// A sequence of statements enclosed in braces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The statements, in source order.
    pub stmts: Vec<Stmt>,
    /// Where the block is in the source text, braces included.
    pub span: Span,
}

/// A statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    /// What the statement is.
    pub kind: StmtKind,
    /// Where the statement is in the source text.
    pub span: Span,
}

/// The kind of a [`Stmt`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StmtKind {
    /// A variable declaration, such as `let x: int = 1;`.
    Let {
        /// The name of the variable.
        name: Ident,
        /// The declared type, if it is written.
        ty: Option<TypeExpr>,
        /// The initial value.
        init: Expr,
    },
    /// An assignment, such as `x = 1;` or `x += 1;`.
    Assign {
        /// The variable assigned to.
        target: Ident,
        /// The operator of a compound assignment, such as `+` for `+=`.
        op: Option<BinaryOp>,
        /// The assigned value, or the right operand of the operator.
        value: Expr,
    },
    /// A print statement, such as `print x;`.
    Print(Expr),
    /// An expression evaluated for its effects, such as `f();`.
    Expr(Expr),
    /// An `if` statement with its `elif` and `else` parts.
    If {
        /// The condition and the block of `if` and of each `elif`.
        branches: Vec<(Expr, Block)>,
        /// The block of `else`, if there is one.
        else_block: Option<Block>,
    },
    /// A `while` loop.
    While {
        /// The condition.
        condition: Expr,
        /// The repeated block.
        body: Block,
    },
    /// A `for` loop over a range, such as `for i in 0..10 { ... }`.
    For {
        /// The loop variable.
        variable: Ident,
        /// The first value of the range.
        start: Expr,
        /// The end of the range.
        end: Expr,
        /// Whether the range includes its end (`..=`).
        inclusive: bool,
        /// The repeated block.
        body: Block,
    },
    /// `break;`
    Break,
    /// `continue;`
    Continue,
    /// A `return` statement, with the returned value if there is one.
    Return(Option<Expr>),
}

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
    /// An integer literal, such as `42` or `42u8`.
    Int(IntLiteral),
    /// A boolean literal: `true` or `false`.
    Bool(bool),
    /// The name of a variable.
    Name(String),
    /// A function call, such as `add(1, 2)`.
    Call {
        /// The name of the called function.
        callee: Ident,
        /// The arguments.
        args: Vec<Expr>,
    },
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
    /// A type conversion, such as `x as int64`.
    Cast {
        /// The converted expression.
        operand: Box<Expr>,
        /// The type converted to.
        ty: TypeExpr,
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
    /// The type given by the suffix of the literal, if it has one.
    pub suffix: Option<IntType>,
}

impl IntLiteral {
    /// Returns the value of the literal, or `None` if it does not fit in a
    /// `u64`.
    pub fn magnitude(&self) -> Option<u64> {
        self.digits.parse().ok()
    }

    /// Returns the type of the literal.
    pub fn ty(&self) -> IntType {
        self.suffix.unwrap_or(IntType::DEFAULT)
    }

    /// Returns the literal as written in the source text.
    pub fn text(&self) -> String {
        format!("{}{}", self.digits, self.suffix.map_or("", IntType::suffix))
    }
}

/// A unary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// Negation: `-`.
    Neg,
    /// Logical negation: `!`.
    Not,
}

impl UnaryOp {
    /// Returns the operator as written in the source text.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Neg => "-",
            Self::Not => "!",
        }
    }
}

/// A binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    /// Equality: `==`.
    Eq,
    /// Inequality: `!=`.
    Ne,
    /// Less than: `<`.
    Lt,
    /// Less than or equal: `<=`.
    Le,
    /// Greater than: `>`.
    Gt,
    /// Greater than or equal: `>=`.
    Ge,
    /// Logical conjunction: `&&`.
    And,
    /// Logical disjunction: `||`.
    Or,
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
            Self::Eq => "==",
            Self::Ne => "!=",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::And => "&&",
            Self::Or => "||",
        }
    }

    /// Returns whether the operator computes an integer from two integers.
    pub fn is_arithmetic(self) -> bool {
        matches!(
            self,
            Self::Add | Self::Sub | Self::Mul | Self::Div | Self::Rem
        )
    }

    /// Returns whether the operator compares two values.
    pub fn is_comparison(self) -> bool {
        matches!(
            self,
            Self::Eq | Self::Ne | Self::Lt | Self::Le | Self::Gt | Self::Ge
        )
    }
}
