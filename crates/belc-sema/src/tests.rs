use belc_ast::hir;
use belc_diag::Span;

use super::*;

fn check_source(source: &str) -> CheckOutput {
    let parsed = belc_parser::parse(source);
    assert_eq!(parsed.diagnostics, []);
    check(&parsed.program)
}

fn errors(source: &str) -> Vec<(&'static str, Span)> {
    check_source(source)
        .diagnostics
        .into_iter()
        .map(|diagnostic| (diagnostic.id, diagnostic.span.unwrap()))
        .collect()
}

const PREFIX: &str = "fn main() { ";

/// Returns the errors of the statements `source` placed in `main`, with
/// spans relative to `source`.
fn stmt_errors(source: &str) -> Vec<(&'static str, Span)> {
    errors(&format!("{PREFIX}{source} }}"))
        .into_iter()
        .map(|(id, span)| {
            (
                id,
                Span::new(span.start - PREFIX.len(), span.end - PREFIX.len()),
            )
        })
        .collect()
}

/// Returns the errors of printing the expression `source`, with spans
/// relative to `source`.
fn expr_errors(source: &str) -> Vec<(&'static str, Span)> {
    stmt_errors(&format!("print {source};"))
        .into_iter()
        .map(|(id, span)| (id, Span::new(span.start - 6, span.end - 6)))
        .collect()
}

fn args(source: &str) -> Vec<(&'static str, String)> {
    check_source(source).diagnostics.remove(0).args
}

#[test]
fn accepts_valid_programs() {
    let source = "
        type Meters = int64;
        type Distance = Meters;
        fn main() -> int {
            let total: Distance = 0i64;
            for i in 0..10 {
                if is_even(i) { continue; }
                total += square(i as int64);
            }
            let n = 3;
            while n > 0 { n -= 1; if n == 1 { break; } }
            print total;
            print !(total > 100i64) || false;
            report(total);
            return 0;
        }
        fn square(x: Meters) -> Meters { return x * x; }
        fn is_even(n: int) -> bool {
            if n % 2 == 0 { return true; } elif n < 0 { return false; } else { return false; }
        }
        fn report(value: int64) { print value; return; }
    ";
    let output = check_source(source);
    assert_eq!(output.diagnostics, []);
    let program = output.program.unwrap();
    assert_eq!(program.functions.len(), 4);
    assert_eq!(program.main, hir::FunctionId(0));
    assert_eq!(
        program.functions[1].return_type,
        Some(Type::Int(IntType::I64))
    );
}

#[test]
fn produces_no_program_when_an_error_is_found() {
    assert_eq!(check_source("fn main() { print x; }").program, None);
}

#[test]
fn replaces_elif_and_compound_assignment() {
    let program = check_source("fn main() { let x = 1; if x == 1 { } elif x == 2 { x += 3; } }")
        .program
        .unwrap();
    let hir::Stmt::If { else_body, .. } = &program.functions[0].body[1] else {
        panic!("expected an if statement");
    };
    let [hir::Stmt::If { then_body, .. }] = else_body.as_slice() else {
        panic!("expected a nested if statement");
    };
    let [hir::Stmt::Assign { value, .. }] = then_body.as_slice() else {
        panic!("expected an assignment");
    };
    assert!(matches!(
        value.kind,
        hir::ExprKind::Binary {
            op: belc_ast::BinaryOp::Add,
            ..
        }
    ));
}

#[test]
fn requires_a_main_function() {
    assert_eq!(errors(""), [("sema-missing-main", Span::empty(0))]);
    assert_eq!(
        errors("fn f() { }"),
        [("sema-missing-main", Span::empty(10))]
    );
    assert_eq!(
        errors("fn main(x: int) { }"),
        [("sema-main-parameters", Span::new(3, 7))]
    );
    assert_eq!(
        errors("fn main() -> int64 { return 0i64; }"),
        [("sema-main-return-type", Span::new(13, 18))]
    );
    assert_eq!(errors("fn main() -> int { return 0; }"), []);
    assert_eq!(
        errors("type Code = int32; fn main() -> Code { return 0; }"),
        []
    );
}

