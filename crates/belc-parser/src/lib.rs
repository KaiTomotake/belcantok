//! Syntactic analysis for the Belcantok language.
//!
//! [`parse`] turns a source text into a syntax tree with a hand-written
//! recursive descent parser. The grammar is:
//!
//! ```text
//! program        = { function | type_alias } ;
//! function       = "fn" IDENT "(" [ param { "," param } ] ")" [ "->" type ] block ;
//! param          = IDENT ":" type ;
//! type_alias     = "type" IDENT "=" type ";" ;
//! type           = BUILTIN_TYPE | IDENT ;
//! block          = "{" { statement } "}" ;
//! statement      = "let" IDENT [ ":" type ] "=" expr ";"
//!                | "print" expr ";"
//!                | "if" expr block { "elif" expr block } [ "else" block ]
//!                | "while" expr block
//!                | "for" IDENT "in" expr ( ".." | "..=" ) expr block
//!                | "break" ";"
//!                | "continue" ";"
//!                | "return" [ expr ] ";"
//!                | IDENT ( "=" | "+=" | "-=" | "*=" | "/=" | "%=" ) expr ";"
//!                | expr ";" ;
//! expr           = and { "||" and } ;
//! and            = comparison { "&&" comparison } ;
//! comparison     = additive [ ( "==" | "!=" | "<" | "<=" | ">" | ">=" ) additive ] ;
//! additive       = multiplicative { ( "+" | "-" ) multiplicative } ;
//! multiplicative = cast { ( "*" | "/" | "%" ) cast } ;
//! cast           = unary { "as" type } ;
//! unary          = ( "-" | "!" ) unary | primary ;
//! primary        = INT | "true" | "false" | IDENT [ "(" [ expr { "," expr } ] ")" ]
//!                | "(" expr ")" ;
//! ```

use belc_ast::{
    BinaryOp,
    Block,
    Expr,
    ExprKind,
    Function,
    Ident,
    IntLiteral,
    IntType,
    Item,
    Param,
    Program,
    Stmt,
    StmtKind,
    Type,
    TypeAlias,
    TypeExpr,
    TypeExprKind,
    UnaryOp,
};
use belc_diag::{Diagnostic, Span};
use belc_lexer::{Token, TokenKind, split_int_literal};

/// The result of [`parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOutput {
    /// The syntax tree of the source text.
    ///
    /// Expressions that could not be parsed are represented by
    /// [`ExprKind::Error`], and definitions and statements that could not be
    /// parsed are left out. Nothing is missing when `diagnostics` is empty.
    pub program: Program,
    /// The lexical and syntax errors found.
    pub diagnostics: Vec<Diagnostic>,
}

/// Parses `source`.
pub fn parse(source: &str) -> ParseOutput {
    let lexed = belc_lexer::lex(source);
    let mut parser = Parser {
        source,
        tokens: lexed.tokens,
        position: 0,
        diagnostics: lexed.diagnostics,
        last_error_offset: None,
    };
    let program = parser.program();
    ParseOutput {
        program,
        diagnostics: parser.diagnostics,
    }
}

struct Parser<'a> {
    source: &'a str,
    tokens: Vec<Token>,
    position: usize,
    diagnostics: Vec<Diagnostic>,
    /// The offset of the token the last syntax error was reported at.
    last_error_offset: Option<usize>,
}

