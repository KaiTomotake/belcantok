//! Parser tests based on the 0.1.0 language specification (`docs/spec.md`).

use belcparser::{
    UserError,
    ast::{BinaryOp, CompoundAssignOp, Expr, ExprKind, Span, StmtKind, UnaryOp},
    parse,
};
use lalrpop_util::ParseError;

/// Renders an expression as an S-expression, ignoring spans,
/// so that tests can compare the tree shape in one line.
fn sexpr(e: &Expr) -> String {
    match &e.node {
        ExprKind::Int(v) => v.to_string(),
        ExprKind::Float(v) => format!("{v:?}"),
        ExprKind::Bool(v) => v.to_string(),
        ExprKind::Var(name) => name.clone(),
        ExprKind::Unary { op, operand } => {
            let op = match op {
                UnaryOp::Neg => "neg",
                UnaryOp::Not => "!",
            };
            format!("({op} {})", sexpr(operand))
        }
        ExprKind::Binary { op, lhs, rhs } => {
            let op = match op {
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Mul => "*",
                BinaryOp::Div => "/",
                BinaryOp::Rem => "%",
                BinaryOp::Eq => "==",
                BinaryOp::Ne => "!=",
                BinaryOp::Lt => "<",
                BinaryOp::Le => "<=",
                BinaryOp::Gt => ">",
                BinaryOp::Ge => ">=",
                BinaryOp::And => "&&",
                BinaryOp::Or => "||",
            };
            format!("({op} {} {})", sexpr(lhs), sexpr(rhs))
        }
    }
}

/// Parses a source that contains exactly one statement and returns it.
fn stmt(src: &str) -> StmtKind {
    let mut program = parse(src).unwrap_or_else(|e| panic!("{src:?} failed to parse: {e:?}"));
    assert_eq!(program.len(), 1, "{src:?} should contain one statement");
    program.remove(0).node
}

/// Parses `print <src>;` and returns the printed expression as an S-expression.
fn expr(src: &str) -> String {
    match stmt(&format!("print {src};")) {
        StmtKind::Print(e) => sexpr(&e),
        other => panic!("expected a print statement, got {other:?}"),
    }
}

fn assert_ok(src: &str) {
    if let Err(e) = parse(src) {
        panic!("{src:?} should parse, but got {e:?}");
    }
}

fn assert_err(src: &str) {
    if let Ok(program) = parse(src) {
        panic!("{src:?} should not parse, but got {program:?}");
    }
}

fn assert_user_error(src: &str, message: &'static str, start: usize, end: usize) {
    assert_eq!(
        parse(src),
        Err(ParseError::User {
            error: UserError {
                message,
                span: Span { start, end },
            },
        }),
        "{src:?}",
    );
}

mod comments {
    use super::*;

    #[test]
    fn line_comment() {
        assert_ok("print 1; // comment");
        assert_ok("// comment\nprint 1;");
    }

    #[test]
    fn nested_block_comment() {
        assert_ok("/* a /* b */ c */ print 1;");
    }

    #[test]
    fn unterminated_block_comment() {
        // The span starts at the outermost `/*` and ends at the end of the source.
        assert_user_error(
            "/* a /* b */ print 1;",
            "Unterminated block comment.",
            0,
            21,
        );
    }

    #[test]
    fn spans_are_byte_offsets_in_the_original_source() {
        // "あ" is 3 bytes in UTF-8, so the statement starts at byte 10.
        let src = "/* あ */ print 1;";
        let program = parse(src).unwrap();
        assert_eq!(program[0].span, Span { start: 10, end: 18 });
    }
}

mod identifiers {
    use super::*;

    #[test]
    fn bare_underscore_is_not_an_identifier() {
        assert_err("let _ = 1;");
    }

    #[test]
    fn leading_underscore_is_allowed() {
        assert_ok("let _x = 1;");
    }

    #[test]
    fn type_names_are_not_keywords() {
        assert_ok("let int = 1;");
        assert_ok("let float = 1.0;");
        assert_ok("let bool = true;");
    }
}

