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
                        Tok::Name(word) => {
                            diags.push(lowercase_note(source, word, toks[i].1).unwrap_or_else(
                                || not_yet(source, toks[i].1, &format!("`{word}` is not a note")),
                            ))
                        }
                        Tok::Other(_) => {} // already reported by the lexer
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

fn sub_span(span: Span, from: usize, to: usize) -> Span {
    Span {
        start: span.start + from as u32,
        end: span.start + to as u32,
    }
}

/// True for `WORD` characters: everything but whitespace and punctuation tokens.
fn in_word(b: u8) -> bool {
    !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b':' | b'|')
}

/// `NAME = lower { lower | digit } { "-" ( lower | digit ) { lower | digit } }`.
fn is_name(word: &str) -> bool {
    let b = word.as_bytes();
    b.first().is_some_and(u8::is_ascii_lowercase)
        && !b.ends_with(b"-")
        && !word.contains("--")
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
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
            _ => {
                while i < bytes.len() && in_word(bytes[i]) {
                    i += 1;
                }
                let word = &source[start..i];
                let tok = if is_name(word) {
                    Tok::Name(word.to_string())
                } else {
                    match note(word, span(i)) {
                        Ok(n) => Tok::Note(n),
                        Err(e) => {
                            diags.push(word_error(source, word, span(i), e));
                            Tok::Other(word.to_string())
                        }
                    }
                };
                toks.push((tok, span(i)));
            }
        }
    }
    toks
}

/// Why a word is not a note.
#[derive(Debug, Clone, PartialEq, Eq)]
enum NoteError {
    /// The first character is not a capital A to G.
    NotANote,
    /// The length part, from byte `at` to the end of the word, is not a length.
    Length { at: usize, help: &'static str },
    /// Something else is wrong with a word that starts like a note.
    Malformed,
}

/// The diagnostic for a word the lexer could not read.
fn word_error(source: &str, word: &str, span: Span, e: NoteError) -> Diagnostic {
    let first = word.chars().next().unwrap_or(' ');
    match e {
        NoteError::Length { at, help } => crate::error(
            source,
            "E0103",
            sub_span(span, at, word.len()),
            format!("`{}` is not a note length", &word[at..]),
            Some(help.into()),
        ),
        NoteError::NotANote if first.is_ascii_uppercase() => crate::error(
            source,
            "E0102",
            sub_span(span, 0, 1),
            format!("`{first}` is not a note letter"),
            Some(if first == 'H' {
                "in German notation H means B; Zhiyin uses A to G".into()
            } else {
                "note letters are A to G".into()
            }),
        ),
        NoteError::NotANote if first.is_ascii_lowercase() => lowercase_note(source, word, span)
            .unwrap_or_else(|| not_yet(source, span, &format!("`{word}` is not a name or a note"))),
        _ => not_yet(source, span, &format!("`{word}` is not a note")),
    }
}

/// E0101 when `word` would be a note with a capital letter: `bb4/4` is `Bb4/4`.
fn lowercase_note(source: &str, word: &str, span: Span) -> Option<Diagnostic> {
    if !matches!(word.as_bytes().first(), Some(b'a'..=b'g')) {
        return None;
    }
    let capital = word[..1].to_ascii_uppercase() + &word[1..];
    let n = note(&capital, span).ok()?;
    // Point at the pitch only (`bb4`), not the length.
    let pitch_end = capital.find('/').unwrap_or(capital.len());
    let shown = &capital[..pitch_end];
    let help = match n.accidental {
        Some(alter) => {
            let name = match alter {
                2 => "double-sharp",
                1 => "sharp",
                0 => "natural",
                -1 => "flat",
                _ => "double-flat",
            };
            format!("write {shown} ({}-{name})", n.letter.as_str())
        }
        None => format!("write {shown}"),
    };
    Some(crate::error(
        source,
        "E0101",
        sub_span(span, 0, pitch_end),
        "notes use capital letters".into(),
        Some(help),
    ))
}

/// Reads a whole word as `NOTE = LETTER [ACCIDENTAL] [OCTAVE] [LENGTH]`.
fn note(word: &str, span: Span) -> Result<NoteSyntax, NoteError> {
    let mut rest = word;
    let letter = match rest.as_bytes().first() {
        Some(b'A') => Letter::A,
        Some(b'B') => Letter::B,
        Some(b'C') => Letter::C,
        Some(b'D') => Letter::D,
        Some(b'E') => Letter::E,
        Some(b'F') => Letter::F,
        Some(b'G') => Letter::G,
        _ => return Err(NoteError::NotANote),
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
            let at = word.len() - rest.len();
            let digits = after.bytes().take_while(u8::is_ascii_digit).count();
            let base = after[..digits].parse::<u8>().ok();
            let dots = &after[digits..];
            if dots.bytes().any(|b| b != b'.') {
                return Err(NoteError::Malformed);
            }
            let base = match base {
                Some(b @ (1 | 2 | 4 | 8 | 16 | 32 | 64)) => b,
                _ => {
                    return Err(NoteError::Length {
                        at,
                        help: "lengths are 1, 2, 4, 8, 16, 32 or 64; tuplets arrive in 1.1",
                    });
                }
            };
            if dots.len() > 2 {
                return Err(NoteError::Length {
                    at,
                    help: "a length takes at most two dots",
                });
            }
            rest = "";
            Some((base, dots.len() as u8))
        }
        None => None,
    };
    if !rest.is_empty() {
        return Err(NoteError::Malformed);
    }
    Ok(NoteSyntax {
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
        assert!(matches!(
            note("C4/3", s),
            Err(NoteError::Length { at: 2, .. })
        ));
        assert!(matches!(
            note("C4/4...", s),
            Err(NoteError::Length { at: 2, .. })
        ));
        assert_eq!(note("H4/1", s), Err(NoteError::NotANote));
        assert_eq!(note("C4x", s), Err(NoteError::Malformed));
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