impl Parser<'_> {
    fn peek(&self) -> Token {
        self.tokens[self.position]
    }

    fn at(&self, kind: TokenKind) -> bool {
        self.peek().kind == kind
    }

    fn advance(&mut self) -> Token {
        let token = self.peek();
        if token.kind != TokenKind::Eof {
            self.position += 1;
        }
        token
    }

    /// Consumes the current token if it is of the given kind.
    fn eat(&mut self, kind: TokenKind) -> Option<Token> {
        self.at(kind).then(|| self.advance())
    }

    fn text(&self, span: Span) -> &str {
        &self.source[span.start..span.end]
    }

    /// Reports a syntax error at the current token.
    ///
    /// The message is `<id>-eof` when the current token is the end of the
    /// input, and `id` with the text of the token as the `found` argument
    /// otherwise. Only one error is reported per token, so that an error does
    /// not cause further errors at the same place.
    fn error_at_current(&mut self, id: &'static str, eof_id: &'static str) -> ErrorBuilder<'_> {
        let token = self.peek();
        if self.last_error_offset == Some(token.span.start) {
            return ErrorBuilder(None);
        }
        self.last_error_offset = Some(token.span.start);
        let diagnostic = if token.kind == TokenKind::Eof {
            Diagnostic::error(eof_id)
        } else {
            Diagnostic::error(id).with_arg("found", self.text(token.span))
        };
        self.diagnostics.push(diagnostic.with_span(token.span));
        ErrorBuilder(self.diagnostics.last_mut())
    }

    /// Consumes the current token if it is of the given kind, and reports
    /// that `expected` is missing otherwise.
    fn expect(&mut self, kind: TokenKind, expected: &'static str) -> Option<Token> {
        let token = self.eat(kind);
        if token.is_none() {
            self.error_at_current("parse-expected-token", "parse-expected-token-eof")
                .with_arg("expected", expected);
        }
        token
    }

    fn expect_ident(&mut self) -> Option<Ident> {
        match self.eat(TokenKind::Ident) {
            Some(token) => Some(Ident {
                name: self.text(token.span).to_owned(),
                span: token.span,
            }),
            None => {
                self.error_at_current("parse-expected-name", "parse-expected-name-eof");
                None
            }
        }
    }

    fn program(&mut self) -> Program {
        let mut items = Vec::new();
        loop {
            match self.peek().kind {
                TokenKind::Eof => break,
                TokenKind::Fn => {
                    if let Some(function) = self.function() {
                        items.push(Item::Function(function));
                    }
                }
                TokenKind::Type => {
                    if let Some(alias) = self.type_alias() {
                        items.push(Item::TypeAlias(alias));
                    }
                }
                _ => {
                    self.error_at_current("parse-expected-item", "parse-expected-item");
                    self.skip_to_item();
                }
            }
        }
        Program {
            items,
            end: self.peek().span,
        }
    }

    /// Skips tokens up to the next one that starts a definition.
    fn skip_to_item(&mut self) {
        while !matches!(
            self.peek().kind,
            TokenKind::Fn | TokenKind::Type | TokenKind::Eof
        ) {
            self.advance();
        }
    }

    fn function(&mut self) -> Option<Function> {
        self.advance();
        let parsed = self.function_after_keyword();
        if parsed.is_none() {
            self.skip_to_item();
        }
        parsed
    }

    fn function_after_keyword(&mut self) -> Option<Function> {
        let name = self.expect_ident()?;
        self.expect(TokenKind::LParen, "(")?;
        let mut params = Vec::new();
        if !self.at(TokenKind::RParen) {
            loop {
                let name = self.expect_ident()?;
                self.expect(TokenKind::Colon, ":")?;
                let ty = self.type_expr()?;
                params.push(Param { name, ty });
                if self.eat(TokenKind::Comma).is_none() {
                    break;
                }
            }
        }
        self.expect(TokenKind::RParen, ")")?;
        let return_type = match self.eat(TokenKind::Arrow) {
            Some(_) => Some(self.type_expr()?),
            None => None,
        };
        let body = self.block()?;
        Some(Function {
            name,
            params,
            return_type,
            body,
        })
    }

    fn type_alias(&mut self) -> Option<TypeAlias> {
        self.advance();
        let parsed = self.type_alias_after_keyword();
        if parsed.is_none() {
            self.skip_to_item();
        }
        parsed
    }

    fn type_alias_after_keyword(&mut self) -> Option<TypeAlias> {
        let name = self.expect_ident()?;
        self.expect(TokenKind::Assign, "=")?;
        let ty = self.type_expr()?;
        self.expect(TokenKind::Semicolon, ";")?;
        Some(TypeAlias { name, ty })
    }

    fn type_expr(&mut self) -> Option<TypeExpr> {
        let token = self.peek();
        let kind = match token.kind {
            TokenKind::IntType(ty) => TypeExprKind::Builtin(Type::Int(ty)),
            TokenKind::Bool => TypeExprKind::Builtin(Type::Bool),
            TokenKind::Ident => TypeExprKind::Named(self.text(token.span).to_owned()),
            _ => {
                self.error_at_current("parse-expected-type", "parse-expected-type-eof");
                return None;
            }
        };
        self.advance();
        Some(TypeExpr {
            kind,
            span: token.span,
        })
    }

    fn block(&mut self) -> Option<Block> {
        let open = self.expect(TokenKind::LBrace, "{")?;
        let mut stmts = Vec::new();
        // A definition cannot be inside a function, so `fn` or `type` here
        // most likely follows a missing `}`.
        while !matches!(
            self.peek().kind,
            TokenKind::RBrace | TokenKind::Eof | TokenKind::Fn | TokenKind::Type
        ) {
            let before = self.position;
            match self.statement() {
                Some(stmt) => stmts.push(stmt),
                None => self.skip_to_statement(before),
            }
        }
        let close = self.expect(TokenKind::RBrace, "}");
        let end = close.map_or(self.peek().span, |token| token.span);
        Some(Block {
            stmts,
            span: open.span.to(end),
        })
    }

    /// Skips the rest of a statement that could not be parsed. `before` is
    /// the position of the first token of the statement.
    fn skip_to_statement(&mut self, before: usize) {
        // Always skip at least one token, so that parsing makes progress.
        if self.position == before {
            self.advance();
        }
        let mut depth = 0_usize;
        loop {
            match self.peek().kind {
                TokenKind::Eof => return,
                TokenKind::LBrace => depth += 1,
                TokenKind::RBrace if depth == 0 => return,
                TokenKind::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        self.advance();
                        return;
                    }
                }
                TokenKind::Semicolon if depth == 0 => {
                    self.advance();
                    return;
                }
                TokenKind::Fn | TokenKind::Type => return,
                _ => {}
            }
            self.advance();
        }
    }

    fn statement(&mut self) -> Option<Stmt> {
        let first = self.peek();
        let kind = match first.kind {
            TokenKind::Let => {
                self.advance();
                let name = self.expect_ident()?;
                let ty = match self.eat(TokenKind::Colon) {
                    Some(_) => Some(self.type_expr()?),
                    None => None,
                };
                self.expect(TokenKind::Assign, "=")?;
                let init = self.expr();
                self.expect(TokenKind::Semicolon, ";")?;
                StmtKind::Let { name, ty, init }
            }
            TokenKind::Print => {
                self.advance();
                let value = self.expr();
                self.expect(TokenKind::Semicolon, ";")?;
                StmtKind::Print(value)
            }
            TokenKind::If => {
                self.advance();
                let mut branches = vec![(self.expr(), self.block()?)];
                while self.eat(TokenKind::Elif).is_some() {
                    branches.push((self.expr(), self.block()?));
                }
                let else_block = match self.eat(TokenKind::Else) {
                    Some(_) => {
                        if self.at(TokenKind::If) {
                            self.error_at_current("parse-else-if", "parse-else-if");
                            return None;
                        }
                        Some(self.block()?)
                    }
                    None => None,
                };
                StmtKind::If {
                    branches,
                    else_block,
                }
            }
            TokenKind::While => {
                self.advance();
                let condition = self.expr();
                let body = self.block()?;
                StmtKind::While { condition, body }
            }
            TokenKind::For => {
                self.advance();
                let variable = self.expect_ident()?;
                self.expect(TokenKind::In, "in")?;
                let start = self.expr();
                let inclusive = match self.peek().kind {
                    TokenKind::DotDot => false,
                    TokenKind::DotDotEq => true,
                    _ => {
                        self.error_at_current("parse-expected-token", "parse-expected-token-eof")
                            .with_arg("expected", "..");
                        return None;
                    }
                };
                self.advance();
                let end = self.expr();
                let body = self.block()?;
                StmtKind::For {
                    variable,
                    start,
                    end,
                    inclusive,
                    body,
                }
            }
            TokenKind::Break => {
                self.advance();
                self.expect(TokenKind::Semicolon, ";")?;
                StmtKind::Break
            }
            TokenKind::Continue => {
                self.advance();
                self.expect(TokenKind::Semicolon, ";")?;
                StmtKind::Continue
            }
            TokenKind::Return => {
                self.advance();
                let value = if self.at(TokenKind::Semicolon) {
                    None
                } else {
                    Some(self.expr())
                };
                self.expect(TokenKind::Semicolon, ";")?;
                StmtKind::Return(value)
            }
            _ => {
                let expr = self.expr();
                let kind = match assignment_operator(self.peek().kind) {
                    Some(op) => {
                        let operator = self.advance();
                        let value = self.expr();
                        match expr.kind {
                            ExprKind::Name(name) => StmtKind::Assign {
                                target: Ident {
                                    name,
                                    span: expr.span,
                                },
                                op,
                                value,
                            },
                            // A target that could not be parsed has already
                            // been reported.
                            ExprKind::Error => StmtKind::Expr(expr),
                            _ => {
                                self.diagnostics.push(
                                    Diagnostic::error("parse-invalid-assignment-target")
                                        .with_arg("op", self.text(operator.span))
                                        .with_span(expr.span),
                                );
                                StmtKind::Expr(Expr {
                                    kind: ExprKind::Error,
                                    span: expr.span,
                                })
                            }
                        }
                    }
                    None => StmtKind::Expr(expr),
                };
                self.expect(TokenKind::Semicolon, ";")?;
                kind
            }
        };
        let last = self.tokens[self.position - 1];
        Some(Stmt {
            kind,
            span: first.span.to(last.span),
        })
    }

    fn expr(&mut self) -> Expr {
        let mut lhs = self.and();
        while self.eat(TokenKind::OrOr).is_some() {
            let rhs = self.and();
            lhs = binary(BinaryOp::Or, lhs, rhs);
        }
        lhs
    }

    fn and(&mut self) -> Expr {
        let mut lhs = self.comparison();
        while self.eat(TokenKind::AndAnd).is_some() {
            let rhs = self.comparison();
            lhs = binary(BinaryOp::And, lhs, rhs);
        }
        lhs
    }

    fn comparison(&mut self) -> Expr {
        let lhs = self.additive();
        let Some(op) = comparison_operator(self.peek().kind) else {
            return lhs;
        };
        self.advance();
        let rhs = self.additive();
        let mut expr = binary(op, lhs, rhs);
        // Comparisons cannot be chained. Report the chain once and parse
        // the rest of it, so that it does not cause further errors.
        let mut reported = false;
        while comparison_operator(self.peek().kind).is_some() {
            let operator = self.advance();
            if !reported {
                reported = true;
                self.diagnostics
                    .push(Diagnostic::error("parse-chained-comparison").with_span(operator.span));
            }
            let rhs = self.additive();
            expr = Expr {
                span: expr.span.to(rhs.span),
                kind: ExprKind::Error,
            };
        }
        expr
    }

    fn additive(&mut self) -> Expr {
        let mut lhs = self.multiplicative();
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => return lhs,
            };
            self.advance();
            let rhs = self.multiplicative();
            lhs = binary(op, lhs, rhs);
        }
    }

    fn multiplicative(&mut self) -> Expr {
        let mut lhs = self.cast();
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Rem,
                _ => return lhs,
            };
            self.advance();
            let rhs = self.cast();
            lhs = binary(op, lhs, rhs);
        }
    }

    fn cast(&mut self) -> Expr {
        let mut expr = self.unary();
        while self.eat(TokenKind::As).is_some() {
            expr = match self.type_expr() {
                Some(ty) => Expr {
                    span: expr.span.to(ty.span),
                    kind: ExprKind::Cast {
                        operand: Box::new(expr),
                        ty,
                    },
                },
                None => Expr {
                    span: expr.span,
                    kind: ExprKind::Error,
                },
            };
        }
        expr
    }

    fn unary(&mut self) -> Expr {
        let op = match self.peek().kind {
            TokenKind::Minus => UnaryOp::Neg,
            TokenKind::Bang => UnaryOp::Not,
            _ => return self.primary(),
        };
        let operator = self.advance();
        let operand = self.unary();
        Expr {
            span: operator.span.to(operand.span),
            kind: ExprKind::Unary {
                op,
                operand: Box::new(operand),
            },
        }
    }

    fn primary(&mut self) -> Expr {
        let token = self.peek();
        match token.kind {
            TokenKind::Int => {
                self.advance();
                let (digits, suffix) = split_int_literal(self.text(token.span));
                // An unknown suffix has been reported by the lexer.
                let kind = match (suffix.is_empty(), IntType::from_suffix(suffix)) {
                    (false, None) => ExprKind::Error,
                    (_, suffix) => ExprKind::Int(IntLiteral {
                        digits: digits.to_owned(),
                        suffix,
                    }),
                };
                Expr {
                    kind,
                    span: token.span,
                }
            }
            TokenKind::True | TokenKind::False => {
                self.advance();
                Expr {
                    kind: ExprKind::Bool(token.kind == TokenKind::True),
                    span: token.span,
                }
            }
            TokenKind::Ident => {
                self.advance();
                let name = self.text(token.span).to_owned();
                if self.eat(TokenKind::LParen).is_none() {
                    return Expr {
                        kind: ExprKind::Name(name),
                        span: token.span,
                    };
                }
                let mut args = Vec::new();
                if !self.at(TokenKind::RParen) {
                    loop {
                        args.push(self.expr());
                        if self.eat(TokenKind::Comma).is_none() {
                            break;
                        }
                    }
                }
                let end = match self.expect(TokenKind::RParen, ")") {
                    Some(close) => close.span,
                    None => args.last().map_or(token.span, |arg| arg.span),
                };
                Expr {
                    kind: ExprKind::Call {
                        callee: Ident {
                            name,
                            span: token.span,
                        },
                        args,
                    },
                    span: token.span.to(end),
                }
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.expr();
                let end = match self.expect(TokenKind::RParen, ")") {
                    Some(close) => close.span,
                    None => inner.span,
                };
                Expr {
                    kind: ExprKind::Paren(Box::new(inner)),
                    span: token.span.to(end),
                }
            }
            _ => {
                self.error_at_current("parse-expected-expression", "parse-expected-expression-eof");
                Expr {
                    kind: ExprKind::Error,
                    span: Span::empty(token.span.start),
                }
            }
        }
    }
}

