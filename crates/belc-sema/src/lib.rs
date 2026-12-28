//! Semantic analysis for the Belcantok language.
//!
//! [`check`] resolves the names of a program, checks its types, and reports
//! the errors that can be found without running it. Expressions made only of
//! literals are evaluated, so that integer literals out of range, arithmetic
//! overflow, division by zero and conversions out of range in them are
//! compile errors. The result is a tree in which every name is resolved and
//! every expression has a type.

mod function;

use std::collections::HashMap;

use belc_ast::{Function, IntType, Item, Program, Type, TypeAlias, TypeExpr, TypeExprKind, hir};
use belc_diag::Diagnostic;

use crate::function::FunctionChecker;

/// The name of the function a program starts with.
const MAIN: &str = "main";

/// The result of [`check`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutput {
    /// The checked program, or `None` if an error was found.
    pub program: Option<hir::Program>,
    /// The errors found.
    pub diagnostics: Vec<Diagnostic>,
}

/// Checks `program`.
///
/// Parts of the program that could not be parsed are skipped, so that the
/// remaining parts are still checked. The returned program is only complete
/// when parsing reported no error.
pub fn check(program: &Program) -> CheckOutput {
    let mut checker = Checker {
        types: HashMap::new(),
        functions: HashMap::new(),
        diagnostics: Vec::new(),
    };
    checker.resolve_aliases(program);
    let functions = checker.collect_functions(program);

    let mut complete = true;
    let mut checked = Vec::new();
    for (function, signature) in &functions {
        match FunctionChecker::check(&mut checker, function, signature) {
            Some(function) => checked.push(function),
            None => complete = false,
        }
    }
    let main = checker.check_main(program);

    let program = match main {
        Some(main) if complete && checker.diagnostics.is_empty() => Some(hir::Program {
            functions: checked,
            main,
        }),
        _ => None,
    };
    CheckOutput {
        program,
        diagnostics: checker.diagnostics,
    }
}

/// The type of an expression as far as it is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ty {
    /// The expression has a value of this type.
    Is(Type),
    /// The expression is a call to a function that returns no value.
    Void,
    /// The type is unknown because of an error that has been reported.
    Error,
}

impl Ty {
    /// Returns the type as written in the source code, for messages.
    fn name(self) -> &'static str {
        match self {
            Self::Is(ty) => ty.name(),
            Self::Void | Self::Error => "?",
        }
    }

    fn as_int(self) -> Option<IntType> {
        match self {
            Self::Is(Type::Int(ty)) => Some(ty),
            _ => None,
        }
    }
}

/// The types a function takes and returns.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Signature {
    id: hir::FunctionId,
    params: Vec<Ty>,
    /// [`Ty::Void`] when the function returns no value.
    return_type: Ty,
}

