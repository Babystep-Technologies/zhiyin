//! Lexer and parser: source text to a small syntax tree.
//!
//! So far: the header items `time` and `tempo`, then top-level staff lines such
//! as `melody: C4/1`. Other headers and blocks arrive with later features; until
//! then anything outside the subset gets an "arrives later" error, never a guess.

use crate::Diagnostic;
use zy_ir::{Letter, Span, TimeSig};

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

/// `block [range] { staff lines }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub keyword_span: Span,
    pub range: Option<BarRange>,
    pub lines: Vec<StaffLine>,
}

/// `1..8`, or `9` for one bar, as written after `block`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarRange {
    pub first: u32,
    pub last: u32,
    /// True when written as one number, `block 9`.
    pub single: bool,
    pub span: Span,
}

impl BarRange {
    /// The range as written: `1..3` or `9`.
    pub fn label(&self) -> String {
        if self.single {
            self.first.to_string()
        } else {
            format!("{}..{}", self.first, self.last)
        }
    }
}

/// The whole file: header items, then either top-level staff lines or blocks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct File {
    /// `time 3/4`; None means the default, 4/4.
    pub time: Option<TimeSig>,
    /// `tempo 100`, quarter notes per minute; None means the default, 120.
    pub tempo: Option<u32>,
    /// `part vc cello` lines, in order.
    pub parts: Vec<PartDecl>,
    /// Top-level staff lines, which form one implicit block (decision D1).
    pub lines: Vec<StaffLine>,
    /// Explicit blocks. A file has top-level lines or blocks, not both.
    pub blocks: Vec<Block>,
}

/// `part NAME NAME`: a part's name and its instrument, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartDecl {
    pub name: String,
    pub name_span: Span,
    pub instrument: String,
    pub instrument_span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Note(NoteSyntax),
    Name(String),
    Int(u32),
    Fraction(u32, u32),
    /// `1..8`
    Range(u32, u32),
    LBrace,
    RBrace,
    Colon,
    Pipe,
    Newline,
    Other(String),
}

/// Lengths a time signature's lower number may take.
const UNITS: [u32; 7] = [1, 2, 4, 8, 16, 32, 64];

/// Parses the source. Returns the tree and every error found.
pub fn parse(source: &str) -> (File, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let toks = lex(source, &mut diags);
    let mut file = File::default();
    let mut mixed_reported = false;
    let mut i = 0;
    while i < toks.len() {
        let (tok, span) = &toks[i];
        let colon_next = matches!(toks.get(i + 1), Some((Tok::Colon, _)));
        match tok {
            Tok::Newline => i += 1,
            Tok::Name(word)
                if matches!(word.as_str(), "time" | "tempo" | "part") && !colon_next =>
            {
                let end = line_end(&toks, i);
                if !file.lines.is_empty() || !file.blocks.is_empty() {
                    diags.push(not_yet(source, *span, "header lines come before the music"));
                } else {
                    diags.extend(header(source, &mut file, &toks[i..end]));
                }
                i = end;
            }
            Tok::Name(word) if word == "block" && !colon_next => {
                if !file.lines.is_empty() && !mixed_reported {
                    diags.push(mixed(source, *span));
                    mixed_reported = true;
                }
                let block = block(source, &toks, &mut i, &mut diags);
                file.blocks.push(block);
            }
            Tok::Name(_) if colon_next => {
                if !file.blocks.is_empty() && !mixed_reported {
                    diags.push(mixed(source, *span));
                    mixed_reported = true;
                }
                let line = staff_line(source, &toks, &mut i, &mut diags);
                file.lines.push(line);
            }
            _ => {
                diags.push(not_yet(
                    source,
                    *span,
                    "a line starts with a header item, `block` or a staff name",
                ));
                i = line_end(&toks, i);
            }
        }
    }
    (file, diags)
}

/// E0311: blocks and top-level staff lines in one file (decision D1).
fn mixed(source: &str, span: Span) -> Diagnostic {
    crate::error(
        source,
        "E0311",
        span,
        "a piece uses blocks or top-level staff lines, not both".into(),
        Some("put the first staff line in a block too".into()),
    )
}

/// The index of the newline ending the line that contains token `i`, or the end.
fn line_end(toks: &[(Tok, Span)], i: usize) -> usize {
    toks[i..]
        .iter()
        .position(|(t, _)| *t == Tok::Newline)
        .map_or(toks.len(), |n| i + n)
}

