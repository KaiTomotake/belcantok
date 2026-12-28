use super::*;

/// Renders an expression with every operation parenthesized, parentheses
/// from the source in brackets, and errors as `?`.
fn show_expr(expr: &Expr) -> String {
    match &expr.kind {
        ExprKind::Int(literal) => literal.text(),
        ExprKind::Bool(value) => value.to_string(),
        ExprKind::Name(name) => name.clone(),
        ExprKind::Call { callee, args } => {
            let args: Vec<String> = args.iter().map(show_expr).collect();
            format!("{}({})", callee.name, args.join(", "))
        }
        ExprKind::Unary { op, operand } => format!("({}{})", op.symbol(), show_expr(operand)),
        ExprKind::Binary { op, lhs, rhs } => {
            format!("({} {} {})", show_expr(lhs), op.symbol(), show_expr(rhs))
        }
        ExprKind::Cast { operand, ty } => format!("({} as {})", show_expr(operand), show_type(ty)),
        ExprKind::Paren(inner) => format!("[{}]", show_expr(inner)),
        ExprKind::Error => "?".to_owned(),
    }
}

fn show_type(ty: &TypeExpr) -> String {
    match &ty.kind {
        TypeExprKind::Builtin(ty) => ty.name().to_owned(),
        TypeExprKind::Named(name) => name.clone(),
    }
}

fn show_block(block: &Block) -> String {
    let stmts: Vec<String> = block.stmts.iter().map(show_stmt).collect();
    format!("{{ {} }}", stmts.join(" "))
}

fn show_stmt(stmt: &Stmt) -> String {
    match &stmt.kind {
        StmtKind::Let { name, ty, init } => match ty {
            Some(ty) => format!(
                "let {}: {} = {};",
                name.name,
                show_type(ty),
                show_expr(init)
            ),
            None => format!("let {} = {};", name.name, show_expr(init)),
        },
        StmtKind::Assign { target, op, value } => format!(
            "{} {}= {};",
            target.name,
            op.map_or("", BinaryOp::symbol),
            show_expr(value)
        ),
        StmtKind::Print(value) => format!("print {};", show_expr(value)),
        StmtKind::Expr(expr) => format!("{};", show_expr(expr)),
        StmtKind::If {
            branches,
            else_block,
        } => {
            let mut text = String::new();
            for (index, (condition, block)) in branches.iter().enumerate() {
                let keyword = if index == 0 { "if" } else { " elif" };
                text += &format!("{keyword} {} {}", show_expr(condition), show_block(block));
            }
            if let Some(block) = else_block {
                text += &format!(" else {}", show_block(block));
            }
            text
        }
        StmtKind::While { condition, body } => {
            format!("while {} {}", show_expr(condition), show_block(body))
        }
        StmtKind::For {
            variable,
            start,
            end,
            inclusive,
            body,
        } => format!(
            "for {} in {}{}{} {}",
            variable.name,
            show_expr(start),
            if *inclusive { "..=" } else { ".." },
            show_expr(end),
            show_block(body)
        ),
        StmtKind::Break => "break;".to_owned(),
        StmtKind::Continue => "continue;".to_owned(),
        StmtKind::Return(None) => "return;".to_owned(),
        StmtKind::Return(Some(value)) => format!("return {};", show_expr(value)),
    }
}

fn show_program(program: &Program) -> String {
    let items: Vec<String> = program
        .items
        .iter()
        .map(|item| match item {
            Item::Function(function) => {
                let params: Vec<String> = function
                    .params
                    .iter()
                    .map(|param| format!("{}: {}", param.name.name, show_type(&param.ty)))
                    .collect();
                let return_type = function
                    .return_type
                    .as_ref()
                    .map_or(String::new(), |ty| format!(" -> {}", show_type(ty)));
                format!(
                    "fn {}({}){return_type} {}",
                    function.name.name,
                    params.join(", "),
                    show_block(&function.body)
                )
            }
            Item::TypeAlias(alias) => {
                format!("type {} = {};", alias.name.name, show_type(&alias.ty))
            }
        })
        .collect();
    items.join(" ")
}

fn parse_ok(source: &str) -> String {
    let output = parse(source);
    assert_eq!(output.diagnostics, []);
    show_program(&output.program)
}

/// Parses `source` as the expression of a print statement.
fn expr_ok(source: &str) -> String {
    let shown = parse_ok(&format!("fn main() {{ print {source}; }}"));
    shown
        .strip_prefix("fn main() { print ")
        .and_then(|shown| shown.strip_suffix("; }"))
        .unwrap()
        .to_owned()
}

