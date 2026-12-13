use std::fmt::Write as _;

use crate::ast::*;

const UNARY_PRIORITY: u8 = 12;

fn priority(op: BinOp) -> (u8, u8) {
    use BinOp::*;
    match op {
        Or => (1, 1),
        And => (2, 2),
        Lt | Le | Gt | Ge | Eq | Ne => (3, 3),
        BOr => (4, 4),
        BXor => (5, 5),
        BAnd => (6, 6),
        Shl | Shr => (7, 7),
        Concat => (9, 8),
        Add | Sub => (10, 10),
        Mul | Div | IDiv | Mod => (11, 11),
        Pow => (14, 13),
    }
}

fn binop_str(op: BinOp) -> &'static str {
    use BinOp::*;
    match op {
        Add => "+",
        Sub => "-",
        Mul => "*",
        Div => "/",
        IDiv => "//",
        Pow => "^",
        Mod => "%",
        BAnd => "&",
        BXor => "~",
        BOr => "|",
        Shr => ">>",
        Shl => "<<",
        Concat => "..",
        Lt => "<",
        Le => "<=",
        Gt => ">",
        Ge => ">=",
        Eq => "==",
        Ne => "~=",
        And => "and",
        Or => "or",
    }
}

fn unop_str(op: UnOp) -> &'static str {
    match op {
        UnOp::Neg => "-",
        UnOp::Not => "not ",
        UnOp::Len => "#",
        UnOp::BNot => "~",
    }
}

fn right_priority(e: &Exp) -> u8 {
    match e {
        Exp::Binary { op, .. } => priority(*op).1,
        Exp::Unary { .. } => UNARY_PRIORITY,
        _ => u8::MAX,
    }
}

fn left_priority(e: &Exp) -> u8 {
    match e {
        Exp::Binary { op, .. } => priority(*op).0,
        _ => u8::MAX,
    }
}

fn starts_with_paren(p: &PrefixExp) -> bool {
    match p {
        PrefixExp::Paren(_) => true,
        PrefixExp::Var(Var::Name(_)) => false,
        PrefixExp::Var(Var::Index { table, .. }) | PrefixExp::Var(Var::Field { table, .. }) => {
            starts_with_paren(table)
        }
        PrefixExp::Call(c) => starts_with_paren(&c.callee),
    }
}

fn var_starts_with_paren(v: &Var) -> bool {
    match v {
        Var::Name(_) => false,
        Var::Index { table, .. } | Var::Field { table, .. } => starts_with_paren(table),
    }
}

pub fn format_chunk(chunk: &Chunk, indent: &str) -> String {
    let mut p = Printer {
        out: String::new(),
        indent,
        level: 0,
    };
    p.block(&chunk.block);
    p.out
}

struct Printer<'a> {
    out: String,
    indent: &'a str,
    level: usize,
}

