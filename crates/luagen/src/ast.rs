pub type Name = String;

pub type LuaString = Vec<u8>;

/// `chunk ::= block`
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub block: Block,
}

/// `block ::= {stat} [retstat]`
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub stats: Vec<Stat>,
    pub ret: Option<RetStat>,
}

/// `retstat ::= return [explist] [';']`
#[derive(Debug, Clone, PartialEq)]
pub struct RetStat {
    pub values: Vec<Exp>,
    pub semicolon: bool,
}

/// `stat`
#[derive(Debug, Clone, PartialEq)]
pub enum Stat {
    /// `';'`
    Empty,

    /// `varlist '=' explist`
    Assign { targets: Vec<Var>, values: Vec<Exp> },

    /// `functioncall`
    Call(FunctionCall),

    /// `label ::= '::' Name '::'`
    Label(Name),

    /// `break`
    Break,

    /// `goto Name`
    Goto(Name),

    /// `do block end`
    Do(Block),

    /// `while exp do block end`
    While { cond: Exp, body: Block },

    /// `repeat block until exp`
    Repeat { body: Block, cond: Exp },

    /// `if exp then block {elseif exp then block} [else block] end`
    If {
        cond: Exp,
        then_block: Block,
        elseifs: Vec<(Exp, Block)>,
        else_block: Option<Block>,
    },

    /// `for Name '=' exp ',' exp [',' exp] do block end`
    NumericFor {
        var: Name,
        start: Exp,
        limit: Exp,
        step: Option<Exp>,
        body: Block,
    },

    /// `for namelist in explist do block end`
    GenericFor {
        vars: Vec<Name>,
        exprs: Vec<Exp>,
        body: Block,
    },

    /// `function funcname funcbody`
    Function { name: FuncName, body: FuncBody },

    /// `local function Name funcbody`
    LocalFunction { name: Name, body: FuncBody },

    /// `global function Name funcbody`
    GlobalFunction { name: Name, body: FuncBody },

    /// `local attnamelist ['=' explist]`
    Local {
        names: AttNameList<LocalAttrib>,
        values: Vec<Exp>,
    },

    /// `global attnamelist ['=' explist]`
    Global {
        names: AttNameList<GlobalAttrib>,
        values: Vec<Exp>,
    },

    /// `global [attrib] '*'`
    GlobalAll { attrib: Option<GlobalAttrib> },
}

/// `attnamelist ::= [attrib] Name [attrib] {',' Name [attrib]}`
#[derive(Debug, Clone, PartialEq)]
pub struct AttNameList<A> {
    pub prefix: Option<A>,
    pub names: Vec<AttName<A>>,
}

/// `Name [attrib]`
#[derive(Debug, Clone, PartialEq)]
pub struct AttName<A> {
    pub name: Name,
    pub attrib: Option<A>,
}

/// `attrib ::= '<' Name '>'`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocalAttrib {
    /// `<const>`
    Const,
    /// `<close>`
    Close,
}

/// `attrib ::= '<' Name '>'`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlobalAttrib {
    /// `<const>`
    Const,
}

/// `funcname ::= Name {'.' Name} [':' Name]`
#[derive(Debug, Clone, PartialEq)]
pub struct FuncName {
    pub base: Name,
    pub fields: Vec<Name>,
    pub method: Option<Name>,
}

/// `var ::= Name | prefixexp '[' exp ']' | prefixexp '.' Name`
#[derive(Debug, Clone, PartialEq)]
pub enum Var {
    /// `Name`
    Name(Name),
    /// `prefixexp '[' exp ']'`
    Index {
        table: Box<PrefixExp>,
        key: Box<Exp>,
    },
    /// `prefixexp '.' Name`
    Field { table: Box<PrefixExp>, field: Name },
}

/// `prefixexp ::= var | functioncall | '(' exp ')'`
#[derive(Debug, Clone, PartialEq)]
pub enum PrefixExp {
    /// `var`
    Var(Var),
    /// `functioncall`
    Call(FunctionCall),
    /// `'(' exp ')'`
    Paren(Box<Exp>),
}

/// `functioncall ::= prefixexp args | prefixexp ':' Name args`
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionCall {
    pub callee: Box<PrefixExp>,
    pub method: Option<Name>,
    pub args: Args,
}

/// `args ::= '(' [explist] ')' | tableconstructor | LiteralString`
#[derive(Debug, Clone, PartialEq)]
pub enum Args {
    /// `'(' [explist] ')'`
    Parens(Vec<Exp>),
    /// `tableconstructor`
    Table(TableConstructor),
    /// `LiteralString`
    String(LuaString),
}

/// `exp`
#[derive(Debug, Clone, PartialEq)]
pub enum Exp {
    /// `nil`
    Nil,
    /// `false`
    False,
    /// `true`
    True,
    /// `Numeral`
    Number(Numeral),
    /// `LiteralString`
    String(LuaString),
    /// `'...'`
    Vararg,
    /// `functiondef ::= function funcbody`
    Function(FuncBody),
    /// `prefixexp`
    Prefix(PrefixExp),
    /// `tableconstructor`
    Table(TableConstructor),
    /// `exp binop exp`
    Binary {
        op: BinOp,
        lhs: Box<Exp>,
        rhs: Box<Exp>,
    },
    /// `unop exp`
    Unary { op: UnOp, operand: Box<Exp> },
}

/// `Numeral`
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Numeral {
    Integer(i64),
    Float(f64),
}

/// `binop`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinOp {
    /// `'+'`
    Add,
    /// `'-'`
    Sub,
    /// `'*'`
    Mul,
    /// `'/'`
    Div,
    /// `'//'`
    IDiv,
    /// `'^'`
    Pow,
    /// `'%'`
    Mod,
    /// `'&'`
    BAnd,
    /// `'~'`
    BXor,
    /// `'|'`
    BOr,
    /// `'>>'`
    Shr,
    /// `'<<'`
    Shl,
    /// `'..'`
    Concat,
    /// `'<'`
    Lt,
    /// `'<='`
    Le,
    /// `'>'`
    Gt,
    /// `'>='`
    Ge,
    /// `'=='`
    Eq,
    /// `'~='`
    Ne,
    /// `and`
    And,
    /// `or`
    Or,
}

/// `unop`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnOp {
    /// `'-'`
    Neg,
    /// `not`
    Not,
    /// `'#'`
    Len,
    /// `'~'`
    BNot,
}

/// `funcbody ::= '(' [parlist] ')' block end`
#[derive(Debug, Clone, PartialEq)]
pub struct FuncBody {
    pub params: ParList,
    pub body: Block,
}

/// `parlist ::= namelist [',' varargparam] | varargparam`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParList {
    pub names: Vec<Name>,
    pub vararg: Option<VarargParam>,
}

/// `varargparam ::= '...' [Name]`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VarargParam {
    pub name: Option<Name>,
}

/// `tableconstructor ::= '{' [fieldlist] '}'`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableConstructor {
    pub fields: Vec<Field>,
    pub seps: Vec<FieldSep>,
}

/// `field ::= '[' exp ']' '=' exp | Name '=' exp | exp`
#[derive(Debug, Clone, PartialEq)]
pub enum Field {
    /// `'[' exp ']' '=' exp`
    Keyed { key: Exp, value: Exp },
    /// `Name '=' exp`
    Named { name: Name, value: Exp },
    /// `exp`
    Positional(Exp),
}

/// `fieldsep ::= ',' | ';'`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldSep {
    /// `','`
    Comma,
    /// `';'`
    Semicolon,
}
