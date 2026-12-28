//! The tree produced by semantic analysis.
//!
//! Compared to the abstract syntax tree, names are replaced by indices,
//! every expression has a type, type aliases are replaced by the types they
//! stand for, and constructs that only differ in how they are written are
//! merged: `elif` is an `if` inside an `else`, and `x += 1` is `x = x + 1`.

use belc_diag::Span;

use crate::{BinaryOp, Type, UnaryOp};

/// A checked program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The functions of the program, in source order.
    pub functions: Vec<Function>,
    /// The `main` function.
    pub main: FunctionId,
}

/// The index of a function in [`Program::functions`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FunctionId(pub usize);

/// The index of a variable in [`Function::locals`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalId(pub usize);

/// A function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    /// The name of the function.
    pub name: String,
    /// The parameters and variables of the function. The parameters come
    /// first, in source order.
    pub locals: Vec<Local>,
    /// The number of parameters.
    pub param_count: usize,
    /// The type of the value the function returns, if it returns one.
    pub return_type: Option<Type>,
    /// The statements of the function.
    pub body: Vec<Stmt>,
}

/// A parameter or a variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    /// The name of the variable.
    pub name: String,
    /// The type of the variable.
    pub ty: Type,
}

/// A statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// Declares a variable and gives it its initial value.
    Let {
        /// The declared variable.
        local: LocalId,
        /// The initial value.
        init: Expr,
    },
    /// Assigns a value to a variable.
    Assign {
        /// The variable assigned to.
        local: LocalId,
        /// The assigned value.
        value: Expr,
    },
    /// Prints a value followed by a line break.
    Print(Expr),
    /// Evaluates an expression for its effects.
    Expr(Expr),
    /// Runs one of two blocks depending on a condition.
    If {
        /// The condition.
        condition: Expr,
        /// The statements run when the condition is true.
        then_body: Vec<Stmt>,
        /// The statements run when the condition is false.
        else_body: Vec<Stmt>,
    },
    /// Repeats a block while a condition is true.
    While {
        /// The condition.
        condition: Expr,
        /// The repeated statements.
        body: Vec<Stmt>,
    },
    /// Repeats a block for each value of a range.
    For {
        /// The loop variable.
        variable: LocalId,
        /// The first value of the range.
        start: Expr,
        /// The end of the range.
        end: Expr,
        /// Whether the range includes its end.
        inclusive: bool,
        /// The repeated statements.
        body: Vec<Stmt>,
    },
    /// Leaves the innermost loop.
    Break,
    /// Starts the next iteration of the innermost loop.
    Continue,
    /// Returns from the function, with a value if the function returns one.
    Return(Option<Expr>),
}

/// An expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    /// What the expression is.
    pub kind: ExprKind,
    /// The type of the value of the expression. Only a call to a function
    /// that returns no value has none.
    pub ty: Option<Type>,
    /// Where the expression is in the source text.
    pub span: Span,
}

/// The kind of an [`Expr`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    /// An integer constant. A literal directly preceded by a minus sign is
    /// a negative constant.
    Int(i128),
    /// A boolean constant.
    Bool(bool),
    /// The value of a variable.
    Local(LocalId),
    /// A function call.
    Call {
        /// The called function.
        function: FunctionId,
        /// The arguments.
        args: Vec<Expr>,
    },
    /// A unary operation.
    Unary {
        /// The operator.
        op: UnaryOp,
        /// The expression the operator applies to.
        operand: Box<Expr>,
    },
    /// A binary operation. Both operands have the same type.
    Binary {
        /// The operator.
        op: BinaryOp,
        /// The left operand.
        lhs: Box<Expr>,
        /// The right operand.
        rhs: Box<Expr>,
    },
    /// A conversion to the type of the expression.
    Cast(Box<Expr>),
}
