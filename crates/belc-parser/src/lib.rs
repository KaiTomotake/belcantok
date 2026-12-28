//! Syntactic analysis for the Belcantok language.
//!
//! [`parse`] turns a source text into an expression with a hand-written
//! recursive descent parser. The grammar is:
//!
//! ```text
//! program        = additive ;
//! additive       = multiplicative { ( "+" | "-" ) multiplicative } ;
//! multiplicative = unary { ( "*" | "/" | "%" ) unary } ;
//! unary          = "-" unary | primary ;
//! primary        = INT | "(" additive ")" ;
//! ```

use belc_ast::{BinaryOp, Expr, ExprKind, IntLiteral, UnaryOp};
use belc_diag::{Diagnostic, Span};
use belc_lexer::{Token, TokenKind};

/// The result of [`parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOutput {
    /// The expression the source text consists of.
    ///
    /// Parts that could not be parsed are represented by
    /// [`ExprKind::Error`]. There are none when `diagnostics` is empty.
    pub expr: Expr,
    /// The lexical and syntax errors found.
    pub diagnostics: Vec<Diagnostic>,
}

/// Parses `source`, which must consist of exactly one expression.
pub fn parse(source: &str) -> ParseOutput {
    let lexed = belc_lexer::lex(source);
    let mut parser = Parser {
        source,
        tokens: lexed.tokens,
        position: 0,
        diagnostics: lexed.diagnostics,
        last_error_offset: None,
    };
    let expr = parser.additive();
    if parser.peek().kind != TokenKind::Eof {
        parser.error_at_current("parse-unexpected-token", None);
    }
    ParseOutput {
        expr,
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

    fn advance(&mut self) -> Token {
        let token = self.peek();
        if token.kind != TokenKind::Eof {
            self.position += 1;
        }
        token
    }

    /// Reports a syntax error at the current token.
    ///
    /// `eof_id` is used instead of `id` when the current token is the end of
    /// the input. Only one error is reported per token, so that an error does
    /// not cause further errors at the same place.
    fn error_at_current(&mut self, id: &'static str, eof_id: Option<&'static str>) {
        let token = self.peek();
        if self.last_error_offset == Some(token.span.start) {
            return;
        }
        self.last_error_offset = Some(token.span.start);
        let diagnostic = match (token.kind, eof_id) {
            (TokenKind::Eof, Some(eof_id)) => Diagnostic::error(eof_id),
            _ => Diagnostic::error(id)
                .with_arg("found", &self.source[token.span.start..token.span.end]),
        };
        self.diagnostics.push(diagnostic.with_span(token.span));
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
        let mut lhs = self.unary();
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Rem,
                _ => return lhs,
            };
            self.advance();
            let rhs = self.unary();
            lhs = binary(op, lhs, rhs);
        }
    }

    fn unary(&mut self) -> Expr {
        if self.peek().kind != TokenKind::Minus {
            return self.primary();
        }
        let minus = self.advance();
        let operand = self.unary();
        Expr {
            span: minus.span.to(operand.span),
            kind: ExprKind::Unary {
                op: UnaryOp::Neg,
                operand: Box::new(operand),
            },
        }
    }

    fn primary(&mut self) -> Expr {
        let token = self.peek();
        match token.kind {
            TokenKind::Int => {
                self.advance();
                Expr {
                    kind: ExprKind::Int(IntLiteral {
                        digits: self.source[token.span.start..token.span.end].to_owned(),
                    }),
                    span: token.span,
                }
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.additive();
                let end = if self.peek().kind == TokenKind::RParen {
                    self.advance().span
                } else {
                    self.error_at_current(
                        "parse-expected-closing-paren",
                        Some("parse-expected-closing-paren-eof"),
                    );
                    inner.span
                };
                Expr {
                    kind: ExprKind::Paren(Box::new(inner)),
                    span: token.span.to(end),
                }
            }
            _ => {
                self.error_at_current(
                    "parse-expected-expression",
                    Some("parse-expected-expression-eof"),
                );
                Expr {
                    kind: ExprKind::Error,
                    span: Span::empty(token.span.start),
                }
            }
        }
    }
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
mod tests {
    use super::*;