fn errors(source: &str) -> Vec<(&'static str, Span)> {
    parse(source)
        .diagnostics
        .into_iter()
        .map(|diagnostic| (diagnostic.id, diagnostic.span.unwrap()))
        .collect()
}

/// Returns the errors of the statements `source`, with spans relative to
/// `source`.
fn stmt_errors(source: &str) -> Vec<(&'static str, Span)> {
    const PREFIX: &str = "fn main() { ";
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

#[test]
fn parses_an_empty_file() {
    let output = parse(" \n");
    assert_eq!(output.diagnostics, []);
    assert_eq!(output.program.items, []);
    assert_eq!(output.program.end, Span::empty(0));
}

#[test]
fn parses_functions() {
    assert_eq!(parse_ok("fn main() {}"), "fn main() {  }");
    assert_eq!(
        parse_ok("fn add(a: int, b: int64) -> int { return a; }"),
        "fn add(a: int, b: int64) -> int { return a; }"
    );
    assert_eq!(
        parse_ok("fn f(x: Meters) -> bool { return true; } fn g() { return; }"),
        "fn f(x: Meters) -> bool { return true; } fn g() { return; }"
    );
}

#[test]
fn parses_type_aliases() {
    assert_eq!(
        parse_ok("type Meters = int64; type Flag = bool; type Distance = Meters;"),
        "type Meters = int64; type Flag = bool; type Distance = Meters;"
    );
    assert_eq!(
        parse_ok("type A = int32; type B = uint32;"),
        "type A = int; type B = uint;"
    );
}

#[test]
fn parses_let_and_assignments() {
    assert_eq!(
        parse_ok(
            "fn main() { let x = 1; let y: uint8 = 2u8; x = 3; x += y; x -= 1; x *= 2; x /= 3; x %= 4; }"
        ),
        "fn main() { let x = 1; let y: uint8 = 2u8; x = 3; x += y; x -= 1; x *= 2; x /= 3; x %= 4; }"
    );
}

#[test]
fn parses_control_flow() {
    assert_eq!(
        parse_ok("fn main() { if a { f(); } elif b { g(); } elif c { } else { h(1, 2); } }"),
        "fn main() { if a { f(); } elif b { g(); } elif c {  } else { h(1, 2); } }"
    );
    assert_eq!(
        parse_ok("fn main() { while x < 3 { x += 1; if x == 2 { continue; } break; } }"),
        "fn main() { while (x < 3) { x += 1; if (x == 2) { continue; } break; } }"
    );
    assert_eq!(
        parse_ok("fn main() { for i in 0..n + 1 { print i; } for j in a..=b { } }"),
        "fn main() { for i in 0..(n + 1) { print i; } for j in a..=b {  } }"
    );
}

#[test]
fn parses_literals_names_and_calls() {
    assert_eq!(expr_ok("42"), "42");
    assert_eq!(expr_ok("42u8 + 1i64"), "(42u8 + 1i64)");
    assert_eq!(expr_ok("true || false"), "(true || false)");
    assert_eq!(expr_ok("f() + g(x, 1 + 2)"), "(f() + g(x, (1 + 2)))");
}

#[test]
fn multiplication_binds_tighter_than_addition() {
    assert_eq!(expr_ok("1 + 2 * 3"), "(1 + (2 * 3))");
    assert_eq!(expr_ok("1 * 2 - 3 / 4 % 5"), "((1 * 2) - ((3 / 4) % 5))");
}

#[test]
fn binary_operators_are_left_associative() {
    assert_eq!(expr_ok("1 - 2 - 3"), "((1 - 2) - 3)");
    assert_eq!(expr_ok("8 / 4 / 2"), "((8 / 4) / 2)");
    assert_eq!(expr_ok("a && b && c"), "((a && b) && c)");
    assert_eq!(expr_ok("a || b || c"), "((a || b) || c)");
}

#[test]
fn unary_operators_bind_tighter_than_binary_operators() {
    assert_eq!(expr_ok("-2 + 3 * 4"), "((-2) + (3 * 4))");
    assert_eq!(expr_ok("2 * -3"), "(2 * (-3))");
    assert_eq!(expr_ok("1 - -1"), "(1 - (-1))");
    assert_eq!(expr_ok("!a && !!b"), "((!a) && (!(!b)))");
}

#[test]
fn unary_minus_can_be_repeated() {
    assert_eq!(expr_ok("--5"), "(-(-5))");
    assert_eq!(expr_ok("- -5"), "(-(-5))");
}

#[test]
fn comparisons_bind_looser_than_arithmetic_and_tighter_than_logic() {
    assert_eq!(expr_ok("a + 1 < b * 2"), "((a + 1) < (b * 2))");
    assert_eq!(
        expr_ok("a == b && c != d || e >= f"),
        "(((a == b) && (c != d)) || (e >= f))"
    );
    assert_eq!(expr_ok("a || b && c"), "(a || (b && c))");
    assert_eq!(expr_ok("(a < b) == (c > d)"), "([(a < b)] == [(c > d)])");
    assert_eq!(expr_ok("a <= b"), "(a <= b)");
}

#[test]
fn conversions_bind_between_unary_and_multiplicative_operators() {
    assert_eq!(expr_ok("-x as int64 * y"), "(((-x) as int64) * y)");
    assert_eq!(expr_ok("a * b as int64"), "(a * (b as int64))");
    assert_eq!(expr_ok("a as int8 as Meters"), "((a as int8) as Meters)");
    assert_eq!(expr_ok("a + b as bool"), "(a + (b as bool))");
}

#[test]
fn keeps_parentheses() {
    assert_eq!(expr_ok("(1 + 2) * 3"), "([(1 + 2)] * 3)");
    assert_eq!(expr_ok("-(1)"), "(-[1])");
}

#[test]
fn records_spans() {
    let source = "fn main() { let x = (1 + 2) * -3; }";
    let output = parse(source);
    let Item::Function(function) = &output.program.items[0] else {
        panic!("expected a function");
    };
    assert_eq!(function.name.span, Span::new(3, 7));
    assert_eq!(function.body.span, Span::new(10, source.len()));
    let stmt = &function.body.stmts[0];
    assert_eq!(stmt.span, Span::new(12, 33));
    let StmtKind::Let { name, init, .. } = &stmt.kind else {
        panic!("expected a declaration");
    };
    assert_eq!(name.span, Span::new(16, 17));
    assert_eq!(init.span, Span::new(20, 32));
    assert_eq!(output.program.end, Span::empty(source.len()));
}

#[test]
fn rejects_chained_comparisons() {
    assert_eq!(
        stmt_errors("print a < b < c;"),
        [("parse-chained-comparison", Span::new(12, 13))]
    );
    assert_eq!(
        stmt_errors("print a == b != c == d;"),
        [("parse-chained-comparison", Span::new(13, 15))]
    );
}

#[test]
fn rejects_else_if() {
    assert_eq!(
        stmt_errors("if a { } else if b { } print 1;"),
        [("parse-else-if", Span::new(14, 16))]
    );
}

#[test]
fn rejects_text_outside_definitions() {
    assert_eq!(errors("1 + 2"), [("parse-expected-item", Span::new(0, 1))]);
    assert_eq!(
        errors("let x = 1; fn main() { }"),
        [("parse-expected-item", Span::new(0, 3))]
    );
    assert_eq!(parse("let x = 1; fn main() { }").program.items.len(), 1);
}

#[test]
fn rejects_malformed_definitions() {
    assert_eq!(
        errors("fn () { }"),
        [("parse-expected-name", Span::new(3, 4))]
    );
    assert_eq!(
        errors("fn f"),
        [("parse-expected-token-eof", Span::empty(4))]
    );
    assert_eq!(
        errors("fn f(a int) { }"),
        [("parse-expected-token", Span::new(7, 10))]
    );
    assert_eq!(
        errors("fn f(a: int,) { }"),
        [("parse-expected-name", Span::new(12, 13))]
    );
    assert_eq!(
        errors("fn f() -> { }"),
        [("parse-expected-type", Span::new(10, 11))]
    );
    assert_eq!(
        errors("fn f() -> int"),
        [("parse-expected-token-eof", Span::empty(13))]
    );
    assert_eq!(
        errors("type T = ;"),
        [("parse-expected-type", Span::new(9, 10))]
    );
    assert_eq!(
        errors("type T = int"),
        [("parse-expected-token-eof", Span::empty(12))]
    );
    assert_eq!(
        errors("type int = int8;"),
        [("parse-expected-name", Span::new(5, 8))]
    );
}

#[test]
fn names_the_expected_token() {
    let output = parse("fn f(a int) { }");
    assert_eq!(
        output.diagnostics[0].args,
        [("found", "int".to_owned()), ("expected", ":".to_owned())]
    );
    let output = parse("fn f");
    assert_eq!(output.diagnostics[0].args, [("expected", "(".to_owned())]);
}

#[test]
fn rejects_keywords_as_names() {
    assert_eq!(
        stmt_errors("let int = 1;"),
        [("parse-expected-name", Span::new(4, 7))]
    );
    assert_eq!(
        stmt_errors("let while = 1;"),
        [("parse-expected-name", Span::new(4, 9))]
    );
    assert_eq!(
        stmt_errors("print bool;"),
        [("parse-expected-expression", Span::new(6, 10))]
    );
}

#[test]
fn rejects_a_missing_operand() {
    assert_eq!(
        stmt_errors("print 1 + ;"),
        [("parse-expected-expression", Span::new(10, 11))]
    );
    assert_eq!(
        stmt_errors("print 1 + * 2;"),
        [("parse-expected-expression", Span::new(10, 11))]
    );
    assert_eq!(
        show_program(&parse("fn main() { print 1 + * 2; }").program),
        "fn main() { print (1 + (? * 2)); }"
    );
}

#[test]
fn rejects_unbalanced_parentheses() {
    assert_eq!(
        stmt_errors("print (1 + 2;"),
        [("parse-expected-token", Span::new(12, 13))]
    );
    assert_eq!(
        stmt_errors("print 1 + 2);"),
        [("parse-expected-token", Span::new(11, 12))]
    );
    assert_eq!(
        stmt_errors("print ();"),
        [("parse-expected-expression", Span::new(7, 8))]
    );
    assert_eq!(
        stmt_errors("print f(1, 2;"),
        [("parse-expected-token", Span::new(12, 13))]
    );
}

#[test]
fn rejects_a_trailing_comma_in_arguments() {
    assert_eq!(
        stmt_errors("f(1, 2,);"),
        [("parse-expected-expression", Span::new(7, 8))]
    );
}

#[test]
fn rejects_missing_semicolons_and_braces() {
    assert_eq!(
        stmt_errors("print 1"),
        [("parse-expected-token", Span::new(8, 9))]
    );
    assert_eq!(
        stmt_errors("if a print 1;"),
        [("parse-expected-token", Span::new(5, 10))]
    );
    assert_eq!(
        errors("fn main() { print 1;"),
        [("parse-expected-token-eof", Span::empty(20))]
    );
    assert_eq!(
        stmt_errors("for i in 0 { }"),
        [("parse-expected-token", Span::new(11, 12))]
    );
    assert_eq!(
        stmt_errors("let x 1;"),
        [("parse-expected-token", Span::new(6, 7))]
    );
}

#[test]
fn rejects_assignments_to_anything_but_a_variable() {
    assert_eq!(
        stmt_errors("1 = 2; f() += 1; (x) = 3;"),
        [
            ("parse-invalid-assignment-target", Span::new(0, 1)),
            ("parse-invalid-assignment-target", Span::new(7, 10)),
            ("parse-invalid-assignment-target", Span::new(17, 20)),
        ]
    );
}

#[test]
fn continues_after_a_statement_that_could_not_be_parsed() {
    let output = parse("fn main() { let = 1; print 2; let y 3; print 4; }");
    let ids: Vec<&str> = output
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.id)
        .collect();
    assert_eq!(ids, ["parse-expected-name", "parse-expected-token"]);
    assert_eq!(
        show_program(&output.program),
        "fn main() { print 2; print 4; }"
    );
}