/// `block [range] "{" { NL } { staff_line } "}"`, starting at the `block` keyword.
/// Leaves `i` after the closing brace.
fn block(source: &str, toks: &[(Tok, Span)], i: &mut usize, diags: &mut Vec<Diagnostic>) -> Block {
    let keyword_span = toks[*i].1;
    *i += 1;
    let range = match toks.get(*i) {
        Some((Tok::Int(n), span)) => {
            *i += 1;
            Some(BarRange {
                first: *n,
                last: *n,
                single: true,
                span: *span,
            })
        }
        Some((Tok::Range(a, b), span)) => {
            *i += 1;
            Some(BarRange {
                first: *a,
                last: *b,
                single: false,
                span: *span,
            })
        }
        _ => None,
    };
    let mut block = Block {
        keyword_span,
        range,
        lines: Vec::new(),
    };
    // Without its `{`, still read the block's lines, so one mistake gives one error.
    let has_brace = matches!(toks.get(*i), Some((Tok::LBrace, _)));
    if has_brace {
        *i += 1;
    } else {
        diags.push(not_yet(
            source,
            keyword_span,
            "write a block as `block 1..2 {`, with its staff lines on the next lines",
        ));
        *i = line_end(toks, *i);
    }
    loop {
        match toks.get(*i) {
            None => {
                if has_brace {
                    diags.push(not_yet(
                        source,
                        keyword_span,
                        "this block has no closing `}`",
                    ));
                }
                return block;
            }
            Some((Tok::Newline, _)) => *i += 1,
            Some((Tok::RBrace, _)) => {
                *i += 1;
                break;
            }
            Some((Tok::Name(_), _)) if matches!(toks.get(*i + 1), Some((Tok::Colon, _))) => {
                let line = staff_line(source, toks, i, diags);
                block.lines.push(line);
            }
            Some((_, span)) => {
                diags.push(not_yet(
                    source,
                    *span,
                    "inside a block, each line is a staff line, such as `melody: C4/1`",
                ));
                *i = line_end(toks, *i);
            }
        }
    }
    // Nothing else may follow `}` on its line.
    if let Some((tok, span)) = toks.get(*i)
        && *tok != Tok::Newline
    {
        diags.push(not_yet(
            source,
            *span,
            "a block's closing `}` ends its line",
        ));
        *i = line_end(toks, *i);
    }
    block
}

/// `staff_ref ":" bar { "|" bar } [ "|" ]`, starting at the staff name. Stops
/// before the newline or a closing brace.
fn staff_line(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    diags: &mut Vec<Diagnostic>,
) -> StaffLine {
    let (Tok::Name(name), span) = &toks[*i] else {
        unreachable!("called on a staff name")
    };
    let mut line = StaffLine {
        staff: name.clone(),
        staff_span: *span,
        bars: vec![Vec::new()],
    };
    *i += 2;
    while let Some((tok, span)) = toks.get(*i) {
        match tok {
            Tok::Newline | Tok::RBrace => break,
            Tok::Note(n) => line.bars.last_mut().expect("one bar").push(n.clone()),
            Tok::Pipe => line.bars.push(Vec::new()),
            Tok::Name(word) => diags.push(
                lowercase_note(source, word, *span)
                    .unwrap_or_else(|| not_yet(source, *span, &format!("`{word}` is not a note"))),
            ),
            Tok::Other(_) => {} // already reported by the lexer
            _ => diags.push(not_yet(source, *span, "this is not a note")),
        }
        *i += 1;
    }
    // A closing `|` at the end of a line ends the last bar; it does not open a new one.
    if line.bars.len() > 1 && line.bars.last().is_some_and(Vec::is_empty) {
        line.bars.pop();
    }
    line
}

/// One header line, `time 3/4` or `tempo 100`, whose tokens start with the keyword.
fn header(source: &str, file: &mut File, line: &[(Tok, Span)]) -> Option<Diagnostic> {
    let (Tok::Name(keyword), key_span) = &line[0] else {
        unreachable!("called on a keyword")
    };
    let whole = Span {
        start: key_span.start,
        end: line.last().map_or(key_span.end, |(_, s)| s.end),
    };
    let err = |span: Span, message: String| Some(not_yet(source, span, &message));
    if keyword == "part" {
        return match line {
            [
                _,
                (Tok::Name(name), name_span),
                (Tok::Name(instrument), instrument_span),
            ] if is_name(name) && is_name(instrument) => {
                file.parts.push(PartDecl {
                    name: name.clone(),
                    name_span: *name_span,
                    instrument: instrument.clone(),
                    instrument_span: *instrument_span,
                });
                None
            }
            _ => err(
                whole,
                "write a part as its name and instrument, such as `part vc cello`".into(),
            ),
        };
    }
    let value = line.get(1);
    if line.len() > 2 {
        return err(line[2].1, format!("`{keyword}` takes one value"));
    }
    match (keyword.as_str(), value) {
        ("time", Some((Tok::Fraction(beats, unit), span))) => {
            if file.time.is_some() {
                return err(whole, "the time signature is already set".into());
            }
            if !(1..=64).contains(beats) || !UNITS.contains(unit) {
                return err(
                    *span,
                    format!(
                        "`{beats}/{unit}` is not a time signature: write 1 to 64 beats of 1, 2, 4, 8, 16, 32 or 64"
                    ),
                );
            }
            file.time = Some(TimeSig {
                beats: *beats as u8,
                unit: *unit as u8,
            });
            None
        }
        ("tempo", Some((Tok::Int(bpm), span))) => {
            if file.tempo.is_some() {
                return err(whole, "the tempo is already set".into());
            }
            // MIDI stores 60,000,000 / tempo in 24 bits, so 4 is the slowest it can hold.
            if !(4..=999).contains(bpm) {
                return err(
                    *span,
                    format!("tempo {bpm} is out of range: write 4 to 999 quarter notes per minute"),
                );
            }
            file.tempo = Some(*bpm);
            None
        }
        ("time", _) => err(
            whole,
            "write the time signature as a fraction, such as `time 3/4`".into(),
        ),
        _ => err(
            whole,
            "write the tempo as quarter notes per minute, such as `tempo 100`".into(),
        ),
    }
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
    !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b':' | b'|' | b'{' | b'}')
}

