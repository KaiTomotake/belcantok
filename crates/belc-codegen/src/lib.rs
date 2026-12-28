//! C code generation for the Belcantok language.
//!
//! [`generate`] translates a checked program into a C23 translation unit
//! that prints the value of the program.

use belc_ast::{Expr, ExprKind, UnaryOp};

/// The magnitude of the smallest 64-bit signed integer.
const MIN_MAGNITUDE: u64 = i64::MIN.unsigned_abs();

/// Generates the C source of a program consisting of `expr`.
///
/// The generated expression keeps the structure of `expr`, including its
/// parentheses.
///
/// # Panics
///
/// Panics if `expr` contains a part that could not be parsed or a literal
/// that is out of range. Only programs for which parsing and semantic
/// analysis reported no error may be passed to this function.
pub fn generate(expr: &Expr) -> String {
    let mut code = String::from(
        "#include <inttypes.h>\n\
         #include <stdint.h>\n\
         #include <stdio.h>\n\
         \n\
         int main(void) {\n    printf(\"%\" PRId64 \"\\n\", ",
    );
    write_expr(expr, &mut code);
    code.push_str(");\n    return 0;\n}\n");
    code
}

fn write_expr(expr: &Expr, code: &mut String) {
    match &expr.kind {
        ExprKind::Int(literal) => {
            code.push_str(&format!("INT64_C({})", magnitude(&literal.digits)));
        }
        ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } => match &operand.kind {
            // The magnitude of the smallest integer is not a valid `int64_t`
            // constant, so the negated literal is written as `INT64_MIN`.
            ExprKind::Int(literal) if magnitude(&literal.digits) == MIN_MAGNITUDE => {
                code.push_str("INT64_MIN");
            }
            // A space keeps two minus signs from forming the `--` operator.
            ExprKind::Unary { .. } => {
                code.push_str("- ");
                write_expr(operand, code);
            }
            _ => {
                code.push('-');
                write_expr(operand, code);
            }
        },
        ExprKind::Binary { op, lhs, rhs } => {
            write_expr(lhs, code);
            code.push_str(&format!(" {} ", op.symbol()));
            write_expr(rhs, code);
        }
        ExprKind::Paren(inner) => {
            code.push('(');
            write_expr(inner, code);
            code.push(')');
        }
        ExprKind::Error => panic!("cannot generate code for a program with syntax errors"),
    }
}

fn magnitude(digits: &str) -> u64 {
    digits
        .parse()
        .expect("cannot generate code for an integer literal that is out of range")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_expr(source: &str) -> String {
        let parsed = belc_parser::parse(source);
        assert_eq!(parsed.diagnostics, []);
        let code = generate(&parsed.expr);
        let start = code.find("\\n\", ").unwrap() + 5;
        let end = code.find(");\n").unwrap();
        code[start..end].to_owned()
    }

    #[test]
    fn generates_a_complete_program() {
        let parsed = belc_parser::parse("1 + 2 * 3");
        let expected = "\
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    printf(\"%\" PRId64 \"\\n\", INT64_C(1) + INT64_C(2) * INT64_C(3));
    return 0;
}
";
        assert_eq!(generate(&parsed.expr), expected);
    }

    #[test]
    fn keeps_the_structure_of_the_expression() {
        assert_eq!(
            generate_expr("(1 - 2) / -3 % 4"),
            "(INT64_C(1) - INT64_C(2)) / -INT64_C(3) % INT64_C(4)"
        );
        assert_eq!(generate_expr("((7))"), "((INT64_C(7)))");
    }

    #[test]
    fn separates_repeated_minus_signs() {
        assert_eq!(generate_expr("--5"), "- -INT64_C(5)");
        assert_eq!(generate_expr("1 - -5"), "INT64_C(1) - -INT64_C(5)");
        assert_eq!(generate_expr("-(-5)"), "-(-INT64_C(5))");
    }

    #[test]
    fn writes_the_smallest_integer_as_a_macro() {
        assert_eq!(generate_expr("-9223372036854775808"), "INT64_MIN");
        assert_eq!(
            generate_expr("- -9223372036854775807"),
            "- -INT64_C(9223372036854775807)"
        );
    }
}