#[test]
fn continues_with_the_next_definition_after_a_missing_brace() {
    let output = parse("fn f() { print 1; fn g() { } type T = int;");
    assert_eq!(
        errors("fn f() { print 1; fn g() { } type T = int;"),
        [("parse-expected-token", Span::new(18, 20))]
    );
    assert_eq!(output.program.items.len(), 3);
}

#[test]
fn reports_several_errors() {
    assert_eq!(
        stmt_errors("print (1 + ) * 2; print 3 +;"),
        [
            ("parse-expected-expression", Span::new(11, 12)),
            ("parse-expected-expression", Span::new(27, 28)),
        ]
    );
}

#[test]
fn includes_lexical_errors() {
    assert_eq!(
        stmt_errors("print 1 + $ 2;"),
        [("lex-unknown-token", Span::new(10, 11))]
    );
    assert_eq!(
        stmt_errors("print 1 $ 2;"),
        [
            ("lex-unknown-token", Span::new(8, 9)),
            ("parse-expected-token", Span::new(10, 11)),
        ]
    );
    assert_eq!(
        stmt_errors("print 007;"),
        [("lex-leading-zero", Span::new(6, 9))]
    );
    assert_eq!(
        stmt_errors("print 1int8 + 2;"),
        [("lex-invalid-suffix", Span::new(7, 11))]
    );
}
