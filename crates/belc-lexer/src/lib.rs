//! Lexical analysis for the Belcantok language.
//!
//! [`lex`] splits a source text into [`Token`]s. Characters that cannot start
//! a token are reported and skipped, so that later stages can still analyze
//! the rest of the text.

use belc_ast::IntType;
use belc_diag::{Diagnostic, Span};

/// The byte order mark, ignored at the very beginning of a source text.
const BYTE_ORDER_MARK: char = '\u{FEFF}';

/// The kind of a [`Token`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// A decimal integer literal with its optional suffix, such as `42` or
    /// `42u8`.
    Int,
    /// A name that is not a keyword, such as `x`.
    Ident,
    /// `as`
    As,
    /// `bool`
    Bool,
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `elif`
    Elif,
    /// `else`
    Else,
    /// `false`
    False,
    /// `fn`
    Fn,
    /// `for`
    For,
    /// `if`
    If,
    /// `in`
    In,
    /// The name of a built-in integer type, such as `int` or `uint8`.
    IntType(IntType),
    /// `let`
    Let,
    /// `print`
    Print,
    /// `return`
    Return,
    /// `true`
    True,
    /// `type`
    Type,
    /// `while`
    While,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `=`
    Assign,
    /// `+=`
    PlusAssign,
    /// `-=`
    MinusAssign,
    /// `*=`
    StarAssign,
    /// `/=`
    SlashAssign,
    /// `%=`
    PercentAssign,
    /// `==`
    EqEq,
    /// `!=`
    NotEq,
    /// `<`
    Lt,
    /// `<=`
    LtEq,
    /// `>`
    Gt,
    /// `>=`
    GtEq,
    /// `&&`
    AndAnd,
    /// `||`
    OrOr,
    /// `!`
    Bang,
    /// `->`
    Arrow,
    /// `..`
    DotDot,
    /// `..=`
    DotDotEq,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `,`
    Comma,
    /// `:`
    Colon,
    /// `;`
    Semicolon,
    /// The end of the input.
    Eof,
}

/// A lexical unit of a source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    /// What the token is.
    pub kind: TokenKind,
    /// Where the token is in the source text.
    pub span: Span,
}

/// The result of [`lex`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexOutput {
    /// The tokens of the source text, always ending with [`TokenKind::Eof`].
    pub tokens: Vec<Token>,
    /// The errors found while lexing.
    pub diagnostics: Vec<Diagnostic>,
}

/// The punctuation tokens. A token that is a prefix of another one comes
/// after it, so that the longest token is found first.
const PUNCTUATION: [(&str, TokenKind); 30] = [
    ("..=", TokenKind::DotDotEq),
    ("..", TokenKind::DotDot),
    ("->", TokenKind::Arrow),
    ("+=", TokenKind::PlusAssign),
    ("-=", TokenKind::MinusAssign),
    ("*=", TokenKind::StarAssign),
    ("/=", TokenKind::SlashAssign),
    ("%=", TokenKind::PercentAssign),
    ("==", TokenKind::EqEq),
    ("!=", TokenKind::NotEq),
    ("<=", TokenKind::LtEq),
    (">=", TokenKind::GtEq),
    ("&&", TokenKind::AndAnd),
    ("||", TokenKind::OrOr),
    ("+", TokenKind::Plus),
    ("-", TokenKind::Minus),
    ("*", TokenKind::Star),
    ("/", TokenKind::Slash),
    ("%", TokenKind::Percent),
    ("=", TokenKind::Assign),
    ("<", TokenKind::Lt),
    (">", TokenKind::Gt),
    ("!", TokenKind::Bang),
    ("(", TokenKind::LParen),
    (")", TokenKind::RParen),
    ("{", TokenKind::LBrace),
    ("}", TokenKind::RBrace),
    (",", TokenKind::Comma),
    (":", TokenKind::Colon),
    (";", TokenKind::Semicolon),
];

