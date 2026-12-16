#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Int,   // int
    Float, // float
    Bool,  // bool
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg, // -x
    Not, // !x
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add, // +
    Sub, // -
    Mul, // *
    Div, // /
    Rem, // %
    Eq,  // ==
    Ne,  // !=
    Lt,  // <
    Le,  // <=
    Gt,  // >
    Ge,  // >=
    And, // &&
    Or,  // ||
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompoundAssignOp {
    Add, // +=
    Sub, // -=
    Mul, // *=
    Div, // /=
    Rem, // %=
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(u64),
    Float(f64),
    Bool(bool),
    Var(String),
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        target: String,
        ty: Option<Type>,
        value: Expr,
    },
    Const {
        target: String,
        ty: Option<Type>,
        value: Expr,
    },
    Assign {
        target: String,
        value: Expr,
    },
    CompoundAssign {
        op: CompoundAssignOp,
        target: String,
        value: Expr,
    },
    Print(Expr),
    Expr(Expr),
}

pub type Program = Vec<Stmt>;