/// `NAME = lower { lower | digit } { "-" ( lower | digit ) { lower | digit } }`.
/// `NAME "." NAME`, a staff of a part: `pno.rh`.
fn is_staff_ref(word: &str) -> bool {
    word.split_once('.')
        .is_some_and(|(part, staff)| is_name(part) && is_name(staff))
}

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
            b'{' => {
                toks.push((Tok::LBrace, span(i + 1)));
                i += 1;
            }
            b'}' => {
                toks.push((Tok::RBrace, span(i + 1)));
                i += 1;
            }
            _ => {
                while i < bytes.len() && in_word(bytes[i]) {
                    i += 1;
                }
                let word = &source[start..i];
                let tok = if word.as_bytes()[0].is_ascii_digit() {
                    match number(word) {
                        Some(t) => t,
                        None => {
                            diags.push(not_yet(
                                source,
                                span(i),
                                &format!("`{word}` is not a number"),
                            ));
                            Tok::Other(word.to_string())
                        }
                    }
                } else if is_name(word) || is_staff_ref(word) {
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

/// `INT`, `FRACTION` (`INT "/" INT`) or a bar range (`INT ".." INT`), only outside notes.
fn number(word: &str) -> Option<Tok> {
    let int = |t: &str| {
        (!t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()))
            .then(|| t.parse::<u32>().ok())
            .flatten()
    };
    if let Some((a, b)) = word.split_once("..") {
        return Some(Tok::Range(int(a)?, int(b)?));
    }
    match word.split_once('/') {
        Some((n, d)) => Some(Tok::Fraction(int(n)?, int(d)?)),
        None => Some(Tok::Int(int(word)?)),
    }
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

    #[test]
    fn parses_headers() {
        let (file, diags) = parse("time 3/4\ntempo 100\nmelody: C4/2.\n");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(file.time, Some(TimeSig { beats: 3, unit: 4 }));
        assert_eq!(file.tempo, Some(100));
        // `time` is a keyword only where a statement starts: here it names a staff.
        let (file, _) = parse("time: C4/1\n");
        assert_eq!(file.lines[0].staff, "time");
    }

    #[test]
    fn parses_parts_and_staff_refs() {
        let (file, diags) = parse("part pno piano\npno.rh: C4/1\n");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(file.parts[0].name, "pno");
        assert_eq!(file.parts[0].instrument, "piano");
        assert_eq!(file.lines[0].staff, "pno.rh");
        for bad in ["part vc", "part vc cello extra", "part vc.x cello"] {
            let (_, diags) = parse(bad);
            assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
        }
    }

    #[test]
    fn parses_blocks() {
        let (file, diags) =
            parse("block 1..2 {\n  melody: C4/1 | D4/1\n}\nblock 3 {\n  melody: E4/1\n}\n");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(file.blocks.len(), 2);
        let r = file.blocks[0].range.unwrap();
        assert_eq!((r.first, r.last, r.label()), (1, 2, "1..2".to_string()));
        assert_eq!(file.blocks[1].range.unwrap().label(), "3");
        assert_eq!(file.blocks[0].lines[0].bars.len(), 2);
        // An unnumbered block, and `block:` as a staff name.
        let (file, diags) = parse("block {\n  melody: C4/1\n}\n");
        assert!(diags.is_empty() && file.blocks[0].range.is_none());
        let (file, _) = parse("block: C4/1\n");
        assert_eq!(file.lines[0].staff, "block");
    }

    #[test]
    fn rejects_bad_blocks() {
        for bad in [
            "block 1..2 {\n  melody: C4/1\n",
            "block 1\n  melody: C4/1\n}",
            "block 1 {\n  C4/1\n}",
            "block 1 {\n  melody: C4/1\n} x",
        ] {
            let (_, diags) = parse(bad);
            assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
        }
        let (_, diags) = parse("melody: C4/1\nblock 2 {\n  melody: D4/1\n}\n");
        assert_eq!(diags[0].code, "E0311");
        assert_eq!((diags[0].line, diags[0].column), (2, 1));
    }

    #[test]
    fn rejects_bad_headers() {
        for bad in [
            "time 3/5",
            "time 0/4",
            "tempo 0",
            "tempo 3",
            "time 4",
            "tempo 3/4",
            "time 3/4 4",
            "time 3/4\ntime 2/4",
        ] {
            let (_, diags) = parse(bad);
            assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
        }
        let (_, diags) = parse("melody: C4/1\ntempo 90\n");
        assert_eq!(diags[0].message, "header lines come before the music");
    }
}
