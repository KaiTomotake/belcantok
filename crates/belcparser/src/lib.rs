pub mod ast;

lalrpop_util::lalrpop_mod!(
    #[rustfmt::skip]
    pub grammar
);

use lalrpop_util::ParseError;

pub type Error = ParseError<usize, String, &'static str>;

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
            let mut depth = 0;
            loop {
                if i >= bytes.len() {
                    return Err(ParseError::User {
                        error: "Unterminated block comment.",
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