#[test]
fn accepts_the_extreme_values_of_every_type() {
    assert_eq!(
        stmt_errors(
            "print 127i8; print -128i8; print 32767i16; print -32768i16; print 2147483647; \
             print -2147483648; print 9223372036854775807i64; print -9223372036854775808i64; \
             print 255u8; print 65535u16; print 4294967295u32; print 18446744073709551615u64; \
             print 0u8; print - 128i8;"
        ),
        []
    );
}

#[test]
fn rejects_literals_out_of_range() {
    assert_eq!(
        expr_errors("128i8"),
        [("sema-literal-out-of-range", Span::new(0, 5))]
    );
    assert_eq!(
        expr_errors("-129i8"),
        [("sema-literal-out-of-range", Span::new(0, 6))]
    );
    assert_eq!(
        expr_errors("2147483648"),
        [("sema-literal-out-of-range", Span::new(0, 10))]
    );
    assert_eq!(
        expr_errors("256u8"),
        [("sema-literal-out-of-range", Span::new(0, 5))]
    );
    assert_eq!(
        expr_errors("18446744073709551616u64"),
        [("sema-literal-out-of-range", Span::new(0, 23))]
    );
    assert_eq!(
        expr_errors("99999999999999999999999999"),
        [("sema-literal-out-of-range", Span::new(0, 26))]
    );
    assert_eq!(
        args("fn main() { print -129i8; }"),
        [
            ("literal", "-129i8".to_owned()),
            ("type", "int8".to_owned())
        ]
    );
}

#[test]
fn rejects_the_smallest_integer_in_parentheses() {
    assert_eq!(
        expr_errors("-(2147483648)"),
        [("sema-literal-out-of-range", Span::new(2, 12))]
    );
}

#[test]
fn rejects_negated_unsigned_integers() {
    assert_eq!(
        expr_errors("-1u8"),
        [("sema-negative-unsigned", Span::new(0, 4))]
    );
    assert_eq!(
        stmt_errors("let a: uint = 1u32; print -a;"),
        [("sema-negative-unsigned", Span::new(26, 28))]
    );
}

#[test]
fn rejects_overflow_in_constant_expressions() {
    assert_eq!(
        expr_errors("2147483647 + 1"),
        [("sema-overflow", Span::new(0, 14))]
    );
    assert_eq!(
        expr_errors("-2147483648 - 1"),
        [("sema-overflow", Span::new(0, 15))]
    );
    assert_eq!(
        expr_errors("100i8 * 2i8"),
        [("sema-overflow", Span::new(0, 11))]
    );
    assert_eq!(
        expr_errors("0u8 - 1u8"),
        [("sema-overflow", Span::new(0, 9))]
    );
    assert_eq!(
        expr_errors("--2147483648"),
        [("sema-overflow", Span::new(0, 12))]
    );
    assert_eq!(
        expr_errors("-128i8 / -1i8"),
        [("sema-overflow", Span::new(0, 13))]
    );
    assert_eq!(
        expr_errors("-128i8 % -1i8"),
        [("sema-overflow", Span::new(0, 13))]
    );
    assert_eq!(
        args("fn main() { print 100i8 * 2i8; }"),
        [("op", "*".to_owned()), ("type", "int8".to_owned())]
    );
}

#[test]
fn rejects_division_by_zero_in_constant_expressions() {
    assert_eq!(
        expr_errors("1 / 0"),
        [("sema-division-by-zero", Span::new(0, 5))]
    );
    assert_eq!(
        expr_errors("1 % (2 - 2)"),
        [("sema-division-by-zero", Span::new(0, 11))]
    );
    assert_eq!(
        expr_errors("false && 1 / 0 == 1"),
        [("sema-division-by-zero", Span::new(9, 14))]
    );
}