impl Printer<'_> {
    fn line_start(&mut self) {
        for _ in 0..self.level {
            self.out.push_str(self.indent);
        }
    }

    fn block(&mut self, b: &Block) {
        for s in &b.stats {
            self.line_start();
            self.stat(s);
            self.out.push('\n');
        }
        if let Some(r) = &b.ret {
            self.line_start();
            self.out.push_str("return");
            if !r.values.is_empty() {
                self.out.push(' ');
                self.exp_list(&r.values);
            }
            if r.semicolon {
                self.out.push(';');
            }
            self.out.push('\n');
        }
    }

    fn nested(&mut self, b: &Block) {
        self.out.push('\n');
        self.level += 1;
        self.block(b);
        self.level -= 1;
        self.line_start();
    }

    fn stat(&mut self, s: &Stat) {
        match s {
            Stat::Empty => self.out.push(';'),
            Stat::Assign { targets, values } => {
                if targets.first().is_some_and(var_starts_with_paren) {
                    self.out.push(';');
                }
                for (i, v) in targets.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(", ");
                    }
                    self.var(v);
                }
                self.out.push_str(" = ");
                self.exp_list(values);
            }
            Stat::Call(c) => {
                if starts_with_paren(&c.callee) {
                    self.out.push(';');
                }
                self.call(c);
            }
            Stat::Label(n) => {
                let _ = write!(self.out, "::{n}::");
            }
            Stat::Break => self.out.push_str("break"),
            Stat::Goto(n) => {
                let _ = write!(self.out, "goto {n}");
            }
            Stat::Do(b) => {
                self.out.push_str("do");
                self.nested(b);
                self.out.push_str("end");
            }
            Stat::While { cond, body } => {
                self.out.push_str("while ");
                self.exp(cond);
                self.out.push_str(" do");
                self.nested(body);
                self.out.push_str("end");
            }
            Stat::Repeat { body, cond } => {
                self.out.push_str("repeat");
                self.nested(body);
                self.out.push_str("until ");
                self.exp(cond);
            }
            Stat::If {
                cond,
                then_block,
                elseifs,
                else_block,
            } => {
                self.out.push_str("if ");
                self.exp(cond);
                self.out.push_str(" then");
                self.nested(then_block);
                for (c, b) in elseifs {
                    self.out.push_str("elseif ");
                    self.exp(c);
                    self.out.push_str(" then");
                    self.nested(b);
                }
                if let Some(b) = else_block {
                    self.out.push_str("else");
                    self.nested(b);
                }
                self.out.push_str("end");
            }
            Stat::NumericFor {
                var,
                start,
                limit,
                step,
                body,
            } => {
                let _ = write!(self.out, "for {var} = ");
                self.exp(start);
                self.out.push_str(", ");
                self.exp(limit);
                if let Some(s) = step {
                    self.out.push_str(", ");
                    self.exp(s);
                }
                self.out.push_str(" do");
                self.nested(body);
                self.out.push_str("end");
            }
            Stat::GenericFor { vars, exprs, body } => {
                let _ = write!(self.out, "for {} in ", vars.join(", "));
                self.exp_list(exprs);
                self.out.push_str(" do");
                self.nested(body);
                self.out.push_str("end");
            }
            Stat::Function { name, body } => {
                let _ = write!(self.out, "function {}", name.base);
                for f in &name.fields {
                    let _ = write!(self.out, ".{f}");
                }
                if let Some(m) = &name.method {
                    let _ = write!(self.out, ":{m}");
                }
                self.func_body(body);
            }
            Stat::LocalFunction { name, body } => {
                let _ = write!(self.out, "local function {name}");
                self.func_body(body);
            }
            Stat::GlobalFunction { name, body } => {
                let _ = write!(self.out, "global function {name}");
                self.func_body(body);
            }
            Stat::Local { names, values } => {
                self.out.push_str("local");
                self.att_name_list(names, local_attrib_str);
                if !values.is_empty() {
                    self.out.push_str(" = ");
                    self.exp_list(values);
                }
            }
            Stat::Global { names, values } => {
                self.out.push_str("global");
                self.att_name_list(names, global_attrib_str);
                if !values.is_empty() {
                    self.out.push_str(" = ");
                    self.exp_list(values);
                }
            }
            Stat::GlobalAll { attrib } => {
                self.out.push_str("global ");
                if let Some(a) = attrib {
                    let _ = write!(self.out, "<{}> ", global_attrib_str(*a));
                }
                self.out.push('*');
            }
        }
    }

    fn att_name_list<A: Copy>(&mut self, list: &AttNameList<A>, attr: fn(A) -> &'static str) {
        if let Some(a) = list.prefix {
            let _ = write!(self.out, " <{}>", attr(a));
        }
        for (i, n) in list.names.iter().enumerate() {
            self.out.push_str(if i == 0 { " " } else { ", " });
            self.out.push_str(&n.name);
            if let Some(a) = n.attrib {
                let _ = write!(self.out, " <{}>", attr(a));
            }
        }
    }

    fn func_body(&mut self, f: &FuncBody) {
        self.out.push('(');
        let mut first = true;
        for n in &f.params.names {
            if !first {
                self.out.push_str(", ");
            }
            first = false;
            self.out.push_str(n);
        }
        if let Some(v) = &f.params.vararg {
            if !first {
                self.out.push_str(", ");
            }
            self.out.push_str("...");
            if let Some(n) = &v.name {
                self.out.push_str(n);
            }
        }
        self.out.push(')');
        self.nested(&f.body);
        self.out.push_str("end");
    }

    fn var(&mut self, v: &Var) {
        match v {
            Var::Name(n) => self.out.push_str(n),
            Var::Index { table, key } => {
                self.prefix(table);
                self.out.push('[');
                self.exp(key);
                self.out.push(']');
            }
            Var::Field { table, field } => {
                self.prefix(table);
                self.out.push('.');
                self.out.push_str(field);
            }
        }
    }

    fn prefix(&mut self, p: &PrefixExp) {
        match p {
            PrefixExp::Var(v) => self.var(v),
            PrefixExp::Call(c) => self.call(c),
            PrefixExp::Paren(e) => {
                self.out.push('(');
                self.exp(e);
                self.out.push(')');
            }
        }
    }

    fn call(&mut self, c: &FunctionCall) {
        self.prefix(&c.callee);
        if let Some(m) = &c.method {
            self.out.push(':');
            self.out.push_str(m);
        }
        match &c.args {
            Args::Parens(es) => {
                self.out.push('(');
                self.exp_list(es);
                self.out.push(')');
            }
            Args::Table(t) => self.table(t),
            Args::String(s) => self.string(s),
        }
    }

    fn exp_list(&mut self, es: &[Exp]) {
        for (i, e) in es.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.exp(e);
        }
    }

    fn exp_paren_if(&mut self, e: &Exp, paren: bool) {
        if paren {
            self.out.push('(');
            self.exp(e);
            self.out.push(')');
        } else {
            self.exp(e);
        }
    }

    fn exp(&mut self, e: &Exp) {
        match e {
            Exp::Nil => self.out.push_str("nil"),
            Exp::False => self.out.push_str("false"),
            Exp::True => self.out.push_str("true"),
            Exp::Number(n) => self.number(*n),
            Exp::String(s) => self.string(s),
            Exp::Vararg => self.out.push_str("..."),
            Exp::Function(f) => {
                self.out.push_str("function");
                self.func_body(f);
            }
            Exp::Prefix(p) => self.prefix(p),
            Exp::Table(t) => self.table(t),
            Exp::Binary { op, lhs, rhs } => {
                let (l, r) = priority(*op);
                self.exp_paren_if(lhs, right_priority(lhs) < l);
                let _ = write!(self.out, " {} ", binop_str(*op));
                self.exp_paren_if(rhs, left_priority(rhs) <= r);
            }
            Exp::Unary { op, operand } => {
                self.out.push_str(unop_str(*op));
                let pos = self.out.len();
                self.exp_paren_if(operand, left_priority(operand) <= UNARY_PRIORITY);
                if *op == UnOp::Neg && self.out[pos..].starts_with('-') {
                    self.out.insert(pos, ' ');
                }
            }
        }
    }

    fn number(&mut self, n: Numeral) {
        match n {
            Numeral::Integer(i) if i >= 0 => {
                let _ = write!(self.out, "{i}");
            }
            Numeral::Integer(i) => {
                let _ = write!(self.out, "0x{:X}", i as u64);
            }
            Numeral::Float(f) if f.is_nan() => self.out.push_str("(0/0)"),
            Numeral::Float(f) if f.is_infinite() => {
                self.out
                    .push_str(if f > 0.0 { "1e9999" } else { "(-1e9999)" });
            }
            Numeral::Float(f) if f.is_sign_negative() => {
                let _ = write!(self.out, "({f:?})");
            }
            Numeral::Float(f) => {
                let _ = write!(self.out, "{f:?}");
            }
        }
    }

    fn string(&mut self, s: &[u8]) {
        self.out.push('"');
        match std::str::from_utf8(s) {
            Ok(text) => {
                for c in text.chars() {
                    if c.is_ascii() {
                        self.escape_byte(c as u8);
                    } else {
                        self.out.push(c);
                    }
                }
            }
            Err(_) => {
                for &b in s {
                    self.escape_byte(b);
                }
            }
        }
        self.out.push('"');
    }

    fn escape_byte(&mut self, b: u8) {
        match b {
            b'\\' => self.out.push_str("\\\\"),
            b'"' => self.out.push_str("\\\""),
            b'\n' => self.out.push_str("\\n"),
            b'\r' => self.out.push_str("\\r"),
            b'\t' => self.out.push_str("\\t"),
            0x07 => self.out.push_str("\\a"),
            0x08 => self.out.push_str("\\b"),
            0x0B => self.out.push_str("\\v"),
            0x0C => self.out.push_str("\\f"),
            0x20..=0x7E => self.out.push(b as char),
            _ => {
                let _ = write!(self.out, "\\{b:03}");
            }
        }
    }

    fn table(&mut self, t: &TableConstructor) {
        if t.fields.is_empty() {
            self.out.push_str("{}");
            return;
        }
        self.out.push('{');
        for (i, f) in t.fields.iter().enumerate() {
            if i > 0 {
                let sep = t.seps.get(i - 1).copied().unwrap_or(FieldSep::Comma);
                self.out.push_str(sep_str(sep));
            }
            self.out.push(' ');
            match f {
                Field::Keyed { key, value } => {
                    self.out.push('[');
                    self.exp(key);
                    self.out.push_str("] = ");
                    self.exp(value);
                }
                Field::Named { name, value } => {
                    self.out.push_str(name);
                    self.out.push_str(" = ");
                    self.exp(value);
                }
                Field::Positional(e) => self.exp(e),
            }
        }
        if t.seps.len() >= t.fields.len() {
            self.out.push_str(sep_str(t.seps[t.fields.len() - 1]));
        }
        self.out.push_str(" }");
    }
}

fn sep_str(s: FieldSep) -> &'static str {
    match s {
        FieldSep::Comma => ",",
        FieldSep::Semicolon => ";",
    }
}

fn local_attrib_str(a: LocalAttrib) -> &'static str {
    match a {
        LocalAttrib::Const => "const",
        LocalAttrib::Close => "close",
    }
}

fn global_attrib_str(a: GlobalAttrib) -> &'static str {
    match a {
        GlobalAttrib::Const => "const",
    }
}