/// Returns the token kind of `word` if it is a keyword.
pub fn keyword(word: &str) -> Option<TokenKind> {
    Some(match word {
        "as" => TokenKind::As,
        "bool" => TokenKind::Bool,
        "break" => TokenKind::Break,
        "continue" => TokenKind::Continue,
        "elif" => TokenKind::Elif,
        "else" => TokenKind::Else,
        "false" => TokenKind::False,
        "fn" => TokenKind::Fn,
        "for" => TokenKind::For,
        "if" => TokenKind::If,
        "in" => TokenKind::In,
        "int8" => TokenKind::IntType(IntType::I8),
        "int16" => TokenKind::IntType(IntType::I16),
        "int32" | "int" => TokenKind::IntType(IntType::I32),
        "int64" => TokenKind::IntType(IntType::I64),
        "uint8" => TokenKind::IntType(IntType::U8),
        "uint16" => TokenKind::IntType(IntType::U16),
        "uint32" | "uint" => TokenKind::IntType(IntType::U32),
        "uint64" => TokenKind::IntType(IntType::U64),
        "let" => TokenKind::Let,
        "print" => TokenKind::Print,
        "return" => TokenKind::Return,
        "true" => TokenKind::True,
        "type" => TokenKind::Type,
        "while" => TokenKind::While,
        _ => return None,
    })
}

/// Splits the text of an integer literal token into its digits and its
/// suffix, which is empty when the literal has none.
pub fn split_int_literal(text: &str) -> (&str, &str) {
    text.split_at(length_while(text, |c| c.is_ascii_digit()))
}

/// Splits `source` into tokens.
pub fn lex(source: &str) -> LexOutput {
    let mut tokens = Vec::new();
    let mut diagnostics = Vec::new();
    let mut position = if source.starts_with(BYTE_ORDER_MARK) {
        BYTE_ORDER_MARK.len_utf8()
    } else {
        0
    };

    while let Some(c) = source[position..].chars().next() {
        let start = position;
        if is_pattern_white_space(c) {
            position += c.len_utf8();
            continue;
        }
        let rest = &source[position..];
        let kind = if c.is_ascii_digit() {
            let digits = length_while(rest, |c| c.is_ascii_digit());
            position += digits + length_while(&rest[digits..], is_ident_continue);
            let literal = &source[start..position];
            let (digits, suffix) = split_int_literal(literal);
            if digits.len() > 1 && digits.starts_with('0') {
                diagnostics.push(
                    Diagnostic::error("lex-leading-zero")
                        .with_arg("literal", literal)
                        .with_span(Span::new(start, position)),
                );
            }
            if !suffix.is_empty() && IntType::from_suffix(suffix).is_none() {
                diagnostics.push(
                    Diagnostic::error("lex-invalid-suffix")
                        .with_arg("suffix", suffix)
                        .with_span(Span::new(start + digits.len(), position)),
                );
            }
            TokenKind::Int
        } else if is_ident_start(c) {
            position += length_while(rest, is_ident_continue);
            keyword(&source[start..position]).unwrap_or(TokenKind::Ident)
        } else if let Some((text, kind)) = punctuation(rest) {
            position += text.len();
            kind
        } else {
            position += c.len_utf8();
            position += unknown_run_length(&source[position..]);
            diagnostics.push(
                Diagnostic::error("lex-unknown-token")
                    .with_arg("text", &source[start..position])
                    .with_span(Span::new(start, position)),
            );
            continue;
        };
        tokens.push(Token {
            kind,
            span: Span::new(start, position),
        });
    }

    // The end of the input is located right after the last character that
    // is not white space, so that errors about it point at a visible place.
    let end = source[..position]
        .trim_end_matches(is_pattern_white_space)
        .len();
    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::empty(end),
    });
    LexOutput {
        tokens,
        diagnostics,
    }
}

/// Returns the punctuation token `text` starts with.
fn punctuation(text: &str) -> Option<(&'static str, TokenKind)> {
    PUNCTUATION
        .into_iter()
        .find(|(punctuation, _)| text.starts_with(punctuation))
}

/// Returns whether `c` can start a name.
fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// Returns whether `c` can continue a name.
fn is_ident_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Returns the length in bytes of the longest prefix of `text` in which no
/// white space and no token starts.
fn unknown_run_length(text: &str) -> usize {
    text.char_indices()
        .find(|&(index, c)| {
            is_pattern_white_space(c)
                || is_ident_continue(c)
                || punctuation(&text[index..]).is_some()
        })
        .map_or(text.len(), |(index, _)| index)
}

