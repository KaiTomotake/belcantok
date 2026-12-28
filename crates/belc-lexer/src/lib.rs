//! Lexical analysis for the Belcantok language.
//!
//! [`lex`] splits a source text into [`Token`]s. Characters that cannot start
//! a token are reported and skipped, so that later stages can still analyze
//! the rest of the text.

use belc_diag::{Diagnostic, Span};

/// The byte order mark, ignored at the very beginning of a source text.
const BYTE_ORDER_MARK: char = '\u{FEFF}';

/// The kind of a [`Token`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// A decimal integer literal, such as `42`.
    Int,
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
    /// `(`
    LParen,
    /// `)`
    RParen,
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
        let kind = match c {
            '0'..='9' => {
                position += length_while(&source[position..], |c| c.is_ascii_digit());
                let literal = &source[start..position];
                if literal.len() > 1 && literal.starts_with('0') {
                    diagnostics.push(
                        Diagnostic::error("lex-leading-zero")
                            .with_arg("literal", literal)
                            .with_span(Span::new(start, position)),
                    );
                }
                TokenKind::Int
            }
            _ => match punctuation(c) {
                Some(kind) => {
                    position += c.len_utf8();
                    kind
                }
                None => {
                    position += length_while(&source[position..], |c| !starts_token_or_space(c));
                    diagnostics.push(
                        Diagnostic::error("lex-unknown-token")
                            .with_arg("text", &source[start..position])
                            .with_span(Span::new(start, position)),
                    );
                    continue;
                }
            },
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

/// Returns the token kind of a punctuation character.
fn punctuation(c: char) -> Option<TokenKind> {
    match c {
        '+' => Some(TokenKind::Plus),
        '-' => Some(TokenKind::Minus),
        '*' => Some(TokenKind::Star),
        '/' => Some(TokenKind::Slash),
        '%' => Some(TokenKind::Percent),
        '(' => Some(TokenKind::LParen),
        ')' => Some(TokenKind::RParen),
        _ => None,
    }
}

/// Returns whether `c` is white space or can start a token.
fn starts_token_or_space(c: char) -> bool {
    is_pattern_white_space(c) || c.is_ascii_digit() || punctuation(c).is_some()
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
    fn lexes_every_kind_of_token() {
        use TokenKind::*;
        assert_eq!(
            kinds("12+-*/%()"),
            [Int, Plus, Minus, Star, Slash, Percent, LParen, RParen, Eof]
        );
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
        let output = lex("1 + abc$ 2");
        assert_eq!(
            output.diagnostics,
            [Diagnostic::error("lex-unknown-token")
                .with_arg("text", "abc$")
                .with_span(Span::new(4, 8))]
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
