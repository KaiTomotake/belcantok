//! The check of the body of a function.

use std::collections::HashMap;

use belc_ast::{
    BinaryOp,
    Block,
    Expr,
    ExprKind,
    Function,
    Ident,
    IntLiteral,
    Stmt,
    StmtKind,
    Type,
    UnaryOp,
    hir,
};
use belc_diag::{Diagnostic, Span};

use crate::{Checker, Signature, Ty};

/// The value of an expression made only of literals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Const {
    Int(i128),
    Bool(bool),
}

/// What is known about an expression after it has been checked.
struct Checked {
    ty: Ty,
    /// The value of the expression if it is made only of literals and its
    /// evaluation causes no error.
    value: Option<Const>,
    /// The checked expression, or `None` if it contains an error.
    hir: Option<hir::Expr>,
}

impl Checked {
    fn error() -> Self {
        Self {
            ty: Ty::Error,
            value: None,
            hir: None,
        }
    }
}

/// Checks one function.
pub(crate) struct FunctionChecker<'c, 'a> {
    checker: &'c mut Checker<'a>,
    return_type: Ty,
    locals: Vec<hir::Local>,
    /// The type of each local as far as it is known.
    local_types: Vec<Ty>,
    /// The variables visible in each enclosing block, innermost last.
    scopes: Vec<HashMap<&'a str, hir::LocalId>>,
    /// The number of loops around the statement being checked.
    loop_depth: usize,
}

impl<'c, 'a> FunctionChecker<'c, 'a> {
    /// Checks `function` and returns it, or `None` if it contains an error.
    pub(crate) fn check(
        checker: &'c mut Checker<'a>,
        function: &'a Function,
        signature: &Signature,
    ) -> Option<hir::Function> {
        let mut this = Self {
            checker,
            return_type: signature.return_type,
            locals: Vec::new(),
            local_types: Vec::new(),
            scopes: vec![HashMap::new()],
            loop_depth: 0,
        };
        for (param, ty) in function.params.iter().zip(&signature.params) {
            if this.scopes[0].contains_key(param.name.name.as_str()) {
                this.checker.report(
                    Diagnostic::error("sema-duplicate-parameter")
                        .with_arg("name", &param.name.name)
                        .with_span(param.name.span),
                );
            }
            this.declare(&param.name, *ty);
        }
        let body = this.block(&function.body);
        if matches!(this.return_type, Ty::Is(_)) && !returns(&function.body) {
            this.checker.report(
                Diagnostic::error("sema-missing-return")
                    .with_arg("name", &function.name.name)
                    .with_arg("type", this.return_type.name())
                    .with_span(function.name.span),
            );
        }
        let return_type = match this.return_type {
            Ty::Is(ty) => Some(ty),
            Ty::Void => None,
            Ty::Error => return None,
        };
        Some(hir::Function {
            name: function.name.name.clone(),
            locals: this.locals,
            param_count: function.params.len(),
            return_type,
            body: body?,
        })
    }

    fn report(&mut self, diagnostic: Diagnostic) {
        self.checker.report(diagnostic);
    }

    /// Adds a variable to the innermost block. It hides any variable of the
    /// same name declared before.
    fn declare(&mut self, name: &'a Ident, ty: Ty) -> hir::LocalId {
        let id = hir::LocalId(self.locals.len());
        self.locals.push(hir::Local {
            name: name.name.clone(),
            // The type is never read when it is unknown, because the checked
            // program is discarded when an error is found.
            ty: match ty {
                Ty::Is(ty) => ty,
                Ty::Void | Ty::Error => Type::Bool,
            },
        });
        self.local_types.push(ty);
        self.scopes
            .last_mut()
            .expect("there is always a scope")
            .insert(&name.name, id);
        id
    }

