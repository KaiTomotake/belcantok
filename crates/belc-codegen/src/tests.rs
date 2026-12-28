use belc_ast::IntType;

use super::*;

/// Generates C for `source` with or without run-time checks.
fn generate_with(source: &str, checks: bool) -> String {
    let parsed = belc_parser::parse(source);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let checked = belc_sema::check(&parsed.program);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    let options = Options {
        checks,
        source_name: "main.belc",
        source_text: source,
        messages: &RuntimeMessages {
            error_label: "error".to_owned(),
            overflow: "integer overflow".to_owned(),
            division_by_zero: "division by zero".to_owned(),
            conversion: "bad \"conversion\"".to_owned(),
        },
    };
    generate(&checked.program.unwrap(), &options)
}

/// Generates the C of a debug build for `source`.
fn debug(source: &str) -> String {
    generate_with(source, true)
}

/// Generates the C of a release build for `source`.
fn release(source: &str) -> String {
    generate_with(source, false)
}

#[test]
fn keeps_the_structure_of_expressions() {
    let code = release("fn main() { print (1 - 2) * -3; }");
    assert!(
        code.contains("belc_mul_i32(belc_sub_i32(INT32_C(1), INT32_C(2)), -INT32_C(3))"),
        "{code}"
    );
}

#[test]
fn passes_source_positions_only_with_checks() {
    let source = "fn main() {\n    let a = 1;\n    print a + 1;\n}";
    assert!(debug(source).contains("belc_add_i32(v_a_0, INT32_C(1), \"main.belc:3:11\")"));
    let code = release(source);
    assert!(code.contains("belc_add_i32(v_a_0, INT32_C(1))"), "{code}");
    assert!(!code.contains("main.belc"), "{code}");
    assert!(!code.contains("belc_fail"), "{code}");
    assert!(!code.contains("abort"), "{code}");
}

#[test]
fn defines_each_helper_once() {
    let code = debug("fn main() { let a = 1; print a + a + a; print a as int8 as int; }");
    for definition in [
        "static inline int32_t belc_add_i32(",
        "static inline int8_t belc_cast_i32_i8(",
        "static void belc_fail(",
    ] {
        assert_eq!(code.matches(definition).count(), 1, "{definition}\n{code}");
    }
    assert!(!code.contains("belc_sub_i32"), "{code}");
}

#[test]
fn embeds_the_run_time_messages_as_c_strings() {
    let code = debug("fn main() { let a = 300; print a as uint8; }");
    assert!(code.contains(r#""bad \"conversion\"""#), "{code}");
}

#[test]
fn keeps_names_apart_from_c_names() {
    let code = release(
        "fn printf(double: int) -> int { let double = double; return double; }
         fn main() { print printf(1); }",
    );
    assert!(
        code.contains("static int32_t f_printf(int32_t v_double_0)"),
        "{code}"
    );
    assert!(code.contains("int32_t v_double_1 = v_double_0;"), "{code}");
    assert!(code.contains("int main(void)"), "{code}");
    assert!(code.contains("f_main()"), "{code}");
}

#[test]
fn spills_operands_to_keep_the_evaluation_order() {
    let source = "fn f() -> int { return 1; } fn main() { print f() + f(); print f() + 1; }";
    let code = release(source);
    assert!(code.contains("const int32_t tmp0 = f_f();"), "{code}");
    assert!(code.contains("belc_add_i32(tmp0, f_f())"), "{code}");
    assert!(code.contains("belc_add_i32(f_f(), INT32_C(1))"), "{code}");
}

#[test]
fn names_helpers_after_their_operation_and_types() {
    assert_eq!(
        Helper::Arithmetic(BinaryOp::Rem, IntType::U64).name(),
        "belc_rem_u64"
    );
    assert_eq!(Helper::Neg(IntType::I8).name(), "belc_neg_i8");
    assert_eq!(
        Helper::Cast(IntType::U8, IntType::I16).name(),
        "belc_cast_u8_i16"
    );
}

#[test]
fn writes_the_smallest_values_without_overflowing_literals() {
    let code = release("fn main() { print -9223372036854775808i64; print -128i8; }");
    assert!(!code.contains("9223372036854775808)"), "{code}");
}