#[test]
fn does_not_evaluate_expressions_with_variables() {
    assert_eq!(
        stmt_errors("let a = 2147483647; print a + 1; print 1 / (a - a);"),
        []
    );
}

#[test]
fn rejects_constant_conversions_out_of_range() {
    assert_eq!(
        expr_errors("300 as uint8"),
        [("sema-conversion-out-of-range", Span::new(0, 12))]
    );
    assert_eq!(
        expr_errors("-1 as uint64"),
        [("sema-conversion-out-of-range", Span::new(0, 12))]
    );
    assert_eq!(
        expr_errors("(200 + 55) as uint8 as int8"),
        [("sema-conversion-out-of-range", Span::new(0, 27))]
    );
    assert_eq!(
        expr_errors("255 as uint8 as int64 + (true as int64) + (0 as bool as int64)"),
        []
    );
    assert_eq!(expr_errors("true as bool"), []);
}

#[test]
fn rejects_operands_of_different_types() {
    assert_eq!(
        stmt_errors("let a = 1i8; let b = 2i64; print a + b;"),
        [("sema-operand-mismatch", Span::new(33, 38))]
    );
    assert_eq!(
        stmt_errors("let n = 5i64; print n == 5;"),
        [("sema-operand-mismatch", Span::new(20, 26))]
    );
    assert_eq!(
        expr_errors("1 == true"),
        [("sema-operand-mismatch", Span::new(0, 9))]
    );
    assert_eq!(
        args("fn main() { print 1u8 < 2; }"),
        [
            ("op", "<".to_owned()),
            ("lhs", "uint8".to_owned()),
            ("rhs", "int".to_owned())
        ]
    );
}

#[test]
fn rejects_operands_of_the_wrong_kind() {
    assert_eq!(
        expr_errors("true + 1"),
        [("sema-invalid-operand", Span::new(0, 4))]
    );
    assert_eq!(
        expr_errors("true < false"),
        [
            ("sema-invalid-operand", Span::new(0, 4)),
            ("sema-invalid-operand", Span::new(7, 12)),
        ]
    );
    assert_eq!(
        expr_errors("1 && true"),
        [("sema-invalid-operand", Span::new(0, 1))]
    );
    assert_eq!(
        expr_errors("!1"),
        [("sema-invalid-operand", Span::new(1, 2))]
    );
    assert_eq!(
        expr_errors("-true"),
        [("sema-invalid-operand", Span::new(1, 5))]
    );
    assert_eq!(expr_errors("(true == false) != true"), []);
}

#[test]
fn checks_declarations_and_assignments() {
    assert_eq!(
        stmt_errors("let x: int64 = 1;"),
        [("sema-type-mismatch", Span::new(15, 16))]
    );
    assert_eq!(
        stmt_errors("let x = 1; x = true;"),
        [("sema-type-mismatch", Span::new(15, 19))]
    );
    assert_eq!(
        stmt_errors("let x = true; x += 1;"),
        [("sema-invalid-operand", Span::new(14, 15))]
    );
    assert_eq!(
        stmt_errors("let x = 1; x += 1i64;"),
        [("sema-operand-mismatch", Span::new(11, 21))]
    );
    assert_eq!(
        stmt_errors("y = 1;"),
        [("sema-undefined-variable", Span::new(0, 1))]
    );
    assert_eq!(
        stmt_errors("let x: Missing = 1;"),
        [("sema-undefined-type", Span::new(7, 14))]
    );
    assert_eq!(
        args("fn main() { let x: bool = 1; }"),
        [("expected", "bool".to_owned()), ("found", "int".to_owned())]
    );
}

