//! The C helper functions the generated code calls, and the pieces of C
//! text shared by the generator.

use belc_ast::{BinaryOp, IntType};

use crate::RuntimeMessages;

/// A helper function used by the generated code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Helper {
    /// An arithmetic operation on two integers of a type.
    Arithmetic(BinaryOp, IntType),
    /// The negation of an integer of a signed type.
    Neg(IntType),
    /// A checked conversion from the first type to the second.
    Cast(IntType, IntType),
}

impl Helper {
    /// Returns the name of the function.
    pub(crate) fn name(self) -> String {
        match self {
            Self::Arithmetic(op, ty) => {
                let operation = match op {
                    BinaryOp::Add => "add",
                    BinaryOp::Sub => "sub",
                    BinaryOp::Mul => "mul",
                    BinaryOp::Div => "div",
                    BinaryOp::Rem => "rem",
                    _ => unreachable!("not an arithmetic operator"),
                };
                format!("belc_{operation}_{}", ty.suffix())
            }
            Self::Neg(ty) => format!("belc_neg_{}", ty.suffix()),
            Self::Cast(from, to) => format!("belc_cast_{}_{}", from.suffix(), to.suffix()),
        }
    }

    /// Returns the definition of the function. With `checks`, the function
    /// takes the position of the operation and reports an error when the
    /// operation fails. Without, it wraps around.
    pub(crate) fn definition(self, checks: bool) -> String {
        let name = self.name();
        let (ty, params, body) = match self {
            Self::Arithmetic(op, ty) => (
                ty,
                format!("{0} a, {0} b", c_int_type(ty)),
                if checks {
                    checked_arithmetic(op, ty)
                } else {
                    wrapping_arithmetic(op, ty)
                },
            ),
            Self::Neg(ty) => (
                ty,
                format!("{} a", c_int_type(ty)),
                if checks {
                    format!(
                        "    if (a == {}) belc_fail(at, belc_overflow);\n    return ({})-a;\n",
                        int_literal(ty, ty.min()),
                        c_int_type(ty)
                    )
                } else {
                    format!(
                        "    return ({})(0 - ({})a);\n",
                        c_int_type(ty),
                        wide_unsigned(ty)
                    )
                },
            ),
            Self::Cast(from, to) => {
                let mut conditions = Vec::new();
                if from.min() < to.min() {
                    conditions.push(format!("a < {}", int_literal(from, to.min())));
                }
                if from.max() > to.max() {
                    conditions.push(format!("a > {}", int_literal(from, to.max())));
                }
                (
                    to,
                    format!("{} a", c_int_type(from)),
                    format!(
                        "    if ({}) belc_fail(at, belc_conversion);\n    return ({})a;\n",
                        conditions.join(" || "),
                        c_int_type(to)
                    ),
                )
            }
        };
        let position = if checks { ", const char *at" } else { "" };
        format!(
            "static inline {} {name}({params}{position}) {{\n{body}}}\n",
            c_int_type(ty)
        )
    }
}

fn checked_arithmetic(op: BinaryOp, ty: IntType) -> String {
    let c_type = c_int_type(ty);
    let checked = |function: &str| {
        format!(
            "    {c_type} result;\n    if ({function}(&result, a, b)) belc_fail(at, belc_overflow);\n    \
             return result;\n"
        )
    };
    match op {
        BinaryOp::Add => checked("ckd_add"),
        BinaryOp::Sub => checked("ckd_sub"),
        BinaryOp::Mul => checked("ckd_mul"),
        BinaryOp::Div | BinaryOp::Rem => {
            let mut body = String::from("    if (b == 0) belc_fail(at, belc_division_by_zero);\n");
            if ty.is_signed() {
                body.push_str(&format!(
                    "    if (a == {} && b == -1) belc_fail(at, belc_overflow);\n",
                    int_literal(ty, ty.min())
                ));
            }
            let operator = if op == BinaryOp::Div { "/" } else { "%" };
            body.push_str(&format!("    return ({c_type})(a {operator} b);\n"));
            body
        }
        _ => unreachable!("not an arithmetic operator"),
    }
}