/// Adds arguments to the syntax error that has just been reported, if it
/// was not suppressed.
struct ErrorBuilder<'a>(Option<&'a mut Diagnostic>);

impl ErrorBuilder<'_> {
    fn with_arg(self, name: &'static str, value: &str) {
        if let Some(diagnostic) = self.0 {
            diagnostic.args.push((name, value.to_owned()));
        }
    }
}

/// Returns the operator of the assignment a token starts: `None` inside
/// `Some` for `=`, and the operator applied for a compound assignment.
fn assignment_operator(kind: TokenKind) -> Option<Option<BinaryOp>> {
    Some(match kind {
        TokenKind::Assign => None,
        TokenKind::PlusAssign => Some(BinaryOp::Add),
        TokenKind::MinusAssign => Some(BinaryOp::Sub),
        TokenKind::StarAssign => Some(BinaryOp::Mul),
        TokenKind::SlashAssign => Some(BinaryOp::Div),
        TokenKind::PercentAssign => Some(BinaryOp::Rem),
        _ => return None,
    })
}

fn comparison_operator(kind: TokenKind) -> Option<BinaryOp> {
    Some(match kind {
        TokenKind::EqEq => BinaryOp::Eq,
        TokenKind::NotEq => BinaryOp::Ne,
        TokenKind::Lt => BinaryOp::Lt,
        TokenKind::LtEq => BinaryOp::Le,
        TokenKind::Gt => BinaryOp::Gt,
        TokenKind::GtEq => BinaryOp::Ge,
        _ => return None,
    })
}

fn binary(op: BinaryOp, lhs: Expr, rhs: Expr) -> Expr {
    Expr {
        span: lhs.span.to(rhs.span),
        kind: ExprKind::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        },
    }
}

#[cfg(test)]
mod tests;