mod literals {
    use super::*;

    #[test]
    fn integers() {
        assert_eq!(expr("42"), "42");
        assert_eq!(expr("1_000"), "1000");
        assert_eq!(expr("0xff"), "255");
        assert_eq!(expr("0o17"), "15");
        assert_eq!(expr("0b1010"), "10");
    }

    #[test]
    fn floats() {
        assert_eq!(expr("3.14"), "3.14");
        assert_eq!(expr("1.0e10"), "10000000000.0");
        assert_eq!(expr("1e10"), "10000000000.0");
    }

    #[test]
    fn booleans() {
        assert_eq!(expr("true"), "true");
        assert_eq!(expr("false"), "false");
    }

    #[test]
    fn digit_separators() {
        // Examples listed in the specification.
        assert_eq!(expr("0x_ff"), "255");
        assert_eq!(expr("1e_10"), "10000000000.0");
        assert_eq!(expr("1e+_5"), "100000.0");
        assert_eq!(expr("1_.5"), "1.5");
        assert_eq!(expr("1__0"), "10");
        assert_eq!(expr("10_"), "10");
    }

    #[test]
    fn malformed_numbers() {
        assert_err("print 0x_;");
        assert_err("print 1e_;");
        assert_err("print .5;");
        assert_err("print 1.;");
    }

    #[test]
    fn integer_larger_than_u64() {
        // 2^64. The `int` range itself is checked by the type checker.
        assert_user_error("print 18446744073709551616;", "Number too large.", 6, 26);
    }
}

mod operators {
    use super::*;

    #[test]
    fn multiplication_binds_tighter_than_addition() {
        assert_eq!(expr("1 + 2 * 3"), "(+ 1 (* 2 3))");
        assert_eq!(expr("1 * 2 + 3"), "(+ (* 1 2) 3)");
        assert_eq!(expr("1 - 2 % 3"), "(- 1 (% 2 3))");
    }

    #[test]
    fn binary_operators_are_left_associative() {
        assert_eq!(expr("1 - 2 - 3"), "(- (- 1 2) 3)");
        assert_eq!(expr("1 / 2 / 3"), "(/ (/ 1 2) 3)");
        assert_eq!(expr("a && b && c"), "(&& (&& a b) c)");
    }

    #[test]
    fn unary_operators() {
        assert_eq!(expr("- - x"), "(neg (neg x))");
        assert_eq!(expr("!!x"), "(! (! x))");
        assert_eq!(expr("-1 * 2"), "(* (neg 1) 2)");
    }

    #[test]
    fn logical_operators() {
        assert_eq!(expr("a || b && c"), "(|| a (&& b c))");
        assert_eq!(expr("1 < 2 && 3 > 4"), "(&& (< 1 2) (> 3 4))");
    }

    #[test]
    fn comparison_operators() {
        assert_eq!(expr("a == b"), "(== a b)");
        assert_eq!(expr("a != b"), "(!= a b)");
        assert_eq!(expr("a < b"), "(< a b)");
        assert_eq!(expr("a <= b"), "(<= a b)");
        assert_eq!(expr("a > b"), "(> a b)");
        assert_eq!(expr("a >= b"), "(>= a b)");
        assert_eq!(expr("1 + 2 < 3"), "(< (+ 1 2) 3)");
    }

    #[test]
    fn comparisons_cannot_be_chained() {
        assert_err("print a < b < c;");
        assert_err("print a == b == c;");
    }

    #[test]
    fn parenthesized_comparison_is_not_a_chain() {
        assert_eq!(expr("(a < b) == c"), "(== (< a b) c)");
    }

    #[test]
    fn parentheses() {
        assert_eq!(expr("(1 + 2) * 3"), "(* (+ 1 2) 3)");
    }

