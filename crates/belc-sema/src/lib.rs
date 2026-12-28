//! Semantic analysis for the Belcantok language.
//!
//! Every expression is currently a constant, so [`check`] evaluates the whole
//! program at compile time and reports integer literals that are out of
//! range, arithmetic overflow and division by zero.

use belc_ast::{BinaryOp, Expr, ExprKind, UnaryOp};
use belc_diag::Diagnostic;

/// The magnitude of the smallest 64-bit signed integer.
const MIN_MAGNITUDE: u64 = i64::MIN.unsigned_abs();

/// Checks `expr` and returns the errors found.
///
/// Parts of the expression that could not be parsed are skipped, so that the
/// remaining parts are still checked.
pub fn check(expr: &Expr) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    evaluate(expr, &mut diagnostics);
    diagnostics
}

/// Evaluates `expr`, or returns `None` if it has no value because of an
/// error, which is reported unless it is a syntax error.
fn evaluate(expr: &Expr, diagnostics: &mut Vec<Diagnostic>) -> Option<i64> {
    match &expr.kind {
        ExprKind::Int(literal) => {
            let value = literal
                .magnitude()
                .and_then(|magnitude| i64::try_from(magnitude).ok());
            if value.is_none() {
                diagnostics.push(literal_out_of_range(&literal.digits, expr));
            }
            value
        }
        ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } => {
            // A literal directly preceded by a minus sign is checked together
            // with its sign, so that the smallest integer can be written.
            if let ExprKind::Int(literal) = &operand.kind {
                let value = literal
                    .magnitude()
                    .filter(|magnitude| *magnitude <= MIN_MAGNITUDE)
                    .map(|magnitude| 0_i64.wrapping_sub_unsigned(magnitude));
                if value.is_none() {
                    diagnostics.push(literal_out_of_range(&format!("-{}", literal.digits), expr));
                }
                return value;
            }
            let value = evaluate(operand, diagnostics)?.checked_neg();
            if value.is_none() {
                diagnostics.push(overflow(UnaryOp::Neg.symbol(), expr));
            }
            value
        }
        ExprKind::Binary { op, lhs, rhs } => {
            let lhs = evaluate(lhs, diagnostics);
            let rhs = evaluate(rhs, diagnostics);
            let (lhs, rhs) = (lhs?, rhs?);
            if matches!(op, BinaryOp::Div | BinaryOp::Rem) && rhs == 0 {
                diagnostics.push(Diagnostic::error("sema-division-by-zero").with_span(expr.span));
                return None;
            }
            let value = match op {
                BinaryOp::Add => lhs.checked_add(rhs),
                BinaryOp::Sub => lhs.checked_sub(rhs),
                BinaryOp::Mul => lhs.checked_mul(rhs),
                BinaryOp::Div => lhs.checked_div(rhs),
                BinaryOp::Rem => lhs.checked_rem(rhs),
            };
            if value.is_none() {
                diagnostics.push(overflow(op.symbol(), expr));
            }
            value
        }
        ExprKind::Paren(inner) => evaluate(inner, diagnostics),
        ExprKind::Error => None,
    }
}

fn literal_out_of_range(literal: &str, expr: &Expr) -> Diagnostic {
    Diagnostic::error("sema-literal-out-of-range")
        .with_arg("literal", literal)
        .with_span(expr.span)
}

fn overflow(op: &str, expr: &Expr) -> Diagnostic {
    Diagnostic::error("sema-overflow")
        .with_arg("op", op)
        .with_span(expr.span)
}

#[cfg(test)]
mod tests {
    use belc_diag::Span;

    use super::*;

    fn errors(source: &str) -> Vec<(&'static str, Span)> {
        let parsed = belc_parser::parse(source);
        assert_eq!(parsed.diagnostics, []);
        check(&parsed.expr)
            .into_iter()
            .map(|diagnostic| (diagnostic.id, diagnostic.span.unwrap()))
            .collect()
    }

    #[test]
    fn accepts_valid_programs() {
        assert_eq!(errors("1 + 2 * 3"), []);
        assert_eq!(errors("-(7 % 3) / 2 - 10"), []);
    }

    #[test]
    fn accepts_the_extreme_values() {
        assert_eq!(errors("9223372036854775807"), []);
        assert_eq!(errors("-9223372036854775808"), []);
        assert_eq!(errors("- 9223372036854775808"), []);
        assert_eq!(errors("-9223372036854775807 - 1"), []);
    }

    #[test]
    fn rejects_literals_out_of_range() {
        assert_eq!(
            errors("9223372036854775808"),
            [("sema-literal-out-of-range", Span::new(0, 19))]
        );
        assert_eq!(
            errors("-9223372036854775809"),
            [("sema-literal-out-of-range", Span::new(0, 20))]
        );
        assert_eq!(
            errors("99999999999999999999999999"),
            [("sema-literal-out-of-range", Span::new(0, 26))]
        );
    }

    #[test]
    fn rejects_the_smallest_integer_in_parentheses() {
        assert_eq!(
            errors("-(9223372036854775808)"),
            [("sema-literal-out-of-range", Span::new(2, 21))]
        );
    }

    #[test]
    fn rejects_overflow() {
        assert_eq!(
            errors("9223372036854775807 + 1"),
            [("sema-overflow", Span::new(0, 23))]
        );
        assert_eq!(
            errors("-9223372036854775808 - 1"),
            [("sema-overflow", Span::new(0, 24))]
        );
        assert_eq!(
            errors("4294967296 * 4294967296"),
            [("sema-overflow", Span::new(0, 23))]
        );
        assert_eq!(
            errors("--9223372036854775808"),
            [("sema-overflow", Span::new(0, 21))]
        );
    }

    #[test]
    fn rejects_the_smallest_integer_divided_by_minus_one() {
        assert_eq!(
            errors("-9223372036854775808 / -1"),
            [("sema-overflow", Span::new(0, 25))]
        );
        assert_eq!(
            errors("-9223372036854775808 % -1"),
            [("sema-overflow", Span::new(0, 25))]
        );
    }

    #[test]
    fn rejects_division_by_zero() {
        assert_eq!(
            errors("1 / 0"),
            [("sema-division-by-zero", Span::new(0, 5))]
        );
        assert_eq!(
            errors("1 % (2 - 2)"),
            [("sema-division-by-zero", Span::new(0, 11))]
        );
    }

    #[test]
    fn reports_several_errors() {
        assert_eq!(
            errors("1 / 0 + 9223372036854775807 * 2"),
            [
                ("sema-division-by-zero", Span::new(0, 5)),
                ("sema-overflow", Span::new(8, 31)),
            ]
        );
    }

    #[test]
    fn skips_parts_that_could_not_be_parsed() {
        let parsed = belc_parser::parse("(1 / 0) + ");
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(check(&parsed.expr).len(), 1);
    }

    #[test]
    fn names_the_literal_and_the_operator() {
        let parsed = belc_parser::parse("-9223372036854775809 + (1 - -9223372036854775808)");
        let diagnostics = check(&parsed.expr);
        assert_eq!(
            diagnostics[0].args,
            [("literal", "-9223372036854775809".to_owned())]
        );
        assert_eq!(diagnostics[1].args, [("op", "-".to_owned())]);
    }
}
