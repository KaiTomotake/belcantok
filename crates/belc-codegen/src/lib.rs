//! C code generation for the Belcantok language.
//!
//! [`generate`] translates a checked program into a C23 translation unit.
//!
//! Expressions keep their structure: nothing is computed at compile time.
//! Arithmetic goes through small helper functions, which either check for
//! overflow and division by zero (debug builds) or wrap around (release
//! builds). Belcantok evaluates operands from left to right, which C does
//! not guarantee, so an operand is stored in a temporary variable whenever
//! the order could otherwise be observed.

mod helpers;

use std::collections::BTreeSet;

use belc_ast::{BinaryOp, IntType, Type, UnaryOp, hir};
use belc_diag::Span;

use crate::helpers::Helper;

/// The texts of the errors a compiled program can report while it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeMessages {
    /// The word that introduces an error, such as `error`.
    pub error_label: String,
    /// The message for an integer overflow.
    pub overflow: String,
    /// The message for a division by zero.
    pub division_by_zero: String,
    /// The message for a conversion of a value that the target type cannot
    /// hold.
    pub conversion: String,
}

/// How to generate the C source of a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options<'a> {
    /// Whether the program checks for overflow, division by zero and
    /// conversions out of range while it runs. Without checks, overflow
    /// and conversions wrap around and division by zero is undefined.
    pub checks: bool,
    /// The name of the source file, shown in errors reported at run time.
    pub source_name: &'a str,
    /// The text of the source file, used to locate errors reported at run
    /// time.
    pub source_text: &'a str,
    /// The texts of the errors reported at run time.
    pub messages: &'a RuntimeMessages,
}

/// Generates the C source of `program`.
pub fn generate(program: &hir::Program, options: &Options<'_>) -> String {
    let mut generator = Generator {
        program,
        options,
        helpers: BTreeSet::new(),
        out: String::new(),
        indent: 0,
        temps: 0,
        function: &program.functions[program.main.0],
    };

    let mut prototypes = String::new();
    let mut definitions = String::new();
    for function in &program.functions {
        generator.function = function;
        generator.temps = 0;
        let signature = generator.signature(function);
        prototypes.push_str(&format!("{signature};\n"));
        generator.line(&format!("{signature} {{"));
        generator.block(&function.body);
        generator.line("}");
        generator.line("");
        definitions.push_str(&std::mem::take(&mut generator.out));
    }

    let main = &program.functions[program.main.0];
    let call = format!("{}()", function_name(main));
    let entry = match main.return_type {
        Some(_) => format!("int main(void) {{\n    return (int){call};\n}}\n"),
        None => format!("int main(void) {{\n    {call};\n    return 0;\n}}\n"),
    };

    let mut code = String::new();
    code.push_str("#include <inttypes.h>\n");
    if options.checks {
        code.push_str("#include <stdckdint.h>\n");
    }
    code.push_str("#include <stdint.h>\n#include <stdio.h>\n");
    if options.checks {
        code.push_str("#include <stdlib.h>\n");
    }
    code.push('\n');
    if options.checks {
        code.push_str(&helpers::failure(options.messages));
    }
    for helper in &generator.helpers {
        code.push_str(&helper.definition(options.checks));
        code.push('\n');
    }
    code.push_str(&prototypes);
    code.push('\n');
    code.push_str(&definitions);
    code.push_str(&entry);
    code
}

/// How tightly the outermost operator of a C expression binds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Prec {
    Or,
    And,
    Equality,
    Relational,
    Unary,
    Primary,
}

/// A C expression.
struct CExpr {
    text: String,
    prec: Prec,
}

impl CExpr {
    fn primary(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            prec: Prec::Primary,
        }
    }

    /// Returns the expression, in parentheses if it binds less tightly than
    /// `min`.
    fn at_least(&self, min: Prec) -> String {
        if self.prec < min {
            format!("({})", self.text)
        } else {
            self.text.clone()
        }
    }

    /// Returns the expression, in parentheses if it does not bind more
    /// tightly than `prec`.
    fn above(&self, prec: Prec) -> String {
        if self.prec <= prec {
            format!("({})", self.text)
        } else {
            self.text.clone()
        }
    }
}

struct Generator<'a> {
    program: &'a hir::Program,
    options: &'a Options<'a>,
    /// The helper functions the generated code calls.
    helpers: BTreeSet<Helper>,
    /// The code generated so far for the current function.
    out: String,
    indent: usize,
    /// The number of temporary variables of the current function.
    temps: usize,
    function: &'a hir::Function,
}

impl<'a> Generator<'a> {
    fn line(&mut self, text: &str) {
        if !text.is_empty() {
            self.out.push_str(&"    ".repeat(self.indent));
            self.out.push_str(text);
        }
        self.out.push('\n');
    }