fn wrapping_arithmetic(op: BinaryOp, ty: IntType) -> String {
    let c_type = c_int_type(ty);
    let wide = wide_unsigned(ty);
    // Unsigned arithmetic wraps around in C, and converting the result back
    // keeps its low bits.
    let wrapping =
        |operator: &str| format!("    return ({c_type})(({wide})a {operator} ({wide})b);\n");
    match (op, ty.is_signed()) {
        (BinaryOp::Add, _) => wrapping("+"),
        (BinaryOp::Sub, _) => wrapping("-"),
        (BinaryOp::Mul, _) => wrapping("*"),
        // Dividing the smallest value by -1 is the only division that
        // overflows.
        (BinaryOp::Div, true) => {
            format!("    return b == -1 ? ({c_type})(0 - ({wide})a) : ({c_type})(a / b);\n")
        }
        (BinaryOp::Rem, true) => format!("    return b == -1 ? 0 : ({c_type})(a % b);\n"),
        (BinaryOp::Div, false) => format!("    return ({c_type})(a / b);\n"),
        (BinaryOp::Rem, false) => format!("    return ({c_type})(a % b);\n"),
        _ => unreachable!("not an arithmetic operator"),
    }
}

/// Returns the definitions of the messages and of the function that
/// reports an error at run time.
pub(crate) fn failure(messages: &RuntimeMessages) -> String {
    format!(
        "static const char belc_overflow[] = {};\n\
         static const char belc_division_by_zero[] = {};\n\
         static const char belc_conversion[] = {};\n\
         \n\
         [[noreturn]] static void belc_fail(const char *at, const char *message) {{\n    \
         fflush(stdout);\n    \
         fprintf(stderr, \"%s: %s: %s\\n\", at, {}, message);\n    \
         abort();\n\
         }}\n\n",
        c_string(&messages.overflow),
        c_string(&messages.division_by_zero),
        c_string(&messages.conversion),
        c_string(&messages.error_label),
    )
}

/// Returns the C type of an integer type.
pub(crate) fn c_int_type(ty: IntType) -> &'static str {
    match ty {
        IntType::I8 => "int8_t",
        IntType::I16 => "int16_t",
        IntType::I32 => "int32_t",
        IntType::I64 => "int64_t",
        IntType::U8 => "uint8_t",
        IntType::U16 => "uint16_t",
        IntType::U32 => "uint32_t",
        IntType::U64 => "uint64_t",
    }
}

/// Returns an unsigned C type that is at least as wide as `ty` and that the
/// integer promotions of C leave alone.
fn wide_unsigned(ty: IntType) -> &'static str {
    if ty.bits() == 64 {
        "uint64_t"
    } else {
        "uint32_t"
    }
}

/// Returns the `printf` macro for the format of an integer type.
pub(crate) fn print_format(ty: IntType) -> String {
    let conversion = if ty.is_signed() { 'd' } else { 'u' };
    format!("PRI{conversion}{}", ty.bits())
}

/// Returns the C constant for the value `value` of the type `ty`.
pub(crate) fn int_literal(ty: IntType, value: i128) -> String {
    let sign = if ty.is_signed() { "" } else { "U" };
    let bits = ty.bits();
    if ty.is_signed() && value == ty.min() {
        // The magnitude of the smallest value is not a valid constant of a
        // signed type.
        format!("INT{bits}_MIN")
    } else if value < 0 {
        format!("-INT{bits}_C({})", -value)
    } else {
        format!("{sign}INT{bits}_C({value})")
    }
}

/// Returns `text` as a C string literal.
pub(crate) fn c_string(text: &str) -> String {
    let mut literal = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => literal.push_str("\\\""),
            '\\' => literal.push_str("\\\\"),
            '\n' => literal.push_str("\\n"),
            // Three octal digits, so that a following digit is not taken as
            // part of the escape sequence.
            c if c.is_ascii_control() => literal.push_str(&format!("\\{:03o}", c as u32)),
            c => literal.push(c),
        }
    }
    literal.push('"');
    literal
}