    #[test]
    fn removed_operators() {
        assert_err("print +1;");
        assert_err("print ~1;");
        assert_err("print 1 & 2;");
        assert_err("print 1 | 2;");
        assert_err("print 1 ^ 2;");
        assert_err("print 1 << 2;");
        assert_err("print 1 >> 2;");
    }
}

mod statements {
    use super::*;

    #[test]
    fn let_with_and_without_type() {
        let StmtKind::Let { target, ty, value } = stmt("let x: int = 1;") else {
            panic!("expected let");
        };
        assert_eq!(target.node, "x");
        assert_eq!(ty.map(|t| t.node).as_deref(), Some("int"));
        assert_eq!(sexpr(&value), "1");

        let StmtKind::Let { ty, .. } = stmt("let x = 1;") else {
            panic!("expected let");
        };
        assert!(ty.is_none());
    }

    #[test]
    fn const_with_and_without_type() {
        let StmtKind::Const { target, ty, value } = stmt("const y: float = 2.0;") else {
            panic!("expected const");
        };
        assert_eq!(target.node, "y");
        assert_eq!(ty.map(|t| t.node).as_deref(), Some("float"));
        assert_eq!(sexpr(&value), "2.0");

        let StmtKind::Const { ty, .. } = stmt("const y = 2.0;") else {
            panic!("expected const");
        };
        assert!(ty.is_none());
    }

    #[test]
    fn declaration_requires_initializer() {
        assert_err("let x: int;");
        assert_err("const x: int;");
    }

    #[test]
    fn assignment() {
        let StmtKind::Assign { target, value } = stmt("x = x + 1;") else {
            panic!("expected assignment");
        };
        assert_eq!(target.node, "x");
        assert_eq!(sexpr(&value), "(+ x 1)");
    }

    #[test]
    fn compound_assignment() {
        for (src, expected) in [
            ("x += 1;", CompoundAssignOp::Add),
            ("x -= 1;", CompoundAssignOp::Sub),
            ("x *= 1;", CompoundAssignOp::Mul),
            ("x /= 1;", CompoundAssignOp::Div),
            ("x %= 1;", CompoundAssignOp::Rem),
        ] {
            let StmtKind::CompoundAssign { op, .. } = stmt(src) else {
                panic!("{src:?} should be a compound assignment");
            };
            assert_eq!(op, expected, "{src:?}");
        }
    }

    #[test]
    fn assignment_is_not_an_expression() {
        assert_err("print x = 1;");
        assert_err("print (x += 1);");
    }

    #[test]
    fn expression_statement() {
        let StmtKind::Expr(e) = stmt("x + 1;") else {
            panic!("expected expression statement");
        };
        assert_eq!(sexpr(&e), "(+ x 1)");
    }

    #[test]
    fn semicolon_is_required() {
        assert_err("print 1");
        assert_err("let x = 1");
    }

    #[test]
    fn multiple_statements() {
        let program = parse("let x = 1; x += 1; print x;").unwrap();
        assert_eq!(program.len(), 3);
    }
}

mod spans {
    use super::*;

    #[test]
    fn let_statement() {
        let src = "let x: int = 1 + 2;";
        let program = parse(src).unwrap();
        let s = &program[0];
        assert_eq!(s.span, Span { start: 0, end: 19 });

        let StmtKind::Let { target, ty, value } = &s.node else {
            panic!("expected let");
        };
        assert_eq!(target.span, Span { start: 4, end: 5 });
        assert_eq!(ty.as_ref().unwrap().span, Span { start: 7, end: 10 });
        assert_eq!(value.span, Span { start: 13, end: 18 });
    }

    #[test]
    fn parenthesized_expression_includes_parentheses() {
        let src = "print (1 + 2) * 3;";
        let StmtKind::Print(e) = &parse(src).unwrap()[0].node else {
            panic!("expected print");
        };
        let ExprKind::Binary { lhs, .. } = &e.node else {
            panic!("expected binary");
        };
        assert_eq!(&src[lhs.span.start..lhs.span.end], "(1 + 2)");
    }
}
