//! Lexer and parser: source text to a small syntax tree.
//!
//! F03 covers the smallest piece, top-level staff lines such as `melody: C4/1`.
//! Headers, blocks and the lexical error codes arrive with later features; until
//! then anything outside the subset gets an "arrives later" error, never a guess.

use crate::Diagnostic;
use zy_ir::{Letter, Span};

/// A note exactly as written: carried parts stay `None` here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteSyntax {
    pub letter: Letter,
    /// The written accidental, as an alteration (`=` is 0).
    pub accidental: Option<i8>,
    pub octave: Option<i8>,
    /// Base and dots.
    pub length: Option<(u8, u8)>,
    pub span: Span,
}

/// `name: bar | bar | …`, one line of source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffLine {
    pub staff: String,
    pub staff_span: Span,
    pub bars: Vec<Vec<NoteSyntax>>,
}

/// The whole file. Only top-level staff lines exist so far.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct File {
    pub lines: Vec<StaffLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Note(NoteSyntax),
    Name(String),
    Colon,
    Pipe,
    Newline,
    Other(String),
}

/// Parses the source. Returns the tree and every error found.
pub fn parse(source: &str) -> (File, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let toks = lex(source, &mut diags);
    let mut file = File::default();
    let mut i = 0;
    while i < toks.len() {
        let (tok, span) = &toks[i];
        match tok {
            Tok::Newline => i += 1,
            Tok::Name(name) if matches!(toks.get(i + 1), Some((Tok::Colon, _))) => {
                let mut line = StaffLine {
                    staff: name.clone(),
                    staff_span: *span,
                    bars: vec![Vec::new()],
                };
                i += 2;
                while i < toks.len() && toks[i].0 != Tok::Newline {
                    match &toks[i].0 {
                        Tok::Note(n) => line.bars.last_mut().expect("one bar").push(n.clone()),
                        Tok::Pipe => line.bars.push(Vec::new()),
                        _ => diags.push(not_yet(source, toks[i].1, "this is not a note")),
                    }
                    i += 1;
                }
                // A closing `|` at the end of a line ends the last bar; it does not open a new one.
                if line.bars.len() > 1 && line.bars.last().is_some_and(Vec::is_empty) {
                    line.bars.pop();
                }
                file.lines.push(line);
            }
            _ => {
                diags.push(not_yet(
                    source,
                    *span,
                    "only staff lines such as `melody: C4/1` are supported so far",
                ));
                // Skip to the next line.
                while i < toks.len() && toks[i].0 != Tok::Newline {
                    i += 1;
                }
            }
        }
    }
    (file, diags)
}

fn not_yet(source: &str, span: Span, message: &str) -> Diagnostic {
    crate::error(source, "E0000", span, message.to_string(), None)
}

fn lex(source: &str, diags: &mut Vec<Diagnostic>) -> Vec<(Tok, Span)> {
    let bytes = source.as_bytes();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        let start = i;
        let span = |end: usize| Span {
            start: start as u32,
            end: end as u32,
        };
        match c {
            b' ' | b'\t' | b'\r' => i += 1,
            b'\n' => {
                toks.push((Tok::Newline, span(i + 1)));
                i += 1;
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b':' => {
                toks.push((Tok::Colon, span(i + 1)));
                i += 1;
            }
            b'|' => {
                toks.push((Tok::Pipe, span(i + 1)));
                i += 1;
            }
            b'a'..=b'z' => {
                while i < bytes.len()
                    && (bytes[i].is_ascii_lowercase()
                        || bytes[i].is_ascii_digit()
                        || bytes[i] == b'-')
                {
                    i += 1;
                }
                toks.push((Tok::Name(source[start..i].to_string()), span(i)));
            }
            _ => {
                // A word: everything up to whitespace or punctuation.
                while i < bytes.len()
                    && !matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n' | b':' | b'|')
                {
                    i += 1;
                }
                let word = &source[start..i];
                match note(word, span(i)) {
                    Some(n) => toks.push((Tok::Note(n), span(i))),
                    None => {
                        diags.push(not_yet(source, span(i), &format!("`{word}` is not a note")));
                        toks.push((Tok::Other(word.to_string()), span(i)));
                    }
                }
            }
        }
    }
    toks
}

/// Reads a whole word as `NOTE = LETTER [ACCIDENTAL] [OCTAVE] [LENGTH]`, or None.
fn note(word: &str, span: Span) -> Option<NoteSyntax> {
    let mut rest = word;
    let letter = match rest.as_bytes().first()? {
        b'A' => Letter::A,
        b'B' => Letter::B,
        b'C' => Letter::C,
        b'D' => Letter::D,
        b'E' => Letter::E,
        b'F' => Letter::F,
        b'G' => Letter::G,
        _ => return None,
    };
    rest = &rest[1..];
    let accidental = [("##", 2), ("#", 1), ("bb", -2), ("b", -1), ("=", 0)]
        .iter()
        .find(|(sign, _)| rest.starts_with(sign))
        .map(|&(sign, alter)| {
            rest = &rest[sign.len()..];
            alter
        });
    let octave = match rest.as_bytes().first() {
        Some(d @ b'0'..=b'9') => {
            rest = &rest[1..];
            Some((d - b'0') as i8)
        }
        _ => None,
    };
    let length = match rest.strip_prefix('/') {
        Some(after) => {
            let digits = after.bytes().take_while(u8::is_ascii_digit).count();
            let base: u8 = after[..digits].parse().ok()?;
            if !matches!(base, 1 | 2 | 4 | 8 | 16 | 32 | 64) {
                return None;
            }
            let dots = &after[digits..];
            if dots.len() > 2 || dots.bytes().any(|b| b != b'.') {
                return None;
            }
            rest = "";
            Some((base, dots.len() as u8))
        }
        None => None,
    };
    rest.is_empty().then_some(NoteSyntax {
        letter,
        accidental,
        octave,
        length,
        span,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_full_note() {
        let n = note("Bb3/8..", Span { start: 0, end: 7 }).unwrap();
        assert_eq!(n.letter, Letter::B);
        assert_eq!(n.accidental, Some(-1));
        assert_eq!(n.octave, Some(3));
        assert_eq!(n.length, Some((8, 2)));
    }

    #[test]
    fn rejects_bad_notes() {
        let s = Span { start: 0, end: 0 };
        assert!(note("C4/3", s).is_none());
        assert!(note("C4/4...", s).is_none());
        assert!(note("H4/1", s).is_none());
    }

    #[test]
    fn parses_a_staff_line_with_bars() {
        let (file, diags) = parse("melody: C4/2 D4/2 | E4/1 |\n");
        assert!(diags.is_empty());
        assert_eq!(file.lines.len(), 1);
        assert_eq!(file.lines[0].staff, "melody");
        assert_eq!(file.lines[0].bars.len(), 2);
    }
}