/// Returns the length in bytes of the longest prefix of `text` whose
/// characters all satisfy `predicate`.
fn length_while(text: &str, predicate: impl Fn(char) -> bool) -> usize {
    text.find(|c| !predicate(c)).unwrap_or(text.len())
}

/// Returns whether `c` has the Unicode `Pattern_White_Space` property.
fn is_pattern_white_space(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'
            ..='\u{000D}'
                | '\u{0020}'
                | '\u{0085}'
                | '\u{200E}'
                | '\u{200F}'
                | '\u{2028}'
                | '\u{2029}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        let output = lex(source);
        assert_eq!(output.diagnostics, []);
        output.tokens.into_iter().map(|token| token.kind).collect()
    }

    #[test]
    fn lexes_operators_and_punctuation() {
        use TokenKind::*;
        assert_eq!(
            kinds("12+-*/%(){},:;"),
            [
                Int, Plus, Minus, Star, Slash, Percent, LParen, RParen, LBrace, RBrace, Comma,
                Colon, Semicolon, Eof
            ]
        );
        assert_eq!(
            kinds("= == != < <= > >= && || ! -> .. ..="),
            [
                Assign, EqEq, NotEq, Lt, LtEq, Gt, GtEq, AndAnd, OrOr, Bang, Arrow, DotDot,
                DotDotEq, Eof
            ]
        );
        assert_eq!(
            kinds("+= -= *= /= %="),
            [
                PlusAssign,
                MinusAssign,
                StarAssign,
                SlashAssign,
                PercentAssign,
                Eof
            ]
        );
    }

    #[test]
    fn prefers_the_longest_token() {
        use TokenKind::*;
        assert_eq!(kinds("0..=9"), [Int, DotDotEq, Int, Eof]);
        assert_eq!(kinds("0..9"), [Int, DotDot, Int, Eof]);
        assert_eq!(kinds("a<=-1"), [Ident, LtEq, Minus, Int, Eof]);
        assert_eq!(kinds("a- >b"), [Ident, Minus, Gt, Ident, Eof]);
    }

    #[test]
    fn lexes_keywords_and_names() {
        use TokenKind::*;
        assert_eq!(
            kinds(
                "as break continue elif else false fn for if in let print return true type while"
            ),
            [
                As, Break, Continue, Elif, Else, False, Fn, For, If, In, Let, Print, Return, True,
                Type, While, Eof
            ]
        );
        assert_eq!(
            kinds("x _tmp1 iffy If letter"),
            [Ident, Ident, Ident, Ident, Ident, Eof]
        );
    }

    #[test]
    fn lexes_the_names_of_built_in_types() {
        use TokenKind::IntType as T;
        assert_eq!(
            kinds("int8 int16 int32 int64 uint8 uint16 uint32 uint64 int uint bool"),
            [
                T(IntType::I8),
                T(IntType::I16),
                T(IntType::I32),
                T(IntType::I64),
                T(IntType::U8),
                T(IntType::U16),
                T(IntType::U32),
                T(IntType::U64),
                T(IntType::I32),
                T(IntType::U32),
                TokenKind::Bool,
                TokenKind::Eof
            ]
        );
    }

    #[test]
    fn lexes_literal_suffixes_as_part_of_the_literal() {
        let output = lex("255u8 + 1i64");
        assert_eq!(output.diagnostics, []);
        assert_eq!(output.tokens[0].kind, TokenKind::Int);
        assert_eq!(output.tokens[0].span, Span::new(0, 5));
        assert_eq!(output.tokens[2].span, Span::new(8, 12));
        assert_eq!(split_int_literal("255u8"), ("255", "u8"));
        assert_eq!(split_int_literal("7"), ("7", ""));
    }

    #[test]
    fn rejects_unknown_literal_suffixes() {
        for (source, suffix) in [
            ("1int8", "int8"),
            ("1u", "u"),
            ("2x", "x"),
            ("3_000", "_000"),
        ] {
            let output = lex(source);
            assert_eq!(
                output.diagnostics,
                [Diagnostic::error("lex-invalid-suffix")
                    .with_arg("suffix", suffix)
                    .with_span(Span::new(1, source.len()))]
            );
            assert_eq!(output.tokens[0].kind, TokenKind::Int);
        }
    }

    #[test]
    fn records_spans() {
        let output = lex("10 + 2");
        let spans: Vec<Span> = output.tokens.iter().map(|token| token.span).collect();
        assert_eq!(
            spans,
            [
                Span::new(0, 2),
                Span::new(3, 4),
                Span::new(5, 6),
                Span::empty(6)
            ]
        );
    }

    #[test]
    fn locates_the_end_of_the_input_after_the_last_visible_character() {
        assert_eq!(lex("1 +\n\n").tokens[2].span, Span::empty(3));
        assert_eq!(lex(" \n").tokens[0].span, Span::empty(0));
    }

    #[test]
    fn skips_pattern_white_space() {
        use TokenKind::*;
        let source = "1\t\n\u{000B}\u{000C}\r \u{0085}\u{200E}\u{200F}\u{2028}\u{2029}2";
        assert_eq!(kinds(source), [Int, Int, Eof]);
    }

    #[test]
    fn rejects_white_space_outside_pattern_white_space() {
        let output = lex("1\u{3000}+ 2");
        assert_eq!(
            output.diagnostics,
            [Diagnostic::error("lex-unknown-token")
                .with_arg("text", "\u{3000}")
                .with_span(Span::new(1, 4))]
        );
        assert_eq!(output.tokens.len(), 4);
    }

    #[test]
    fn reports_a_run_of_unknown_characters_once() {
        let output = lex("1 + $#@ 2");
        assert_eq!(
            output.diagnostics,
            [Diagnostic::error("lex-unknown-token")
                .with_arg("text", "$#@")
                .with_span(Span::new(4, 7))]
        );
        assert_eq!(output.tokens.len(), 4);
    }

    #[test]
    fn ends_a_run_of_unknown_characters_where_a_token_starts() {
        let output = lex("$&&x");
        assert_eq!(
            output.diagnostics,
            [Diagnostic::error("lex-unknown-token")
                .with_arg("text", "$")
                .with_span(Span::new(0, 1))]
        );
        assert_eq!(output.tokens[0].kind, TokenKind::AndAnd);
    }

    #[test]
    fn rejects_half_of_a_two_character_operator() {
        for source in ["a & b", "a | b", "1.5"] {
            let output = lex(source);
            assert_eq!(output.diagnostics.len(), 1, "{source}");
            assert_eq!(output.diagnostics[0].id, "lex-unknown-token");
        }
    }

    #[test]
    fn rejects_characters_outside_ascii_in_names() {
        let output = lex("let 変数 = 1;");
        assert_eq!(
            output.diagnostics,
            [Diagnostic::error("lex-unknown-token")
                .with_arg("text", "変数")
                .with_span(Span::new(4, 10))]
        );
    }

    #[test]
    fn ignores_a_leading_byte_order_mark() {
        use TokenKind::*;
        assert_eq!(kinds("\u{FEFF}1"), [Int, Eof]);
        assert_eq!(lex("\u{FEFF}1").tokens[0].span, Span::new(3, 4));
    }

    #[test]
    fn rejects_a_byte_order_mark_elsewhere() {
        assert_eq!(lex("1 \u{FEFF}").diagnostics.len(), 1);
    }

    #[test]
    fn rejects_leading_zeros() {
        assert_eq!(kinds("0"), [TokenKind::Int, TokenKind::Eof]);
        assert_eq!(kinds("0u8"), [TokenKind::Int, TokenKind::Eof]);
        let output = lex("007");
        assert_eq!(
            output.diagnostics,
            [Diagnostic::error("lex-leading-zero")
                .with_arg("literal", "007")
                .with_span(Span::new(0, 3))]
        );
        assert_eq!(output.tokens[0].kind, TokenKind::Int);
    }
}