#[test]
fn resolves_variables_by_scope() {
    assert_eq!(
        stmt_errors("let x = 1; let x = x == 1; if x { let y = 2; print y; } print x;"),
        []
    );
    assert_eq!(
        stmt_errors("if true { let y = 2; } print y;"),
        [("sema-undefined-variable", Span::new(29, 30))]
    );
    assert_eq!(
        stmt_errors("let x = x;"),
        [("sema-undefined-variable", Span::new(8, 9))]
    );
    assert_eq!(
        stmt_errors("for i in 0..3 { } print i;"),
        [("sema-undefined-variable", Span::new(24, 25))]
    );
    assert_eq!(
        stmt_errors("for i in 0..3 { let i = true; print i; i = false; }"),
        []
    );
}

#[test]
fn checks_conditions() {
    assert_eq!(
        stmt_errors("if 1 { } elif 2u8 { } while 0 { }"),
        [
            ("sema-condition-not-bool", Span::new(3, 4)),
            ("sema-condition-not-bool", Span::new(14, 17)),
            ("sema-condition-not-bool", Span::new(28, 29)),
        ]
    );
}

#[test]
fn checks_ranges() {
    assert_eq!(
        stmt_errors("for i in true..3 { }"),
        [("sema-range-not-integer", Span::new(9, 13))]
    );
    assert_eq!(
        stmt_errors("let n = 3i64; for i in 0..n { }"),
        [("sema-range-mismatch", Span::new(23, 27))]
    );
    assert_eq!(
        stmt_errors("let n = 3i64; for i in 0i64..=n { let j: int64 = i; i = j; }"),
        []
    );
}

#[test]
fn rejects_break_and_continue_outside_loops() {
    assert_eq!(
        stmt_errors(
            "break; if true { continue; } while true { break; } for i in 0..1 { continue; }"
        ),
        [
            ("sema-outside-loop", Span::new(0, 6)),
            ("sema-outside-loop", Span::new(17, 26)),
        ]
    );
}

#[test]
fn checks_calls() {
    let program = |body: &str| {
        format!("fn f(a: int, b: bool) -> int {{ return a; }} fn g() {{ }} fn main() {{ {body} }}")
    };
    let ids = |body: &str| -> Vec<&'static str> {
        errors(&program(body))
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    };
    assert_eq!(ids("print f(1, true); g(); f(1, false);"), [] as [&str; 0]);
    assert_eq!(ids("print f(1);"), ["sema-wrong-argument-count"]);
    assert_eq!(
        ids("print f(true, 1);"),
        ["sema-type-mismatch", "sema-type-mismatch"]
    );
    assert_eq!(ids("print h(1);"), ["sema-undefined-function"]);
    assert_eq!(ids("print g();"), ["sema-void-value"]);
    assert_eq!(ids("let x = g();"), ["sema-void-value"]);
    assert_eq!(ids("print f;"), ["sema-function-as-value"]);
    assert_eq!(ids("let f = 1; print f(1, true);"), ["sema-not-a-function"]);
    assert_eq!(ids("print g() + 1;"), ["sema-void-value"]);
    assert_eq!(
        args(&program("print f(1);")),
        [
            ("name", "f".to_owned()),
            ("expected", "2".to_owned()),
            ("found", "1".to_owned())
        ]
    );
}

#[test]
fn allows_functions_in_any_order_and_recursion() {
    assert_eq!(
        errors(
            "fn main() { print even(4); }
             fn even(n: int) -> bool { if n == 0 { return true; } return odd(n - 1); }
             fn odd(n: int) -> bool { if n == 0 { return false; } return even(n - 1); }"
        ),
        []
    );
}

#[test]
fn checks_return_statements() {
    assert_eq!(
        errors("fn f() -> int { return true; } fn main() { }"),
        [("sema-type-mismatch", Span::new(23, 27))]
    );
    assert_eq!(
        errors("fn f() -> int { return; } fn main() { }"),
        [("sema-return-value-missing", Span::new(16, 23))]
    );
    assert_eq!(
        errors("fn f() { return 1; } fn main() { }"),
        [("sema-return-value-unexpected", Span::new(16, 17))]
    );
}