    /// Runs `generate` one level deeper and returns the statements it
    /// generated instead of adding them to the output.
    fn capture<T>(&mut self, generate: impl FnOnce(&mut Self) -> T) -> (String, T) {
        let outer = std::mem::take(&mut self.out);
        self.indent += 1;
        let result = generate(self);
        self.indent -= 1;
        (std::mem::replace(&mut self.out, outer), result)
    }

    fn signature(&self, function: &hir::Function) -> String {
        let params: Vec<String> = (0..function.param_count)
            .map(|index| {
                format!(
                    "{} {}",
                    c_type(function.locals[index].ty),
                    local_name(function, hir::LocalId(index))
                )
            })
            .collect();
        format!(
            "static {} {}({})",
            function.return_type.map_or("void", c_type),
            function_name(function),
            if params.is_empty() {
                "void".to_owned()
            } else {
                params.join(", ")
            }
        )
    }

    fn local(&self, local: hir::LocalId) -> String {
        local_name(self.function, local)
    }

    /// Returns the position of `span` as a C string literal, for errors
    /// reported at run time.
    fn position(&self, span: Span) -> String {
        let text = self.options.source_text;
        let offset = span.start.min(text.len());
        let line_start = text[..offset].rfind('\n').map_or(0, |index| index + 1);
        let line = text[..line_start].matches('\n').count() + 1;
        let column = text[line_start..offset].chars().count() + 1;
        helpers::c_string(&format!("{}:{line}:{column}", self.options.source_name))
    }

    /// Declares a temporary variable holding `value` and returns its name.
    fn temp(&mut self, ty: Type, value: &CExpr, constant: bool) -> CExpr {
        let name = format!("tmp{}", self.temps);
        self.temps += 1;
        let qualifier = if constant { "const " } else { "" };
        self.line(&format!(
            "{qualifier}{} {name} = {};",
            c_type(ty),
            value.text
        ));
        CExpr::primary(name)
    }

    /// Returns whether evaluating `expr` can do something other than
    /// produce a value: print, stop the program or run forever.
    fn has_effects(&self, expr: &hir::Expr) -> bool {
        match &expr.kind {
            hir::ExprKind::Int(_) | hir::ExprKind::Bool(_) | hir::ExprKind::Local(_) => false,
            hir::ExprKind::Call { .. } => true,
            hir::ExprKind::Unary { op, operand } => {
                (self.options.checks && *op == UnaryOp::Neg) || self.has_effects(operand)
            }
            hir::ExprKind::Binary { op, lhs, rhs } => {
                (self.options.checks && op.is_arithmetic())
                    || self.has_effects(lhs)
                    || self.has_effects(rhs)
            }
            hir::ExprKind::Cast(operand) => {
                (self.options.checks && self.checked_cast(operand, expr).is_some())
                    || self.has_effects(operand)
            }
        }
    }

    /// Returns the types of a conversion between integer types that can
    /// fail.
    fn checked_cast(&self, operand: &hir::Expr, cast: &hir::Expr) -> Option<(IntType, IntType)> {
        match (operand.ty, cast.ty) {
            (Some(Type::Int(from)), Some(Type::Int(to)))
                if from.min() < to.min() || from.max() > to.max() =>
            {
                Some((from, to))
            }
            _ => None,
        }
    }

    /// Generates the operands of an operation or the arguments of a call so
    /// that their effects happen from left to right.
    fn operands(&mut self, operands: &[&hir::Expr]) -> Vec<CExpr> {
        let effects: Vec<bool> = operands
            .iter()
            .map(|operand| self.has_effects(operand))
            .collect();
        let mut generated = Vec::new();
        for (index, operand) in operands.iter().enumerate() {
            let value = self.expr(operand);
            // C does not order the evaluation of operands. When a later
            // operand has an effect too, this one must be finished first.
            let value = if effects[index] && effects[index + 1..].contains(&true) {
                let ty = operand.ty.expect("an operand has a value");
                self.temp(ty, &value, true)
            } else {
                value
            };
            generated.push(value);
        }
        generated
    }