    fn lookup(&self, name: &str) -> Option<hir::LocalId> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }

    fn block(&mut self, block: &'a Block) -> Option<Vec<hir::Stmt>> {
        self.scopes.push(HashMap::new());
        // Every statement is checked even after an error, to report as many
        // errors as possible.
        let stmts: Vec<Option<hir::Stmt>> =
            block.stmts.iter().map(|stmt| self.stmt(stmt)).collect();
        self.scopes.pop();
        stmts.into_iter().collect()
    }

    fn loop_body(&mut self, body: &'a Block) -> Option<Vec<hir::Stmt>> {
        self.loop_depth += 1;
        let body = self.block(body);
        self.loop_depth -= 1;
        body
    }

    fn stmt(&mut self, stmt: &'a Stmt) -> Option<hir::Stmt> {
        match &stmt.kind {
            StmtKind::Let { name, ty, init } => {
                // The initial value is checked before the variable is
                // declared, so that it can refer to a variable of the same
                // name declared earlier.
                let init_span = init.span;
                let init = self.value(init);
                let declared = ty.as_ref().map(|ty| self.checker.resolve_type(ty));
                let ty = match declared {
                    Some(declared) => {
                        self.expect_type(declared, init.ty, init_span);
                        declared
                    }
                    None => init.ty,
                };
                let local = self.declare(name, ty);
                Some(hir::Stmt::Let {
                    local,
                    init: init.hir?,
                })
            }
            StmtKind::Assign { target, op, value } => {
                let target_checked = self.name(&target.name, target.span);
                let value_checked = self.value(value);
                let value_checked = match op {
                    Some(op) => self.binary(
                        *op,
                        (target_checked, target.span),
                        (value_checked, value.span),
                        stmt.span,
                    ),
                    None => {
                        self.expect_type(target_checked.ty, value_checked.ty, value.span);
                        value_checked
                    }
                };
                Some(hir::Stmt::Assign {
                    local: self.lookup(&target.name)?,
                    value: value_checked.hir?,
                })
            }
            StmtKind::Print(value) => Some(hir::Stmt::Print(self.value(value).hir?)),
            StmtKind::Expr(expr) => Some(hir::Stmt::Expr(self.expr(expr).hir?)),
            StmtKind::If {
                branches,
                else_block,
            } => {
                let branches: Vec<(Option<hir::Expr>, Option<Vec<hir::Stmt>>)> = branches
                    .iter()
                    .map(|(condition, block)| (self.condition(condition), self.block(block)))
                    .collect();
                let mut else_body = match else_block {
                    Some(block) => self.block(block)?,
                    None => Vec::new(),
                };
                // Each `elif` becomes an `if` inside the `else` before it.
                for (condition, then_body) in branches.into_iter().rev() {
                    else_body = vec![hir::Stmt::If {
                        condition: condition?,
                        then_body: then_body?,
                        else_body,
                    }];
                }
                else_body.pop()
            }
            StmtKind::While { condition, body } => {
                let condition = self.condition(condition);
                let body = self.loop_body(body);
                Some(hir::Stmt::While {
                    condition: condition?,
                    body: body?,
                })
            }
            StmtKind::For {
                variable,
                start,
                end,
                inclusive,
                body,
            } => {
                let start_checked = self.value(start);
                let end_checked = self.value(end);
                let mut ty = Ty::Error;
                let bounds = [(start, &start_checked), (end, &end_checked)];
                if bounds.iter().all(|(_, bound)| bound.ty != Ty::Error) {
                    let mut integers = true;
                    for (expr, bound) in bounds {
                        if bound.ty.as_int().is_none() {
                            integers = false;
                            self.report(
                                Diagnostic::error("sema-range-not-integer")
                                    .with_arg("found", bound.ty.name())
                                    .with_span(expr.span),
                            );
                        }
                    }
                    if start_checked.ty == end_checked.ty {
                        if integers {
                            ty = start_checked.ty;
                        }
                    } else if integers {
                        self.report(
                            Diagnostic::error("sema-range-mismatch")
                                .with_arg("start", start_checked.ty.name())
                                .with_arg("end", end_checked.ty.name())
                                .with_span(start.span.to(end.span)),
                        );
                    }
                }
                // The loop variable is only visible in the body.
                self.scopes.push(HashMap::new());
                let variable = self.declare(variable, ty);
                let body = self.loop_body(body);
                self.scopes.pop();
                if ty == Ty::Error {
                    return None;
                }
                Some(hir::Stmt::For {
                    variable,
                    start: start_checked.hir?,
                    end: end_checked.hir?,
                    inclusive: *inclusive,
                    body: body?,
                })
            }
            StmtKind::Break | StmtKind::Continue => {
                let (keyword, lowered) = match stmt.kind {
                    StmtKind::Break => ("break", hir::Stmt::Break),
                    _ => ("continue", hir::Stmt::Continue),
                };
                if self.loop_depth == 0 {
                    self.report(
                        Diagnostic::error("sema-outside-loop")
                            .with_arg("keyword", keyword)
                            .with_span(stmt.span),
                    );
                    return None;
                }
                Some(lowered)
            }
            StmtKind::Return(value) => {
                let checked = value.as_ref().map(|value| (self.value(value), value.span));
                match (self.return_type, &checked) {
                    (Ty::Is(_), Some((checked, span))) => {
                        self.expect_type(self.return_type, checked.ty, *span);
                    }
                    (Ty::Is(ty), None) => {
                        self.report(
                            Diagnostic::error("sema-return-value-missing")
                                .with_arg("type", ty.name())
                                .with_span(stmt.span),
                        );
                        return None;
                    }
                    (Ty::Void, Some((_, span))) => {
                        self.report(
                            Diagnostic::error("sema-return-value-unexpected").with_span(*span),
                        );
                        return None;
                    }
                    (Ty::Void, None) | (Ty::Error, _) => {}
                }
                match checked {
                    Some((checked, _)) => Some(hir::Stmt::Return(Some(checked.hir?))),
                    None => Some(hir::Stmt::Return(None)),
                }
            }
        }
    }

    /// Reports that the expression at `span` has the type `found` instead
    /// of `expected`, unless one of the types is unknown because of an
    /// earlier error.
    fn expect_type(&mut self, expected: Ty, found: Ty, span: Span) {
        if let (Ty::Is(expected), Ty::Is(found)) = (expected, found)
            && expected != found
        {
            self.report(
                Diagnostic::error("sema-type-mismatch")
                    .with_arg("expected", expected.name())
                    .with_arg("found", found.name())
                    .with_span(span),
            );
        }
    }

    /// Checks the condition of an `if` or a `while`.
    fn condition(&mut self, condition: &'a Expr) -> Option<hir::Expr> {
        let checked = self.value(condition);
        match checked.ty {
            Ty::Is(Type::Bool) => checked.hir,
            Ty::Is(_) => {
                self.report(
                    Diagnostic::error("sema-condition-not-bool")
                        .with_arg("found", checked.ty.name())
                        .with_span(condition.span),
                );
                None
            }
            Ty::Void | Ty::Error => None,
        }
    }

    /// Checks an expression whose value is used.
    fn value(&mut self, expr: &'a Expr) -> Checked {
        let checked = self.expr(expr);
        if checked.ty == Ty::Void {
            self.report(Diagnostic::error("sema-void-value").with_span(expr.span));
            return Checked::error();
        }
        checked
    }

    /// Checks the use of the variable `name`.
    fn name(&mut self, name: &str, span: Span) -> Checked {
        match self.lookup(name) {
            Some(local) => {
                let ty = self.local_types[local.0];
                Checked {
                    ty,
                    value: None,
                    hir: typed(ty, hir::ExprKind::Local(local), span),
                }
            }
            None => {
                let id = if self.checker.functions.contains_key(name) {
                    "sema-function-as-value"
                } else {
                    "sema-undefined-variable"
                };
                self.report(Diagnostic::error(id).with_arg("name", name).with_span(span));
                Checked::error()
            }
        }
    }

    fn expr(&mut self, expr: &'a Expr) -> Checked {
        match &expr.kind {
            ExprKind::Int(literal) => self.literal(literal, false, expr.span),
            ExprKind::Bool(value) => Checked {
                ty: Ty::Is(Type::Bool),
                value: Some(Const::Bool(*value)),
                hir: typed(Ty::Is(Type::Bool), hir::ExprKind::Bool(*value), expr.span),
            },
            ExprKind::Name(name) => self.name(name, expr.span),
            ExprKind::Call { callee, args } => self.call(callee, args, expr.span),
            ExprKind::Unary { op, operand } => self.unary(*op, operand, expr.span),
            ExprKind::Binary { op, lhs, rhs } => {
                let lhs = (self.value(lhs), lhs.span);
                let rhs = (self.value(rhs), rhs.span);
                self.binary(*op, lhs, rhs, expr.span)
            }
            ExprKind::Cast { operand, ty } => {
                let operand = self.value(operand);
                let target = self.checker.resolve_type(ty);
                self.cast(operand, target, expr.span)
            }
            ExprKind::Paren(inner) => self.expr(inner),
            ExprKind::Error => Checked::error(),
        }
    }

    /// Checks an integer literal. `negative` tells whether it is directly
    /// preceded by a minus sign, in which case `span` covers the sign too.
    fn literal(&mut self, literal: &IntLiteral, negative: bool, span: Span) -> Checked {
        let ty = literal.ty();
        let value = literal
            .magnitude()
            .map(|magnitude| {
                if negative {
                    -i128::from(magnitude)
                } else {
                    i128::from(magnitude)
                }
            })
            .filter(|value| ty.contains(*value));
        let Some(value) = value else {
            let sign = if negative { "-" } else { "" };
            self.report(
                Diagnostic::error("sema-literal-out-of-range")
                    .with_arg("literal", format!("{sign}{}", literal.text()))
                    .with_arg("type", ty.name())
                    .with_span(span),
            );
            return Checked {
                ty: Ty::Is(Type::Int(ty)),
                value: None,
                hir: None,
            };
        };
        let ty = Ty::Is(Type::Int(ty));
        Checked {
            ty,
            value: Some(Const::Int(value)),
            hir: typed(ty, hir::ExprKind::Int(value), span),
        }
    }

    fn call(&mut self, callee: &Ident, args: &'a [Expr], span: Span) -> Checked {
        let args: Vec<(Span, Checked)> =
            args.iter().map(|arg| (arg.span, self.value(arg))).collect();
        // A variable hides a function of the same name.
        if self.lookup(&callee.name).is_some() {
            self.report(
                Diagnostic::error("sema-not-a-function")
                    .with_arg("name", &callee.name)
                    .with_span(callee.span),
            );
            return Checked::error();
        }
        let Some(signature) = self.checker.functions.get(callee.name.as_str()).cloned() else {
            self.report(
                Diagnostic::error("sema-undefined-function")
                    .with_arg("name", &callee.name)
                    .with_span(callee.span),
            );
            return Checked::error();
        };
        let ty = signature.return_type;
        if args.len() != signature.params.len() {
            self.report(
                Diagnostic::error("sema-wrong-argument-count")
                    .with_arg("name", &callee.name)
                    .with_arg("expected", signature.params.len().to_string())
                    .with_arg("found", args.len().to_string())
                    .with_span(span),
            );
            return Checked {
                ty,
                value: None,
                hir: None,
            };
        }
        for ((arg_span, arg), param) in args.iter().zip(&signature.params) {
            self.expect_type(*param, arg.ty, *arg_span);
        }
        let args: Option<Vec<hir::Expr>> = args.into_iter().map(|(_, arg)| arg.hir).collect();
        let hir = match (ty, args) {
            (Ty::Error, _) | (_, None) => None,
            (_, Some(args)) => Some(hir::Expr {
                kind: hir::ExprKind::Call {
                    function: signature.id,
                    args,
                },
                ty: match ty {
                    Ty::Is(ty) => Some(ty),
                    _ => None,
                },
                span,
            }),
        };
        Checked {
            ty,
            value: None,
            hir,
        }
    }

    fn unary(&mut self, op: UnaryOp, operand: &'a Expr, span: Span) -> Checked {
        // A literal directly preceded by a minus sign is checked together
        // with its sign, so that the smallest value of a type can be
        // written.
        if let (UnaryOp::Neg, ExprKind::Int(literal)) = (op, &operand.kind) {
            if !literal.ty().is_signed() {
                self.report(negative_unsigned(Ty::Is(Type::Int(literal.ty())), span));
                return Checked {
                    ty: Ty::Is(Type::Int(literal.ty())),
                    value: None,
                    hir: None,
                };
            }
            return self.literal(literal, true, span);
        }

        let operand_span = operand.span;
        let operand = self.value(operand);
        let ty = operand.ty;
        let valid = match (op, ty) {
            (_, Ty::Error | Ty::Void) => return Checked::error(),
            (UnaryOp::Neg, Ty::Is(Type::Int(int))) if !int.is_signed() => {
                self.report(negative_unsigned(ty, span));
                false
            }
            (UnaryOp::Neg, Ty::Is(Type::Int(_))) | (UnaryOp::Not, Ty::Is(Type::Bool)) => true,
            (UnaryOp::Neg | UnaryOp::Not, Ty::Is(_)) => {
                self.report(invalid_operand(op.symbol(), ty, operand_span));
                false
            }
        };
        if !valid {
            // The result has the type of the operand for `-` on an unsigned
            // integer, and an unknown type otherwise.
            let ty = match (op, ty.as_int()) {
                (UnaryOp::Neg, Some(_)) => ty,
                _ => Ty::Error,
            };
            return Checked {
                ty,
                value: None,
                hir: None,
            };
        }
        let value = match (op, operand.value) {
            (UnaryOp::Neg, Some(Const::Int(value))) => {
                let int = ty.as_int().expect("the operand is an integer");
                if int.contains(-value) {
                    Some(Const::Int(-value))
                } else {
                    self.report(overflow(op.symbol(), ty, span));
                    None
                }
            }
            (UnaryOp::Not, Some(Const::Bool(value))) => Some(Const::Bool(!value)),
            _ => None,
        };
        let failed = operand.value.is_some() && value.is_none();
        let hir = operand.hir.filter(|_| !failed).and_then(|operand| {
            typed(
                ty,
                hir::ExprKind::Unary {
                    op,
                    operand: Box::new(operand),
                },
                span,
            )
        });
        Checked { ty, value, hir }
    }

    /// Checks a binary operation whose operands have been checked. It is
    /// also used for compound assignments, in which case `span` is the
    /// whole statement.
    fn binary(
        &mut self,
        op: BinaryOp,
        (lhs, lhs_span): (Checked, Span),
        (rhs, rhs_span): (Checked, Span),
        span: Span,
    ) -> Checked {
        let result_type = if op.is_arithmetic() {
            // The result has the type of the operands, which is only known
            // when the operands are valid.
            None
        } else {
            Some(Ty::Is(Type::Bool))
        };
        let failed = |ty: Option<Ty>| Checked {
            ty: ty.unwrap_or(Ty::Error),
            value: None,
            hir: None,
        };
        if lhs.ty == Ty::Error || rhs.ty == Ty::Error {
            return failed(result_type.or_else(|| {
                // If one operand is a valid integer, the result is most
                // likely meant to have its type.
                [lhs.ty, rhs.ty]
                    .into_iter()
                    .find(|ty| ty.as_int().is_some())
            }));
        }

        let accepts = |ty: Ty| match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
                ty.as_int().is_some()
            }
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => ty.as_int().is_some(),
            BinaryOp::Eq | BinaryOp::Ne => true,
            BinaryOp::And | BinaryOp::Or => ty == Ty::Is(Type::Bool),
        };
        let mut valid = true;
        for (operand, operand_span) in [(&lhs, lhs_span), (&rhs, rhs_span)] {
            if !accepts(operand.ty) {
                valid = false;
                self.report(invalid_operand(op.symbol(), operand.ty, operand_span));
            }
        }
        if !valid {
            return failed(result_type);
        }
        if lhs.ty != rhs.ty {
            self.report(
                Diagnostic::error("sema-operand-mismatch")
                    .with_arg("op", op.symbol())
                    .with_arg("lhs", lhs.ty.name())
                    .with_arg("rhs", rhs.ty.name())
                    .with_span(span),
            );
            return failed(result_type);
        }
        let ty = result_type.unwrap_or(lhs.ty);

        let value = match (lhs.value, rhs.value) {
            (Some(lhs_value), Some(rhs_value)) => {
                let value = self.evaluate(op, lhs_value, rhs_value, lhs.ty, span);
                if value.is_none() {
                    return failed(Some(ty));
                }
                value
            }
            _ => None,
        };
        let hir = match (lhs.hir, rhs.hir) {
            (Some(lhs), Some(rhs)) => typed(
                ty,
                hir::ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            ),
            _ => None,
        };
        Checked { ty, value, hir }
    }

    /// Evaluates a binary operation on two constants of the type
    /// `operand_type`, or reports why it has no value.
    fn evaluate(
        &mut self,
        op: BinaryOp,
        lhs: Const,
        rhs: Const,
        operand_type: Ty,
        span: Span,
    ) -> Option<Const> {
        match (lhs, rhs) {
            (Const::Bool(lhs), Const::Bool(rhs)) => Some(Const::Bool(match op {
                BinaryOp::Eq => lhs == rhs,
                BinaryOp::Ne => lhs != rhs,
                BinaryOp::And => lhs && rhs,
                BinaryOp::Or => lhs || rhs,
                _ => unreachable!("the operator does not accept booleans"),
            })),
            (Const::Int(lhs), Const::Int(rhs)) => {
                let int = operand_type.as_int().expect("the operands are integers");
                let result = match op {
                    BinaryOp::Eq => return Some(Const::Bool(lhs == rhs)),
                    BinaryOp::Ne => return Some(Const::Bool(lhs != rhs)),
                    BinaryOp::Lt => return Some(Const::Bool(lhs < rhs)),
                    BinaryOp::Le => return Some(Const::Bool(lhs <= rhs)),
                    BinaryOp::Gt => return Some(Const::Bool(lhs > rhs)),
                    BinaryOp::Ge => return Some(Const::Bool(lhs >= rhs)),
                    BinaryOp::Add => lhs + rhs,
                    BinaryOp::Sub => lhs - rhs,
                    BinaryOp::Mul => lhs * rhs,
                    BinaryOp::Div | BinaryOp::Rem if rhs == 0 => {
                        self.report(Diagnostic::error("sema-division-by-zero").with_span(span));
                        return None;
                    }
                    BinaryOp::Div => lhs / rhs,
                    // The remainder of the smallest value divided by -1 is
                    // an overflow, like the division itself.
                    BinaryOp::Rem if lhs == int.min() && rhs == -1 => int.max() + 1,
                    BinaryOp::Rem => lhs % rhs,
                    BinaryOp::And | BinaryOp::Or => {
                        unreachable!("the operator does not accept integers")
                    }
                };
                if int.contains(result) {
                    Some(Const::Int(result))
                } else {
                    self.report(overflow(op.symbol(), operand_type, span));
                    None
                }
            }
            _ => unreachable!("the operands have the same type"),
        }
    }

    fn cast(&mut self, operand: Checked, target: Ty, span: Span) -> Checked {
        let Ty::Is(target_type) = target else {
            return Checked::error();
        };
        if operand.ty == Ty::Error {
            return Checked {
                ty: target,
                value: None,
                hir: None,
            };
        }
        let value = match (operand.value, target_type) {
            (Some(Const::Int(value)), Type::Int(int)) => {
                if !int.contains(value) {
                    self.report(
                        Diagnostic::error("sema-conversion-out-of-range")
                            .with_arg("value", value.to_string())
                            .with_arg("type", target.name())
                            .with_span(span),
                    );
                    return Checked {
                        ty: target,
                        value: None,
                        hir: None,
                    };
                }
                Some(Const::Int(value))
            }
            (Some(Const::Int(value)), Type::Bool) => Some(Const::Bool(value != 0)),
            (Some(Const::Bool(value)), Type::Int(_)) => Some(Const::Int(i128::from(value))),
            (Some(Const::Bool(value)), Type::Bool) => Some(Const::Bool(value)),
            (None, _) => None,
        };
        let hir = operand
            .hir
            .and_then(|operand| typed(target, hir::ExprKind::Cast(Box::new(operand)), span));
        Checked {
            ty: target,
            value,
            hir,
        }
    }
}

