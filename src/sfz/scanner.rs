//
//! Scan SFZ sections and assignments, borrowing names and values from the source.
//

use super::{Header, Opcode};
use devela::{TextRange, TextScanner};

#[derive(Debug, PartialEq)]
pub(crate) enum SfzToken {
    Header(Header),
    Opcode(Opcode),
    Error,
}

pub(crate) struct SfzScanner<'a> {
    input: TextScanner<'a>,
    span: TextRange,
}

impl SfzToken {
    pub(crate) fn lexer(source: &str) -> SfzScanner<'_> {
        let input = TextScanner::new(source);
        SfzScanner { span: input.range_from(input.mark()), input }
    }
}

impl Iterator for SfzScanner<'_> {
    type Item = SfzToken;

    fn next(&mut self) -> Option<Self::Item> {
        let s = &mut self.input;
        loop {
            s.skip_ascii_ws();
            if !s.eat_bytes(b"//") {
                break;
            }
            let _ = s.take_until_eol();
        }
        let start = s.mark();
        let token = match s.peek_byte()? {
            b'<' => {
                let _ = s.skip_byte();
                let name = s.take_ascii_ident();
                if s.eat_byte(b'>') {
                    name.and_then(|r| s.slice_str(r))
                        .and_then(Header::parse_header)
                        .map(SfzToken::Header)
                } else {
                    None
                }
            }
            _ => assignment(s).map(SfzToken::Opcode),
        };
        self.span = s.range_from(start);
        Some(token.unwrap_or(SfzToken::Error))
    }
}

fn assignment(s: &mut TextScanner<'_>) -> Option<Opcode> {
    let Some(name) = s.take_ascii_ident() else {
        // Consume an unrecognized word, including any multibyte characters.
        take_word(s);
        return None;
    };
    if !s.eat_byte(b'=') {
        take_word(s);
        return None;
    }
    let name = s.slice_str(name)?;
    let start = s.mark();
    take_word(s);
    if matches!(name, "sample" | "default_path" | "group_label" | "sw_label") {
        while matches!(s.peek_byte(), Some(b' ' | b'\t')) {
            let end = s.mark();
            s.skip_ascii_hws();
            if boundary(s) || starts_assignment(s) {
                assert!(s.restore(end));
                break;
            }
            take_word(s);
        }
    }
    let value = s.slice_str(s.range_from(start))?.trim();
    if value.is_empty() {
        return None;
    }
    Opcode::parse_opcode(name, value)
}

fn boundary(s: &TextScanner<'_>) -> bool {
    s.peek_byte().is_none_or(|b| b.is_ascii_whitespace() || b == b'<')
        || s.rest().starts_with(b"//")
}

fn take_word(s: &mut TextScanner<'_>) {
    while !boundary(s) {
        let _ = s.skip_byte();
    }
}

// Probe syntax, including unknown opcodes, independently of the supported opcode set.
fn starts_assignment(s: &mut TextScanner<'_>) -> bool {
    let start = s.mark();
    let found = s.take_ascii_ident().is_some() && s.eat_byte(b'=');
    assert!(s.restore(start));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_exclude_trivia_and_preserve_utf8() {
        let mut lex = SfzToken::lexer("// <group>\r\n<REGION> sample=ñ.v2 soft.wav  lovel=2// end");
        for expected in ["<REGION>", "sample=ñ.v2 soft.wav", "lovel=2"] {
            assert_ne!(lex.next(), Some(SfzToken::Error));
            assert_eq!(lex.input.slice_str(lex.span), Some(expected));
        }
        assert_eq!(lex.next(), None);
    }
}