    /// Generates `expr`. Statements that must run before it are added to
    /// the output.
    fn expr(&mut self, expr: &hir::Expr) -> CExpr {
        match &expr.kind {
            hir::ExprKind::Int(value) => {
                let Some(Type::Int(ty)) = expr.ty else {
                    unreachable!("an integer constant has an integer type");
                };
                CExpr::primary(helpers::int_literal(ty, *value))
            }
            hir::ExprKind::Bool(value) => CExpr::primary(value.to_string()),
            hir::ExprKind::Local(local) => CExpr::primary(self.local(*local)),
            hir::ExprKind::Call { function, args } => {
                let args: Vec<&hir::Expr> = args.iter().collect();
                let args: Vec<String> = self
                    .operands(&args)
                    .into_iter()
                    .map(|arg| arg.text)
                    .collect();
                CExpr::primary(format!(
                    "{}({})",
                    function_name(&self.program.functions[function.0]),
                    args.join(", ")
                ))
            }
            hir::ExprKind::Unary { op, operand } => {
                let value = self.expr(operand);
                match (op, operand.ty) {
                    (UnaryOp::Neg, Some(Type::Int(ty))) => {
                        self.helper_call(Helper::Neg(ty), &[value], expr.span)
                    }
                    _ => CExpr {
                        text: format!("!{}", value.at_least(Prec::Unary)),
                        prec: Prec::Unary,
                    },
                }
            }
            hir::ExprKind::Binary {
                op: op @ (BinaryOp::And | BinaryOp::Or),
                lhs,
                rhs,
            } => self.logical(*op, lhs, rhs),
            hir::ExprKind::Binary { op, lhs, rhs } => {
                let operands = self.operands(&[lhs, rhs]);
                if op.is_arithmetic() {
                    let Some(Type::Int(ty)) = expr.ty else {
                        unreachable!("an arithmetic operation has an integer type");
                    };
                    return self.helper_call(Helper::Arithmetic(*op, ty), &operands, expr.span);
                }
                let prec = match op {
                    BinaryOp::Eq | BinaryOp::Ne => Prec::Equality,
                    _ => Prec::Relational,
                };
                CExpr {
                    text: format!(
                        "{} {} {}",
                        operands[0].at_least(prec),
                        op.symbol(),
                        operands[1].above(prec)
                    ),
                    prec,
                }
            }
            hir::ExprKind::Cast(operand) => {
                let value = self.expr(operand);
                let (from, to) = (
                    operand.ty.expect("a converted expression has a value"),
                    expr.ty.expect("a conversion has a type"),
                );
                if from == to {
                    return value;
                }
                if self.options.checks
                    && let Some((from, to)) = self.checked_cast(operand, expr)
                {
                    return self.helper_call(Helper::Cast(from, to), &[value], expr.span);
                }
                match to {
                    Type::Bool => CExpr {
                        text: format!("{} != 0", value.at_least(Prec::Equality)),
                        prec: Prec::Equality,
                    },
                    Type::Int(_) => CExpr {
                        text: format!("({}){}", c_type(to), value.at_least(Prec::Unary)),
                        prec: Prec::Unary,
                    },
                }
            }
        }
    }

    /// Generates a call to a helper function. In debug builds, the helper
    /// also takes the position to report if it fails.
    fn helper_call(&mut self, helper: Helper, args: &[CExpr], span: Span) -> CExpr {
        let mut args: Vec<String> = args.iter().map(|arg| arg.text.clone()).collect();
        if self.options.checks {
            args.push(self.position(span));
        }
        let call = format!("{}({})", helper.name(), args.join(", "));
        self.helpers.insert(helper);
        CExpr::primary(call)
    }

    /// Generates `lhs && rhs` or `lhs || rhs`, which only evaluates `rhs`
    /// when `lhs` does not decide the result.
    fn logical(&mut self, op: BinaryOp, lhs: &hir::Expr, rhs: &hir::Expr) -> CExpr {
        let lhs = self.expr(lhs);
        let (before_rhs, rhs) = self.capture(|generator| generator.expr(rhs));
        if before_rhs.is_empty() {
            let prec = if op == BinaryOp::And {
                Prec::And
            } else {
                Prec::Or
            };
            return CExpr {
                text: format!("{} {} {}", lhs.at_least(prec), op.symbol(), rhs.above(prec)),
                prec,
            };
        }
        // The statements that must run before the right operand may only
        // run when the right operand is evaluated.
        let result = self.temp(Type::Bool, &lhs, false);
        let negation = if op == BinaryOp::And { "" } else { "!" };
        self.line(&format!("if ({negation}{}) {{", result.text));
        self.out.push_str(&before_rhs);
        self.indent += 1;
        self.line(&format!("{} = {};", result.text, rhs.text));
        self.indent -= 1;
        self.line("}");
        result
    }

    fn block(&mut self, stmts: &[hir::Stmt]) {
        self.indent += 1;
        for stmt in stmts {
            self.stmt(stmt);
        }
        self.indent -= 1;
    }