    /// Renders an expression with every operation parenthesized, parentheses
    /// from the source in brackets, and errors as `?`.
    fn show(expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Int(literal) => literal.digits.clone(),
            ExprKind::Unary { op, operand } => format!("({}{})", op.symbol(), show(operand)),
            ExprKind::Binary { op, lhs, rhs } => {
                format!("({} {} {})", show(lhs), op.symbol(), show(rhs))
            }
            ExprKind::Paren(inner) => format!("[{}]", show(inner)),
            ExprKind::Error => "?".to_owned(),
        }
    }

    fn parse_ok(source: &str) -> String {
        let output = parse(source);
        assert_eq!(output.diagnostics, []);
        show(&output.expr)
    }

    fn errors(source: &str) -> Vec<(&'static str, Span)> {
        parse(source)
            .diagnostics
            .into_iter()
            .map(|diagnostic| (diagnostic.id, diagnostic.span.unwrap()))
            .collect()
    }

    #[test]
    fn parses_literals() {
        assert_eq!(parse_ok("42"), "42");
    }

    #[test]
    fn multiplication_binds_tighter_than_addition() {
        assert_eq!(parse_ok("1 + 2 * 3"), "(1 + (2 * 3))");
        assert_eq!(parse_ok("1 * 2 - 3 / 4 % 5"), "((1 * 2) - ((3 / 4) % 5))");
    }

    #[test]
    fn binary_operators_are_left_associative() {
        assert_eq!(parse_ok("1 - 2 - 3"), "((1 - 2) - 3)");
        assert_eq!(parse_ok("8 / 4 / 2"), "((8 / 4) / 2)");
    }

    #[test]
    fn unary_minus_binds_tighter_than_binary_operators() {
        assert_eq!(parse_ok("-2 + 3 * 4"), "((-2) + (3 * 4))");
        assert_eq!(parse_ok("2 * -3"), "(2 * (-3))");
        assert_eq!(parse_ok("1 - -1"), "(1 - (-1))");
    }

    #[test]
    fn unary_minus_can_be_repeated() {
        assert_eq!(parse_ok("--5"), "(-(-5))");
        assert_eq!(parse_ok("- -5"), "(-(-5))");
    }

    #[test]
    fn keeps_parentheses() {
        assert_eq!(parse_ok("(1 + 2) * 3"), "([(1 + 2)] * 3)");
        assert_eq!(parse_ok("-(1)"), "(-[1])");
    }

    #[test]
    fn records_spans() {
        let output = parse(" (1 + 2) * -3 ");
        assert_eq!(output.expr.span, Span::new(1, 13));
        let ExprKind::Binary { lhs, rhs, .. } = output.expr.kind else {
            panic!("expected a binary operation");
        };
        assert_eq!(lhs.span, Span::new(1, 8));
        assert_eq!(rhs.span, Span::new(11, 13));
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(
            errors(""),
            [("parse-expected-expression-eof", Span::empty(0))]
        );
        assert_eq!(
            errors("  \n"),
            [("parse-expected-expression-eof", Span::empty(0))]
        );
    }

    #[test]
    fn rejects_a_missing_operand() {
        assert_eq!(
            errors("1 +"),
            [("parse-expected-expression-eof", Span::empty(3))]
        );
        assert_eq!(
            errors("1 + * 2"),
            [("parse-expected-expression", Span::new(4, 5))]
        );
        assert_eq!(show(&parse("1 + * 2").expr), "(1 + (? * 2))");
    }

    #[test]
    fn rejects_unbalanced_parentheses() {
        assert_eq!(
            errors("(1 + 2"),
            [("parse-expected-closing-paren-eof", Span::empty(6))]
        );
        assert_eq!(
            errors("1 + 2)"),
            [("parse-unexpected-token", Span::new(5, 6))]
        );
        assert_eq!(
            errors("()"),
            [("parse-expected-expression", Span::new(1, 2))]
        );
    }

    #[test]
    fn rejects_a_second_expression() {
        assert_eq!(errors("1 2"), [("parse-unexpected-token", Span::new(2, 3))]);
    }

    #[test]
    fn reports_several_errors() {
        assert_eq!(
            errors("(1 + ) * (2 + 3"),
            [
                ("parse-expected-expression", Span::new(5, 6)),
                ("parse-expected-closing-paren-eof", Span::empty(15)),
            ]
        );
    }

    #[test]
    fn includes_lexical_errors() {
        assert_eq!(errors("1 + $ 2"), [("lex-unknown-token", Span::new(4, 5))]);
        assert_eq!(
            errors("007 +"),
            [
                ("lex-leading-zero", Span::new(0, 3)),
                ("parse-expected-expression-eof", Span::empty(5)),
            ]
        );
    }
}