#[test]
fn requires_a_return_on_every_path() {
    let missing = |body: &str| {
        let source = format!("fn f(c: bool) -> int {{ {body} }} fn main() {{ }}");
        errors(&source) == [("sema-missing-return", Span::new(3, 4))]
    };
    assert!(missing(""));
    assert!(missing("if c { return 1; }"));
    assert!(missing("if c { return 1; } elif c { return 2; }"));
    assert!(missing("if c { return 1; } else { print 2; }"));
    assert!(missing("while true { return 1; }"));
    assert!(missing("for i in 0..3 { return 1; }"));
    assert!(!missing("return 1;"));
    assert!(!missing("if c { return 1; } else { return 2; }"));
    assert!(!missing(
        "if c { return 1; } elif c { return 2; } else { return 3; }"
    ));
    assert!(!missing("if c { return 1; } return 2;"));
    assert!(!missing("return 1; print 2;"));
}

#[test]
fn checks_type_aliases() {
    assert_eq!(
        errors("type A = int; type A = bool; fn main() { }"),
        [("sema-duplicate-type", Span::new(19, 20))]
    );
    assert_eq!(
        errors("type A = B; type B = A; fn main() { }"),
        [("sema-type-cycle", Span::new(21, 22))]
    );
    assert_eq!(
        errors("type A = A; fn main() { }"),
        [("sema-type-cycle", Span::new(9, 10))]
    );
    assert_eq!(
        errors("type A = Missing; fn main() { }"),
        [("sema-undefined-type", Span::new(9, 16))]
    );
    assert_eq!(
        errors("type A = B; type B = uint8; fn main() { let x: A = 1u8; let y: uint8 = x; }"),
        []
    );
}

#[test]
fn keeps_types_apart_from_functions_and_variables() {
    assert_eq!(
        errors("type f = int; fn f(f: f) -> f { return f; } fn main() { print f(1); }"),
        []
    );
}

#[test]
fn rejects_duplicate_definitions() {
    assert_eq!(
        errors("fn f() { } fn f() { } fn main() { }"),
        [("sema-duplicate-function", Span::new(14, 15))]
    );
    assert_eq!(
        errors("fn f(a: int, a: bool) { } fn main() { }"),
        [("sema-duplicate-parameter", Span::new(13, 14))]
    );
}

#[test]
fn assigns_to_parameters() {
    assert_eq!(
        errors("fn f(a: int) -> int { a = a + 1; a *= 2; return a; } fn main() { }"),
        []
    );
}

#[test]
fn reports_several_errors() {
    assert_eq!(
        stmt_errors("print 1 / 0 + 2147483647 * 2; print x; let y: bool = 3;"),
        [
            ("sema-division-by-zero", Span::new(6, 11)),
            ("sema-overflow", Span::new(14, 28)),
            ("sema-undefined-variable", Span::new(36, 37)),
            ("sema-type-mismatch", Span::new(53, 54)),
        ]
    );
}

#[test]
fn reports_an_error_once() {
    assert_eq!(
        stmt_errors("let x = missing; print x + 1; let y: int = x; if x { }"),
        [("sema-undefined-variable", Span::new(8, 15))]
    );
    assert_eq!(
        stmt_errors("let a = 1 / 0 + 1; print a as int64 * 2i64;"),
        [("sema-division-by-zero", Span::new(8, 13))]
    );
}

#[test]
fn skips_parts_that_could_not_be_parsed() {
    let parsed = belc_parser::parse("fn main() { print (1 / 0) + ; }");
    assert_eq!(parsed.diagnostics.len(), 1);
    let output = check(&parsed.program);
    assert_eq!(output.diagnostics.len(), 1);
    assert_eq!(output.diagnostics[0].id, "sema-division-by-zero");
}