    fn stmt(&mut self, stmt: &hir::Stmt) {
        match stmt {
            hir::Stmt::Let { local, init } => {
                let value = self.expr(init);
                let ty = c_type(self.function.locals[local.0].ty);
                let name = self.local(*local);
                self.line(&format!("{ty} {name} = {};", value.text));
            }
            hir::Stmt::Assign { local, value } => {
                let value = self.expr(value);
                let name = self.local(*local);
                self.line(&format!("{name} = {};", value.text));
            }
            hir::Stmt::Print(value) => {
                let text = self.expr(value);
                let statement = match value.ty.expect("a printed expression has a value") {
                    Type::Int(ty) => format!(
                        "printf(\"%\" {} \"\\n\", {});",
                        helpers::print_format(ty),
                        text.text
                    ),
                    Type::Bool => {
                        format!("puts({} ? \"true\" : \"false\");", text.at_least(Prec::Or))
                    }
                };
                self.line(&statement);
            }
            hir::Stmt::Expr(expr) => {
                let value = self.expr(expr);
                match expr.ty {
                    Some(_) => self.line(&format!("(void){};", value.at_least(Prec::Unary))),
                    None => self.line(&format!("{};", value.text)),
                }
            }
            hir::Stmt::If { .. } => self.if_chain(stmt, "if"),
            hir::Stmt::While { condition, body } => {
                let (before, value) = self.capture(|generator| generator.expr(condition));
                if before.is_empty() {
                    self.line(&format!("while ({}) {{", value.text));
                } else {
                    // The condition needs statements of its own, which must
                    // run again before every iteration.
                    self.line("while (true) {");
                    self.out.push_str(&before);
                    self.indent += 1;
                    self.line(&format!("if (!{}) break;", value.at_least(Prec::Unary)));
                    self.indent -= 1;
                }
                self.block(body);
                self.line("}");
            }
            hir::Stmt::For {
                variable,
                start,
                end,
                inclusive,
                body,
            } => {
                let ty = self.function.locals[variable.0].ty;
                let name = self.local(*variable);
                // The braces limit the loop variable to the loop.
                self.line("{");
                self.indent += 1;
                let start = self.expr(start);
                self.line(&format!("{} {name} = {};", c_type(ty), start.text));
                let end = self.expr(end);
                let end = self.temp(ty, &end, true).text;
                // The loop variable can be assigned in the body, so it is
                // only incremented while it is below the end. This also
                // keeps the increment from overflowing.
                if *inclusive {
                    self.line(&format!("if ({name} <= {end}) {{"));
                    self.indent += 1;
                    self.line("do {");
                    self.block(body);
                    self.line(&format!("}} while ({name} < {end} && (++{name}, true));"));
                    self.indent -= 1;
                    self.line("}");
                } else {
                    self.line(&format!(
                        "for (; {name} < {end}; {name} += {name} < {end}) {{"
                    ));
                    self.block(body);
                    self.line("}");
                }
                self.indent -= 1;
                self.line("}");
            }
            hir::Stmt::Break => self.line("break;"),
            hir::Stmt::Continue => self.line("continue;"),
            hir::Stmt::Return(None) => self.line("return;"),
            hir::Stmt::Return(Some(value)) => {
                let value = self.expr(value);
                self.line(&format!("return {};", value.text));
            }
        }
    }

    /// Generates an `if` statement. `keyword` is `if`, or `} else if` when
    /// the statement continues the chain of the one before.
    fn if_chain(&mut self, stmt: &hir::Stmt, keyword: &str) {
        let hir::Stmt::If {
            condition,
            then_body,
            else_body,
        } = stmt
        else {
            unreachable!("only called for `if` statements");
        };
        let value = self.expr(condition);
        self.line(&format!("{keyword} ({}) {{", value.text));
        self.block(then_body);
        if let [nested @ hir::Stmt::If { condition, .. }] = else_body.as_slice() {
            // An `elif` whose condition needs no statement of its own can
            // be written as `else if`.
            let (before, _) = self.capture(|generator| {
                let temps = generator.temps;
                generator.expr(condition);
                generator.temps = temps;
            });
            if before.is_empty() {
                self.if_chain(nested, "} else if");
                return;
            }
        }
        if !else_body.is_empty() {
            self.line("} else {");
            self.block(else_body);
        }
        self.line("}");
    }
}

/// Returns the C type of a Belcantok type.
fn c_type(ty: Type) -> &'static str {
    match ty {
        Type::Int(ty) => helpers::c_int_type(ty),
        Type::Bool => "bool",
    }
}

/// Returns the name of a function in C. The prefix keeps it apart from the
/// names C defines, such as `main`.
fn function_name(function: &hir::Function) -> String {
    format!("f_{}", function.name)
}

/// Returns the name of a variable in C. The index keeps variables of the
/// same name apart, and the prefix keeps them apart from functions.
fn local_name(function: &hir::Function, local: hir::LocalId) -> String {
    format!("v_{}_{}", function.locals[local.0].name, local.0)
}

#[cfg(test)]
mod tests;