/// Builds a checked expression of the type `ty`, or `None` if the type is
/// unknown.
fn typed(ty: Ty, kind: hir::ExprKind, span: Span) -> Option<hir::Expr> {
    match ty {
        Ty::Is(ty) => Some(hir::Expr {
            kind,
            ty: Some(ty),
            span,
        }),
        Ty::Void | Ty::Error => None,
    }
}

/// Returns whether running `block` always ends with a `return`.
///
/// Loops are assumed to be able to end, whatever their condition is.
fn returns(block: &Block) -> bool {
    block.stmts.iter().any(|stmt| match &stmt.kind {
        StmtKind::Return(_) => true,
        StmtKind::If {
            branches,
            else_block: Some(else_block),
        } => branches.iter().all(|(_, block)| returns(block)) && returns(else_block),
        _ => false,
    })
}

fn negative_unsigned(ty: Ty, span: Span) -> Diagnostic {
    Diagnostic::error("sema-negative-unsigned")
        .with_arg("type", ty.name())
        .with_span(span)
}

fn invalid_operand(op: &str, ty: Ty, span: Span) -> Diagnostic {
    Diagnostic::error("sema-invalid-operand")
        .with_arg("op", op)
        .with_arg("type", ty.name())
        .with_span(span)
}

fn overflow(op: &str, ty: Ty, span: Span) -> Diagnostic {
    Diagnostic::error("sema-overflow")
        .with_arg("op", op)
        .with_arg("type", ty.name())
        .with_span(span)
}
