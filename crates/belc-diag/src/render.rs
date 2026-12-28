use crate::{Diagnostic, SourceFile, Translator};

/// Renders `diagnostic` as text in the language of `translator`.
///
/// When the diagnostic points at a part of `source`, the output shows the
/// position and the line concerned:
///
/// ```text
/// error: division by zero
///  --> main.belc:1:1
///   |
/// 1 | 1 / 0
///   | ^^^^^
/// ```
///
/// The returned text ends with a line break.
pub fn render(
    diagnostic: &Diagnostic,
    source: Option<&SourceFile>,
    translator: &Translator,
) -> String {
    let mut output = format!(
        "{}: {}\n",
        translator.translate("label-error", &[]),
        translator.translate(diagnostic.id, &diagnostic.args),
    );
    if let (Some(span), Some(source)) = (diagnostic.span, source) {
        let start = clamp_to_char_boundary(&source.text, span.start);
        let end = clamp_to_char_boundary(&source.text, span.end).max(start);
        let line_start = source.text[..start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let line_end = source.text[start..]
            .find('\n')
            .map_or(source.text.len(), |index| start + index);
        let line = source.text[line_start..line_end].trim_end_matches('\r');
        let line_number = source.text[..line_start].matches('\n').count() + 1;
        let column = source.text[line_start..start].chars().count() + 1;
        let number = line_number.to_string();
        let gutter = " ".repeat(number.len());

        let before = &line[..(start - line_start).min(line.len())];
        let marked = &line[before.len()..(end - line_start).min(line.len())];
        let padding: String = before
            .chars()
            .flat_map(|c| {
                let fill = if c == '\t' { '\t' } else { ' ' };
                std::iter::repeat_n(fill, if c == '\t' { 1 } else { width(c) })
            })
            .collect();
        let carets = "^".repeat(marked.chars().map(width).sum::<usize>().max(1));

        output.push_str(&format!(
            "{gutter}--> {}:{line_number}:{column}\n",
            source.name
        ));
        output.push_str(&format!("{gutter} |\n"));
        output.push_str(&format!("{number} | {line}\n"));
        output.push_str(&format!("{gutter} | {padding}{carets}\n"));
    }
    output
}

/// Returns the largest char boundary of `text` that is not after `offset`.
fn clamp_to_char_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Returns the number of terminal columns `c` occupies.
///
/// This is an approximation of the East Asian Width property: characters in
/// the main wide and fullwidth ranges take two columns, control characters
/// and directional marks take none, and everything else takes one.
fn width(c: char) -> usize {
    match c as u32 {
        0x00..=0x1F | 0x7F..=0x9F | 0x200B..=0x200F | 0x2028..=0x202E | 0xFEFF => 0,
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F900..=0x1F9FF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lang, Span};

    fn translator() -> Translator {
        Translator::new(Lang::En, None)
    }

    #[test]
    fn renders_a_message_without_a_position() {
        let diagnostic = Diagnostic::error("sema-division-by-zero");
        assert_eq!(
            render(&diagnostic, None, &translator()),
            "error: division by zero\n"
        );
    }

    #[test]
    fn renders_the_source_line_and_marks_the_span() {
        let source = SourceFile::new("main.belc", "1 +\n  2 / 0\n");
        let diagnostic = Diagnostic::error("sema-division-by-zero").with_span(Span::new(6, 11));
        let expected = "\
error: division by zero
 --> main.belc:2:3
  |
2 |   2 / 0
  |   ^^^^^
";
        assert_eq!(render(&diagnostic, Some(&source), &translator()), expected);
    }

    #[test]
    fn marks_one_column_for_an_empty_span_at_the_end() {
        let source = SourceFile::new("main.belc", "1 +");
        let diagnostic =
            Diagnostic::error("parse-expected-expression-eof").with_span(Span::empty(3));
        let expected = "\
error: expected an expression, found the end of the input
 --> main.belc:1:4
  |
1 | 1 +
  |    ^
";
        assert_eq!(render(&diagnostic, Some(&source), &translator()), expected);
    }

    #[test]
    fn aligns_marks_after_wide_characters() {
        let source = SourceFile::new("main.belc", "１ + $");
        let diagnostic = Diagnostic::error("lex-unknown-token")
            .with_arg("text", "$")
            .with_span(Span::new(6, 7));
        let expected = "\
error: unknown token `$`
 --> main.belc:1:5
  |
1 | １ + $
  |      ^
";
        assert_eq!(render(&diagnostic, Some(&source), &translator()), expected);
    }

    #[test]
    fn widens_the_gutter_for_long_line_numbers() {
        let text = format!("{}1 / 0", "\n".repeat(9));
        let source = SourceFile::new("main.belc", text);
        let diagnostic = Diagnostic::error("sema-division-by-zero").with_span(Span::new(9, 14));
        let expected = "\
error: division by zero
  --> main.belc:10:1
   |
10 | 1 / 0
   | ^^^^^
";
        assert_eq!(render(&diagnostic, Some(&source), &translator()), expected);
    }
}