/// The state shared by the checks of all definitions.
struct Checker<'a> {
    /// The type each type alias stands for.
    types: HashMap<&'a str, Ty>,
    functions: HashMap<&'a str, Signature>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Checker<'a> {
    fn report(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Finds the type each type alias stands for. Aliases can be defined in
    /// any order.
    fn resolve_aliases(&mut self, program: &'a Program) {
        let mut aliases: HashMap<&str, &TypeAlias> = HashMap::new();
        for item in &program.items {
            let Item::TypeAlias(alias) = item else {
                continue;
            };
            if aliases.contains_key(alias.name.name.as_str()) {
                self.report(
                    Diagnostic::error("sema-duplicate-type")
                        .with_arg("name", &alias.name.name)
                        .with_span(alias.name.span),
                );
            } else {
                aliases.insert(&alias.name.name, alias);
            }
        }
        for item in &program.items {
            if let Item::TypeAlias(alias) = item {
                let mut visiting = Vec::new();
                self.resolve_alias(&alias.name.name, &aliases, &mut visiting);
            }
        }
    }

    /// Returns the type the alias `name` stands for, resolving the aliases
    /// it refers to first. `visiting` holds the aliases being resolved, to
    /// detect aliases that refer to themselves.
    fn resolve_alias(
        &mut self,
        name: &'a str,
        aliases: &HashMap<&'a str, &'a TypeAlias>,
        visiting: &mut Vec<&'a str>,
    ) -> Ty {
        if let Some(ty) = self.types.get(name) {
            return *ty;
        }
        let alias = aliases[name];
        visiting.push(name);
        let ty = match &alias.ty.kind {
            TypeExprKind::Builtin(ty) => Ty::Is(*ty),
            TypeExprKind::Named(target) if visiting.contains(&target.as_str()) => {
                self.report(
                    Diagnostic::error("sema-type-cycle")
                        .with_arg("name", &alias.name.name)
                        .with_span(alias.ty.span),
                );
                Ty::Error
            }
            TypeExprKind::Named(target) => match aliases.get_key_value(target.as_str()) {
                Some((target, _)) => self.resolve_alias(target, aliases, visiting),
                None => {
                    self.report(undefined_type(&alias.ty, target));
                    Ty::Error
                }
            },
        };
        visiting.pop();
        self.types.insert(name, ty);
        ty
    }

    /// Returns the type `ty` stands for.
    fn resolve_type(&mut self, ty: &TypeExpr) -> Ty {
        match &ty.kind {
            TypeExprKind::Builtin(ty) => Ty::Is(*ty),
            TypeExprKind::Named(name) => match self.types.get(name.as_str()) {
                Some(ty) => *ty,
                None => {
                    self.report(undefined_type(ty, name));
                    Ty::Error
                }
            },
        }
    }

    /// Records the signature of every function, so that functions can be
    /// called before their definition.
    fn collect_functions(&mut self, program: &'a Program) -> Vec<(&'a Function, Signature)> {
        let mut functions = Vec::new();
        for item in &program.items {
            let Item::Function(function) = item else {
                continue;
            };
            let signature = Signature {
                id: hir::FunctionId(functions.len()),
                params: function
                    .params
                    .iter()
                    .map(|param| self.resolve_type(&param.ty))
                    .collect(),
                return_type: match &function.return_type {
                    Some(ty) => self.resolve_type(ty),
                    None => Ty::Void,
                },
            };
            if self.functions.contains_key(function.name.name.as_str()) {
                self.report(
                    Diagnostic::error("sema-duplicate-function")
                        .with_arg("name", &function.name.name)
                        .with_span(function.name.span),
                );
            } else {
                self.functions
                    .insert(&function.name.name, signature.clone());
            }
            functions.push((function, signature));
        }
        functions
    }

    /// Checks that the program has a valid `main` function and returns it.
    fn check_main(&mut self, program: &Program) -> Option<hir::FunctionId> {
        let main = program.items.iter().find_map(|item| match item {
            Item::Function(function) if function.name.name == MAIN => Some(function),
            _ => None,
        });
        let Some(main) = main else {
            self.report(Diagnostic::error("sema-missing-main").with_span(program.end));
            return None;
        };
        let signature = &self.functions[MAIN];
        let id = signature.id;
        let return_type = signature.return_type;
        if !main.params.is_empty() {
            self.report(Diagnostic::error("sema-main-parameters").with_span(main.name.span));
        }
        if let (Some(written), Ty::Is(ty)) = (&main.return_type, return_type)
            && ty != Type::Int(IntType::I32)
        {
            self.report(
                Diagnostic::error("sema-main-return-type")
                    .with_arg("found", ty.name())
                    .with_span(written.span),
            );
        }
        Some(id)
    }
}

fn undefined_type(ty: &TypeExpr, name: &str) -> Diagnostic {
    Diagnostic::error("sema-undefined-type")
        .with_arg("name", name)
        .with_span(ty.span)
}

#[cfg(test)]
mod tests;
