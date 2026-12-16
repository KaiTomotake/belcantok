pub mod ast;

lalrpop_util::lalrpop_mod!(
    #[rustfmt::skip]
    pub grammar
);

use lalrpop_util::ParseError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserError {
    pub message: &'static str,
    pub span: ast::Span,
}

pub type Error = ParseError<usize, String, UserError>;

pub fn parse(src: &str) -> Result<ast::Program, Error> {
    let src = strip_block_comments(src)?;
    grammar::ProgramParser::new()
        .parse(&src)
        .map_err(|e| e.map_token(|t| t.1.to_string()))
}

fn strip_block_comments(src: &str) -> Result<String, Error> {
    let bytes = src.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' && bytes[i] != b'\r' {
                i += 1;
            }
        } else if bytes[i..].starts_with(b"/*") {
            let start = i;
            let mut depth = 0;
            loop {
                if i >= bytes.len() {
                    return Err(ParseError::User {
                        error: UserError {
                            message: "Unterminated block comment.",
                            span: ast::Span {
                                start,
                                end: bytes.len(),
                            },
                        },
                    });
                }
                let len = if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    2
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    2
                } else {
                    1
                };
                for b in &mut out[i..i + len] {
                    if *b != b'\n' && *b != b'\r' {
                        *b = b' ';
                    }
                }
                i += len;
                if depth == 0 {
                    break;
                }
            }
        } else {
            i += 1;
        }
    }
    Ok(String::from_utf8(out).expect("valid UTF-8"))
}

fn parse_int<T>(
    s: &str,
    radix: u32,
    start: usize,
    end: usize,
) -> Result<ast::Expr, ParseError<usize, T, UserError>> {
    match u64::from_str_radix(&s.replace('_', ""), radix) {
        Ok(value) => Ok(ast::Spanned::new(ast::ExprKind::Int(value), start, end)),
        Err(_) => Err(ParseError::User {
            error: UserError {
                message: "Number too large.",
                span: ast::Span { start, end },
            },
        }),
    }
}
