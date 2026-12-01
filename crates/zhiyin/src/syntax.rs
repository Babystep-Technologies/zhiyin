//! Lexer and parser: source text to a small syntax tree.
//!
//! Version 0.1: the header items `title`, `time`, `tempo` and `part`, then either
//! blocks or top-level staff lines such as `melody: C4/1`. Syntax from later
//! versions gets an "arrives in 0.x" error (E0208), never a guess.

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
    /// Every `|` in the line, in order: bar k is closed by `pipes[k]`, if any.
    pub pipes: Vec<Span>,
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
    /// `title "Minuet in G"`.
    pub title: Option<String>,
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
    /// `"text"`, without the quotes.
    Str(String),
    /// A `"` with no closing quote on its line.
    BadStr,
    Colon,
    Pipe,
    Newline,
    /// A word the lexer could not read, with the error to report if the parser
    /// meets it where a note or a line start belongs. On a header line the
    /// header's own error (E0202) replaces it.
    Other(Box<Diagnostic>),
}

/// Lengths a time signature's lower number may take.
const UNITS: [u32; 7] = [1, 2, 4, 8, 16, 32, 64];

/// Parses the source. Returns the tree and every error found.
pub fn parse(source: &str) -> (File, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let (toks, lexical) = lex(source);
    diags.extend(lexical);
    let mut file = File::default();
    let mut mixed_reported = false;
    // `key … {` scopes arrive in 0.2; their closing braces are skipped quietly.
    let mut open_keys = 0;
    let mut i = 0;
    while i < toks.len() {
        let (tok, span) = &toks[i];
        let colon_next = matches!(toks.get(i + 1), Some((Tok::Colon, _)));
        match tok {
            Tok::Newline => i += 1,
            Tok::Name(word)
                if matches!(word.as_str(), "title" | "time" | "tempo" | "part") && !colon_next =>
            {
                let end = line_end(&toks, i);
                if !file.lines.is_empty() || !file.blocks.is_empty() {
                    diags.push(err(
                        source,
                        "E0201",
                        *span,
                        "header lines come before the music",
                        Some("move this line above the first staff line"),
                    ));
                } else {
                    diags.extend(header(source, &mut file, &toks[i..end]));
                }
                i = end;
            }
            Tok::Name(word) if word == "key" && !colon_next => {
                diags.push(later(source, *span, "key signatures arrive in 0.2"));
                let end = line_end(&toks, i);
                if toks[i..end].iter().any(|(t, _)| *t == Tok::LBrace) {
                    open_keys += 1;
                }
                i = end;
            }
            Tok::RBrace if open_keys > 0 => {
                open_keys -= 1;
                i = line_end(&toks, i);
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
            Tok::Other(d) => {
                diags.push((**d).clone());
                i = line_end(&toks, i);
            }
            _ => {
                diags.push(err(
                    source,
                    "E0207",
                    *span,
                    "a line starts with a header item, `block` or a staff name",
                    Some("such as `melody: C4/4 D E F`"),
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
        if let Some((tok, span)) = toks.get(*i)
            && *tok != Tok::Newline
        {
            // A staff line after `{` on the `block` line (Q10): one error for the line.
            let help = match tok {
                Tok::Name(name) => format!("put `{name}: …` on the next line"),
                _ => "put each staff line on its own line".to_string(),
            };
            diags.push(err(
                source,
                "E0209",
                *span,
                "inside a block, each staff line goes on its own line",
                Some(&help),
            ));
            let end = line_end(toks, *i);
            let closed = toks[*i..end].iter().any(|(t, _)| *t == Tok::RBrace);
            *i = end;
            if closed {
                return block;
            }
        }
    } else {
        diags.push(err(
            source,
            "E0209",
            keyword_span,
            "`block` needs `{` at the end of its line",
            Some("such as `block 1..2 {`"),
        ));
        *i = line_end(toks, *i);
        // A `{` alone on the next line is the same mistake: don't report it again.
        let mut next = *i;
        while matches!(toks.get(next), Some((Tok::Newline, _))) {
            next += 1;
        }
        if matches!(toks.get(next), Some((Tok::LBrace, _))) {
            *i = next + 1;
        }
    }
    loop {
        match toks.get(*i) {
            None => {
                if has_brace {
                    diags.push(err(
                        source,
                        "E0209",
                        keyword_span,
                        "this block has no closing `}`",
                        Some("end the block with `}` on its own line"),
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
            Some((Tok::Other(d), _)) => {
                diags.push((**d).clone());
                *i = line_end(toks, *i);
            }
            // Another block, or a header, before this one's `}`: it was never closed.
            Some((Tok::Name(word), _))
                if matches!(
                    word.as_str(),
                    "block" | "title" | "time" | "tempo" | "part" | "key"
                ) =>
            {
                if has_brace {
                    diags.push(err(
                        source,
                        "E0209",
                        keyword_span,
                        "this block has no closing `}`",
                        Some("end the block with `}` on its own line"),
                    ));
                }
                return block;
            }
            Some((_, span)) => {
                diags.push(err(
                    source,
                    "E0209",
                    *span,
                    "inside a block, each line is a staff line",
                    Some("such as `melody: C4/1`"),
                ));
                *i = line_end(toks, *i);
            }
        }
    }
    // Nothing else may follow `}` on its line.
    if let Some((tok, span)) = toks.get(*i)
        && *tok != Tok::Newline
    {
        diags.push(err(
            source,
            "E0209",
            *span,
            "a block's closing `}` ends its line",
            None,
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
        pipes: Vec::new(),
    };
    *i += 2;
    while let Some((tok, span)) = toks.get(*i) {
        match tok {
            Tok::Newline | Tok::RBrace => break,
            Tok::Note(n) => line.bars.last_mut().expect("one bar").push(n.clone()),
            Tok::Pipe => {
                line.bars.push(Vec::new());
                line.pipes.push(*span);
            }
            Tok::Name(word) => {
                if let Some(message) = later_name(word) {
                    // `grace { … }` and the like: one error, then skip the construct's line.
                    diags.push(later(source, *span, message));
                    *i = line_end(toks, *i);
                    break;
                }
                diags.push(
                    lowercase_note(source, word, *span)
                        .unwrap_or_else(|| not_a_note(source, word, *span)),
                );
            }
            Tok::Other(d) => diags.push((**d).clone()),
            _ => {
                let text = &source[span.start as usize..span.end as usize];
                diags.push(not_a_note(source, text, *span));
            }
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
    let wrong = |message: &str, help: &str| Some(err(source, "E0202", whole, message, Some(help)));
    let twice =
        |message: &str, help: Option<&str>| Some(err(source, "E0203", whole, message, help));
    if keyword == "title" {
        return match line {
            [_, (Tok::Str(_), _)] if file.title.is_some() => {
                twice("the title is already set", None)
            }
            [_, (Tok::Str(text), _)] => {
                file.title = Some(text.clone());
                None
            }
            _ => wrong("`title` needs a string", "such as `title \"Minuet in G\"`"),
        };
    }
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
            _ => wrong(
                "`part` needs a name and an instrument",
                "such as `part vc cello`",
            ),
        };
    }
    let time_wrong = || {
        wrong(
            "`time` needs a time signature",
            "write it as a fraction, such as `time 3/4`",
        )
    };
    let tempo_wrong = || {
        wrong(
            "`tempo` needs a number",
            "write quarter notes per minute, such as `tempo 100`",
        )
    };
    let value = line.get(1);
    if line.len() > 2 {
        return if keyword == "time" {
            time_wrong()
        } else {
            tempo_wrong()
        };
    }
    match (keyword.as_str(), value) {
        ("time", Some((Tok::Fraction(beats, unit), span))) => {
            if file.time.is_some() {
                return twice("the time signature is already set", None);
            }
            let text = &source[span.start as usize..span.end as usize];
            if !(1..=64).contains(beats) || !UNITS.contains(unit) || leading_zero(text) {
                return Some(err(
                    source,
                    "E0204",
                    *span,
                    &format!("`{text}` is not a time signature"),
                    Some("write 1 to 64 beats of 1, 2, 4, 8, 16, 32 or 64"),
                ));
            }
            file.time = Some(TimeSig {
                beats: *beats as u8,
                unit: *unit as u8,
            });
            None
        }
        ("tempo", Some((Tok::Int(bpm), span))) => {
            if file.tempo.is_some() {
                return twice(
                    "the tempo is already set",
                    Some("tempo changes arrive in 0.8"),
                );
            }
            // MIDI stores 60,000,000 / tempo in 24 bits, so 4 is the slowest it can hold.
            let text = &source[span.start as usize..span.end as usize];
            if !(4..=999).contains(bpm) || leading_zero(text) {
                return Some(err(
                    source,
                    "E0205",
                    *span,
                    &format!("tempo {text} is out of range"),
                    Some("write 4 to 999 quarter notes per minute"),
                ));
            }
            file.tempo = Some(*bpm);
            None
        }
        ("time", _) => time_wrong(),
        _ => tempo_wrong(),
    }
}

/// An error with its code and optional help.
fn err(source: &str, code: &str, span: Span, message: &str, help: Option<&str>) -> Diagnostic {
    crate::error(
        source,
        code,
        span,
        message.to_string(),
        help.map(str::to_string),
    )
}

/// E0206: something other than a note inside a bar.
fn not_a_note(source: &str, text: &str, span: Span) -> Diagnostic {
    err(
        source,
        "E0206",
        span,
        &format!("`{text}` is not a note"),
        Some("notes start with a capital letter A to G"),
    )
}

/// E0105: a word that is not a note, a name or a number.
fn unknown_word(source: &str, word: &str, span: Span) -> Diagnostic {
    err(
        source,
        "E0105",
        span,
        &format!("`{word}` is not a note, a name or a number"),
        None,
    )
}

/// E0208: a construct from a later version (contract section 3).
fn later(source: &str, span: Span, message: &str) -> Diagnostic {
    err(source, "E0208", span, message, None)
}

/// A name inside a bar that starts a construct from a later version.
fn later_name(word: &str) -> Option<&'static str> {
    match word {
        "r" => Some("rests arrive in 0.3"),
        "grace" => Some("grace notes arrive in 0.6"),
        _ => None,
    }
}

/// Where in `word` a construct from a later version starts, and its message.
fn later_in_word(word: &str) -> Option<(usize, &'static str)> {
    let base = word.split('/').next().unwrap_or(word);
    if matches!(base, "r" | "R" | "_") {
        return Some((0, "rests arrive in 0.3"));
    }
    if word.starts_with('[') {
        return Some((0, "chords arrive in 0.5"));
    }
    if let Some(name) = word.strip_prefix('!') {
        let ornament = matches!(name, "tr" | "mordent" | "prall" | "turn");
        return Some((
            0,
            if ornament {
                "ornaments arrive in 0.7"
            } else {
                "marks and slurs arrive in 0.8"
            },
        ));
    }
    word.char_indices().find_map(|(at, c)| match c {
        '~' => Some((at, "ties arrive in 0.4")),
        '[' | ']' => Some((at, "chords arrive in 0.5")),
        '(' | ')' => Some((at, "marks and slurs arrive in 0.8")),
        _ => None,
    })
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

/// The tokens, and the lexical errors the parser can't place itself (E0106).
fn lex(source: &str) -> (Vec<(Tok, Span)>, Vec<Diagnostic>) {
    let bytes = source.as_bytes();
    let mut toks = Vec::new();
    let mut diags = Vec::new();
    // A byte-order mark at the very start of a file is ignored (Q10).
    let mut i = if source.starts_with('\u{feff}') { 3 } else { 0 };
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
            b'"' => {
                // STRING: to the next `"` on the same line.
                let close = source[i + 1..]
                    .find(['"', '\n'])
                    .map(|n| i + 1 + n)
                    .filter(|&n| bytes[n] == b'"');
                match close {
                    Some(end) => {
                        // XML can't hold most control characters (Q10): E0106 at each one.
                        for (k, ch) in source[i + 1..end].char_indices() {
                            if (ch.is_control() && ch != '\t' && (ch as u32) < 0x80)
                                || ch == '\u{7f}'
                            {
                                let at = (i + 1 + k) as u32;
                                diags.push(err(
                                    source,
                                    "E0106",
                                    Span {
                                        start: at,
                                        end: at + 1,
                                    },
                                    &format!(
                                        "a string can't contain the control character U+{:04X}",
                                        ch as u32
                                    ),
                                    Some("remove it"),
                                ));
                            }
                        }
                        toks.push((Tok::Str(source[i + 1..end].to_string()), span(end + 1)));
                        i = end + 1;
                    }
                    None => {
                        while i < bytes.len() && bytes[i] != b'\n' {
                            i += 1;
                        }
                        toks.push((Tok::BadStr, span(i)));
                    }
                }
            }
            _ => {
                // `//` starts a comment anywhere outside a string, even inside a word.
                while i < bytes.len()
                    && in_word(bytes[i])
                    && !(bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/'))
                {
                    i += 1;
                }
                let word = &source[start..i];
                let tok = if word.as_bytes()[0].is_ascii_digit() {
                    match number(word) {
                        Some(t) => t,
                        None => Tok::Other(Box::new(unknown_word(source, word, span(i)))),
                    }
                } else if is_name(word) || is_staff_ref(word) {
                    Tok::Name(word.to_string())
                } else {
                    match note(word, span(i)) {
                        Ok(n) => Tok::Note(n),
                        Err(e) => Tok::Other(Box::new(word_error(source, word, span(i), e))),
                    }
                };
                toks.push((tok, span(i)));
            }
        }
    }
    (toks, diags)
}

/// True if a run of digits in `text` has a leading zero, as in `04` or `03/4`.
fn leading_zero(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_digit())
        .any(|run| run.len() > 1 && run.starts_with('0'))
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
    if let Some((at, message)) = later_in_word(word) {
        let c = word[at..].chars().next().map_or(1, char::len_utf8);
        return later(source, sub_span(span, at, at + c), message);
    }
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
        NoteError::NotANote if first.is_ascii_lowercase() => {
            lowercase_note(source, word, span).unwrap_or_else(|| unknown_word(source, word, span))
        }
        NoteError::NotANote => unknown_word(source, word, span),
        NoteError::Malformed => err(
            source,
            "E0104",
            span,
            &format!("`{word}` is not a note"),
            Some("a note is a letter, then an accidental, an octave and a length, such as Bb4/8"),
        ),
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
            // A length has no leading zero: `/04` is not `/4` (Q10).
            let base = after[..digits]
                .parse::<u8>()
                .ok()
                .filter(|_| !leading_zero(&after[..digits]));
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
