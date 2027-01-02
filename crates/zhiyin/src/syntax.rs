//! Lexer and parser: source text to a syntax tree.
//!
//! The lexer cuts the source into tokens, each with its span. The parser reads the header
//! lines and `let`s, then either top-level staff lines such as `melody: C4/1` or blocks,
//! which `key … { }` scopes may hold; each block remembers the key of its scope. A note
//! keeps what was written: an octave or length it leaves out is filled in by `resolve`.
//! [`parse`] returns the tree together with every error found.

use crate::Diagnostic;
use std::collections::HashSet;
use zy_ir::{
    Clef, Duration, Finger, HairpinKind, Jump, Key, Letter, Level, Mark, Metronome, Mode, Octave,
    OrnamentStyle, Place, Sign, Span, Style, Time, TimeSig, TupletRatio,
};

/// An ornament as written, `!prall` or `!turn[Db B=]`, and where it stands.
pub type OrnamentSyntax = (NamedOrnament, Span);

/// An ornament's sign, and the notes its brackets name, if it has any (contract 0.12, D11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedOrnament {
    pub sign: Sign,
    pub above: Option<NeighbourSyntax>,
    pub below: Option<NeighbourSyntax>,
}

/// A note in an ornament's brackets: a letter, and its accidental if one is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeighbourSyntax {
    pub letter: Letter,
    pub accidental: Option<i8>,
    pub span: Span,
}

/// A mark that says how a note is played, `'` or `!accent`, and where it is (contract 0.9, D1).
pub type MarkSyntax = (Mark, Span);

/// A finger as written, `^4-5:below`, and where it is.
pub type FingerSyntax = (Finger, Span);

/// A note exactly as written: carried parts stay `None` here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteSyntax {
    pub letter: Letter,
    /// The written accidental, as an alteration (`=` is 0).
    pub accidental: Option<i8>,
    pub octave: Option<i8>,
    /// Base and dots.
    pub length: Option<(u8, u8)>,
    /// The `~` right after the note, which ties it to the next note.
    pub tie: Option<Span>,
    pub ornament: Option<OrnamentSyntax>,
    pub marks: Vec<MarkSyntax>,
    pub finger: Option<FingerSyntax>,
    pub span: Span,
}

/// A rest exactly as written: `r` (the length carries) or `r/4`, or `_` and `_/4`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestSyntax {
    /// `_`: the score draws nothing (contract 0.12, D4).
    pub hidden: bool,
    /// Base and dots.
    pub length: Option<(u8, u8)>,
    /// Only `!fermata` (contract 0.9, D12).
    pub marks: Vec<MarkSyntax>,
    pub span: Span,
}

/// A chord exactly as written: `[G3 B D4]/2.`, pitches with no length of their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChordSyntax {
    /// The pitches in written order; each has no length. A named chord has its root only.
    pub notes: Vec<NoteSyntax>,
    /// The quality, alterations and bass of a named chord (`[C4 maj7]`).
    pub named: Option<NamedSyntax>,
    /// Base and dots, after the `]`.
    pub length: Option<(u8, u8)>,
    /// The `~` after the length, which ties every pitch.
    pub tie: Option<Span>,
    /// The ornament after the `]`, for the chord's highest note.
    pub ornament: Option<OrnamentSyntax>,
    pub marks: Vec<MarkSyntax>,
    /// `!sym` (true) or `!nosym` (false) right after the chord, and where it is.
    pub sym: Option<(bool, Span)>,
    /// The name a chord spelled out from a name carries on, for the score to print.
    pub label: Option<Label>,
    /// The `[`.
    pub open: Span,
    /// The `]`.
    pub close: Span,
    /// From `[` to the end of the length.
    pub span: Span,
}

/// The help of E0114: the notes of the named chord written out with the extra note, when the
/// root has an octave, else a general hint.
fn named_notes_help(
    source: &str,
    notes: &[NoteSyntax],
    named: Option<&NamedSyntax>,
    extra: &NoteSyntax,
) -> String {
    let general = "write every note, or name them all with one quality".to_string();
    let (Some(root), Some(named)) = (notes.first(), named) else {
        return general;
    };
    let Some(octave) = root.octave else {
        return general;
    };
    if !crate::chordname::is_quality(&named.quality.text) {
        return general;
    }
    let alterations: Vec<String> = named.alterations.iter().map(|w| w.text.clone()).collect();
    let pitch = zy_ir::Pitch {
        letter: root.letter,
        alter: root.accidental.unwrap_or(0),
        octave,
    };
    let Ok(mut pitches) = crate::chordname::expand(pitch, &named.quality.text, &alterations, None)
    else {
        return general;
    };
    if let (Some(o), a) = (extra.octave, extra.accidental.unwrap_or(0)) {
        pitches.push(zy_ir::Pitch {
            letter: extra.letter,
            alter: a,
            octave: o,
        });
        pitches.sort_by_key(|p| p.midi());
    }
    let listed: Vec<String> = pitches
        .iter()
        .map(|p| format!("{}{}", crate::chordname::pitch_class(*p), p.octave))
        .collect();
    let root_text = pitch_text(source, root);
    let tail = if named.quality.text == "maj7" && extra.letter == zy_ir::Letter::D {
        format!("name them all, such as `[{root_text} maj9]`")
    } else {
        "name them all with one quality".to_string()
    };
    format!(
        "write every note, such as `[{}]`, or {tail}",
        listed.join(" ")
    )
}

/// A word inside a chord name: a quality or an alteration, with where it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordSyntax {
    pub text: String,
    pub span: Span,
}

/// What follows the root in a named chord: `[C4 maj7 b9 bass E]` (contract 0.6, D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedSyntax {
    /// The root as written: its letter and alteration.
    pub root: (Letter, i8),
    pub quality: WordSyntax,
    pub alterations: Vec<WordSyntax>,
    /// The note after `bass`: its letter and accidental count, its octave does not.
    pub bass: Option<NoteSyntax>,
}

/// `q` or `q/4`: the last chord again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatSyntax {
    /// Base and dots.
    pub length: Option<(u8, u8)>,
    /// The `~` after it, which ties every pitch.
    pub tie: Option<Span>,
    /// An ornament for the chord's highest note.
    pub ornament: Option<OrnamentSyntax>,
    pub marks: Vec<MarkSyntax>,
    pub span: Span,
}

/// A chord's name as written, kept on the spelled-out chord (contract 0.6, D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub root: (Letter, i8),
    pub quality: String,
    /// The quality and the alterations as written: `7b9`.
    pub text: String,
    pub alterations: Vec<String>,
    pub bass: Option<(Letter, i8)>,
}

/// A name defined by `let`, used in a bar: `dom/2.` (contract 0.6, D8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseSyntax {
    pub name: String,
    /// Base and dots.
    pub length: Option<(u8, u8)>,
    /// The `~` after it, which ties every pitch.
    pub tie: Option<Span>,
    /// An ornament for the chord's highest note.
    pub ornament: Option<OrnamentSyntax>,
    pub marks: Vec<MarkSyntax>,
    /// `!sym` (true) or `!nosym` (false) right after the use, and where it is.
    pub sym: Option<(bool, Span)>,
    pub span: Span,
}

/// `let dom = [D4 F A C5]` (contract 0.6, D7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LetSyntax {
    pub name: String,
    pub name_span: Span,
    /// The chord, with no length of its own.
    pub chord: ChordSyntax,
    /// The key scope it was written in: an index into `File::scopes`; None at the top.
    pub scope: Option<usize>,
}

/// A `key … { }` scope, as far as names are concerned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeInfo {
    /// The scope's first line as written, without the brace: `key G major`.
    pub text: String,
    /// The key it sets.
    pub key: Option<Key>,
}

/// `acciaccatura { C5 B4 }`: grace notes before the note they belong to (contract 0.7, D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraceSyntax {
    /// The pitches in written order, each with its own length if one was written.
    pub notes: Vec<NoteSyntax>,
    /// An appoggiatura (`appoggiatura { }`); otherwise acciaccaturas.
    pub long: bool,
    /// The keyword.
    pub span: Span,
}

/// One thing in a bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarItem {
    /// Grace notes, which belong to the item after them.
    Grace(GraceSyntax),
    Use(UseSyntax),
    Repeat(RepeatSyntax),
    Chord(Box<ChordSyntax>),
    Note(NoteSyntax),
    Rest(RestSyntax),
    /// `R`: one whole bar of silence, and its `!fermata`.
    BarRest(Span, Vec<MarkSyntax>),
}

impl BarItem {
    fn span(&self) -> Span {
        match self {
            BarItem::Grace(g) => g.span,
            BarItem::Use(u) => u.span,
            BarItem::Repeat(r) => r.span,
            BarItem::Chord(c) => c.span,
            BarItem::Note(n) => n.span,
            BarItem::Rest(r) => r.span,
            BarItem::BarRest(span, _) => *span,
        }
    }
}

/// A dynamic as written, `p` or `p:rh` (contract 0.9, D4, D5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicSyntax {
    pub level: Level,
    /// The hand it is for, when it is for one.
    pub hand: Option<Hand>,
    /// The bar and the item of `StaffLine::bars` it stands before.
    pub bar: usize,
    pub item: usize,
    pub span: Span,
}

/// A hairpin as written, `cresc { … }` (contract 0.9, D6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HairpinSyntax {
    pub kind: HairpinKind,
    pub hand: Option<Hand>,
    /// The bar and the item of `StaffLine::bars` it starts before, and those its `}` stands before.
    pub from: (usize, usize),
    pub to: (usize, usize),
    /// The first of two dynamics after it, `} ff | p`: where it arrives (contract 0.10, D3).
    pub arrives: Option<DynamicSyntax>,
    /// The dynamic between its `}` and a barline, `} ff |`. Where the music goes back at that barline, it
    /// has reached it already (contract 0.13, D1).
    pub before_barline: Option<DynamicSyntax>,
    /// The word, with its hand.
    pub span: Span,
}

/// A tempo as written, on a header line or in a bar (contract 0.9, D9, D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TempoSyntax {
    pub speed: TempoSpeed,
    /// `"Allegretto"`, and where it is written.
    pub word: Option<(String, Span)>,
    /// From the `tempo` to the end of what belongs to it.
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempoSpeed {
    /// `100`: quarter notes a minute.
    Quarters(u32),
    /// `4.=60`: the beat, and how many of it a minute.
    Beat(Metronome),
    /// Only a word: the usual speed for it.
    Word,
}

/// A new tempo in a bar: what it stands before, as in `DynamicSyntax`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTempoSyntax {
    /// None for `a-tempo`: the last one written.
    pub tempo: Option<TempoSyntax>,
    pub bar: usize,
    pub item: usize,
    pub span: Span,
}

/// Words for the player, `"dolce"`, and what they stand before, as in `DynamicSyntax` (contract 0.13, D7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordsSyntax {
    pub text: String,
    pub bar: usize,
    pub item: usize,
    /// With the quotes.
    pub span: Span,
}

/// `rit { … }` or `accel { … }` as written (contract 0.9, D11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BendSyntax {
    pub kind: Bend,
    /// `"poco rit."` before the `{` (contract 0.13, D8).
    pub words: Option<String>,
    /// As in `HairpinSyntax`.
    pub from: (usize, usize),
    pub to: (usize, usize),
    /// The word.
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bend {
    Rit,
    Accel,
}

impl Bend {
    pub fn word(self) -> &'static str {
        match self {
            Bend::Rit => "rit",
            Bend::Accel => "accel",
        }
    }
}

/// How the notes in a pair of braces share their time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sharing {
    /// `triplet { … }` or `tuplet 5:4 { … }` (contract 0.12, D1).
    Ratio(TupletRatio),
    /// `run 3/8 { … }`: the printed length of each note, and the number, where it is not the one
    /// of its ratio (contract 0.12, D2).
    Run(Duration, Option<u8>),
}

/// `triplet { … }`, `tuplet 5:4 { … }` or `run 3/8 { … }` as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TupletSyntax {
    pub sharing: Sharing,
    /// `triplet`, `tuplet` or `run`.
    pub word: &'static str,
    /// As in `HairpinSyntax`.
    pub from: (usize, usize),
    pub to: (usize, usize),
    /// The `}`.
    pub close: Span,
}

/// A `(` or `)` as written (contract 0.9, D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParenSyntax {
    pub open: bool,
    /// The bar and the item of `StaffLine::bars` it stands before.
    pub bar: usize,
    pub item: usize,
    pub span: Span,
}

/// `ped` or `*` as written (contract 0.12, D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PedalSyntax {
    pub down: bool,
    /// The bar and the item of `StaffLine::bars` it stands before; a `*` may come after the last.
    pub bar: usize,
    pub item: usize,
    pub span: Span,
}

impl PedalSyntax {
    pub fn word(&self) -> &'static str {
        if self.down { "ped" } else { "*" }
    }
}

/// `small { … }`: the bar and item it starts before, and those it ends before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmallSyntax {
    pub place: [(usize, usize); 2],
    /// The word.
    pub span: Span,
}

/// `8va { … }`: the bar and item it starts before, and those it ends before, as for `small`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OctaveSyntax {
    pub place: [(usize, usize); 2],
    pub sounds: Octave,
    /// The word.
    pub span: Span,
}

/// `clef treble` or `clef bass`, before the item where it starts (contract 0.12, D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClefSyntax {
    pub clef: Clef,
    pub bar: usize,
    pub item: usize,
    pub span: Span,
}

/// `|:` or `:|` as written, or one half of a `:|:` (contract 0.13, D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepeatSign {
    /// `|:`: a repeated section starts.
    pub starts: bool,
    /// How many bars of its line are before it.
    pub after: usize,
    /// How often its section is played: the number of `:| times 3`, or 2.
    pub times: u32,
    pub span: Span,
}

/// A word for where the music goes, for everyone (contract 0.13, D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpWord {
    /// `segno` and `coda`, before the first note of a bar.
    Segno,
    Coda,
    /// `fine`, `dc-al-fine` and the others, before a barline.
    End(Jump),
}

impl JumpWord {
    pub const ALL: [JumpWord; 10] = {
        let mut all = [JumpWord::Segno; 10];
        all[1] = JumpWord::Coda;
        let mut n = 0;
        while n < Jump::ALL.len() {
            all[n + 2] = JumpWord::End(Jump::ALL[n]);
            n += 1;
        }
        all
    };

    pub fn as_str(self) -> &'static str {
        match self {
            JumpWord::Segno => "segno",
            JumpWord::Coda => "coda",
            JumpWord::End(jump) => jump.as_str(),
        }
    }

    pub fn goes_back(self) -> bool {
        matches!(self, JumpWord::End(jump) if jump.goes_back())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JumpSyntax {
    pub word: JumpWord,
    pub bar: usize,
    pub item: usize,
    pub span: Span,
}

/// `ending 1 { … }`: whole bars of a repeated section, played on one pass (contract 0.13, D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndingSyntax {
    pub number: u32,
    /// Its first bar of the line, and the one behind its last.
    pub bars: (usize, usize),
    /// The word and its number.
    pub span: Span,
}

/// `trill-end { E5 F }`, after the item whose trill it ends (contract 0.12, D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrillEndSyntax {
    pub bar: usize,
    pub item: usize,
    pub notes: Vec<NoteSyntax>,
    /// The word.
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    Right,
    Left,
}

impl std::fmt::Display for Hand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Hand::Right => "rh",
            Hand::Left => "lh",
        })
    }
}

/// `name: bar | bar | …`, one line of source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffLine {
    pub staff: String,
    pub staff_span: Span,
    pub bars: Vec<Vec<BarItem>>,
    /// Every barline in the line, a repeat sign too, in order: bar k is closed by `pipes[k]`, if any.
    pub pipes: Vec<Span>,
    /// Every repeat sign, in order; a `:|:` is two (contract 0.13, D1).
    pub repeats: Vec<RepeatSign>,
    /// Every `ending 1 { }`, in order.
    pub endings: Vec<EndingSyntax>,
    /// Every `segno`, `fine`, `dc-al-fine` and so on, in order.
    pub jumps: Vec<JumpSyntax>,
    /// The dynamics among the notes, in order.
    pub dynamics: Vec<DynamicSyntax>,
    /// The hairpins, in order.
    pub hairpins: Vec<HairpinSyntax>,
    /// The words for the player among the notes, in order.
    pub words: Vec<WordsSyntax>,
    /// Every `(` and `)`, as written.
    pub slurs: Vec<ParenSyntax>,
    /// The new tempos among the notes, in order.
    pub tempos: Vec<NewTempoSyntax>,
    /// Every `rit` and `accel`, in order.
    pub bends: Vec<BendSyntax>,
    /// Every tuplet, in order.
    pub tuplets: Vec<TupletSyntax>,
    /// Every `ped` and `*`, as written.
    pub pedals: Vec<PedalSyntax>,
    /// Every `small { }`: the bar and item it starts before, and those it ends before.
    pub small: Vec<SmallSyntax>,
    /// Every `8va { }` and `8vb { }`, in order.
    pub octaves: Vec<OctaveSyntax>,
    /// Every clef, in order.
    pub clefs: Vec<ClefSyntax>,
    /// Every `trill-end { }`, in order.
    pub trill_ends: Vec<TrillEndSyntax>,
}

/// `block [range] { staff lines }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub keyword_span: Span,
    pub range: Option<BarRange>,
    /// `block verse {`: its name, in place of bar numbers (contract 0.14, D3).
    pub name: Option<(String, Span)>,
    /// `block chorus print "Chorus" {`: what stands in a box over its first bar (contract 0.14, D4).
    pub print: Option<String>,
    /// `block 32 free {`: its bars need not fill the time signature (contract 0.12, D6).
    pub free: bool,
    /// `block upbeat {`: one bar, shorter than the time signature and without a number (contract 0.13, D3).
    pub upbeat: bool,
    pub lines: Vec<StaffLine>,
    /// The `key … { }` scope this block is inside, if any (K1).
    pub key: Option<Key>,
    /// Which scope that is: an index into `File::scopes`.
    pub scope: Option<usize>,
}

impl Block {
    pub fn is_called(&self, name: &str) -> bool {
        self.name.as_ref().is_some_and(|(n, _)| n == name)
    }
}

/// `form verse chorus verse`: the blocks in the order they are played (contract 0.14, D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    /// The word `form`.
    pub span: Span,
    /// Every name in it, in order.
    pub names: Vec<(String, Span)>,
    pub items: Vec<FormItem>,
}

/// A block of a `form` or a group of them, and how often it is played (contract 0.14, D6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormItem {
    pub what: FormPart,
    /// The number of `times 3`, and its word.
    pub times: Option<(u32, Span)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormPart {
    Block(String, Span),
    /// `(verse chorus)`, with its brackets.
    Group(Vec<FormItem>, Span),
}

impl FormItem {
    fn span(&self) -> Span {
        match self.what {
            FormPart::Block(_, at) | FormPart::Group(_, at) => at,
        }
    }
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
    /// `tempo 100` or `tempo 4=112 "Allegretto"`; None means the default, 120.
    pub tempo: Option<TempoSyntax>,
    /// The header line `key G major`: the key outside any scope. None means C major,
    /// with no signature printed.
    pub key: Option<Key>,
    /// `part vc cello` lines, in order.
    pub parts: Vec<PartDecl>,
    /// Top-level staff lines, which form one implicit block (decision D1).
    pub lines: Vec<StaffLine>,
    /// Explicit blocks. A file has top-level lines or blocks, not both.
    pub blocks: Vec<Block>,
    pub form: Option<Form>,
    /// Every `let`, in the order written.
    pub lets: Vec<LetSyntax>,
    /// Every key scope, in the order written.
    pub scopes: Vec<ScopeInfo>,
    /// `chord-symbols on` or `off`; None means the default, off.
    pub chord_symbols: Option<bool>,
    /// `ornaments baroque` or `modern`; None means the default, baroque.
    pub ornaments: Option<OrnamentStyle>,
    /// `final-rit on` or `off`; None means the default, off.
    pub final_rit: Option<bool>,
    /// `style romantic`; None means none.
    pub style: Option<Style>,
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
    Rest(RestSyntax),
    /// `R`.
    BarRest(Vec<MarkSyntax>),
    /// `q/4`: the last chord again, with a length. (A bare `q` is a name until the parser
    /// sees it inside a bar.)
    Repeat(RepeatSyntax),
    /// A name defined by `let`, with a length or a tie: `dom/2.`, `dom~`.
    Use(UseSyntax),
    /// `!sym` (true) or `!nosym` (false).
    Mark(bool),
    /// An ornament or another mark standing on its own, `!tr` or `'`: false when a space separates
    /// it from what is before it.
    Loose(Sort, bool),
    /// `=` on its own.
    Equals,
    /// `*` on its own: the pedal comes up.
    Star,
    /// `(` (true) or `)` (false): a slur opens or closes.
    Paren(bool),
    /// `[`: a chord opens.
    LBracket,
    /// `]` and what touches it: the chord's length, then a `~` that ties the whole chord.
    ChordEnd {
        length: Option<(u8, u8)>,
        tie: Option<Span>,
        ornament: Option<OrnamentSyntax>,
        marks: Vec<MarkSyntax>,
        /// Where a finger was written after the `]`, which is a mistake (0.8, D8).
        finger: Option<Span>,
    },
    /// A `~` on its own, after a space: it should have touched the note before it.
    StrayTie,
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
    /// `|:`, `:|` or `:|:`: a barline where a repeated section ends, or starts, or both.
    RepeatSign {
        ends: bool,
        starts: bool,
    },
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
    let known = let_names(source);
    let (toks, lexical) = lex(source, &known);
    diags.extend(lexical);
    let mut file = File::default();
    let mut mixed_reported = false;
    // A `{` on a line of its own was reported; its closing `}` is not another error.
    let mut brace_line_reported = false;
    let mut i = 0;
    while i < toks.len() {
        let (tok, span) = &toks[i];
        let colon_next = matches!(toks.get(i + 1), Some((Tok::Colon, _)));
        match tok {
            Tok::Newline => i += 1,
            Tok::Name(word)
                if matches!(
                    word.as_str(),
                    "title"
                        | "time"
                        | "tempo"
                        | "part"
                        | "chord-symbols"
                        | "ornaments"
                        | "final-rit"
                        | "style"
                ) && !colon_next =>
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
            Tok::Name(word) if word == "let" && !colon_next => {
                if !file.lines.is_empty() || !file.blocks.is_empty() {
                    diags.push(err(
                        source,
                        "E0118",
                        *span,
                        "a `let` goes at the top of the file or at the start of a key scope",
                        Some("move it above the first staff line or block"),
                    ));
                    i = line_end(&toks, i);
                } else {
                    let_line(source, &toks, &mut i, &mut file, None, &mut diags);
                }
            }
            Tok::Name(word) if word == "key" && !colon_next => {
                let end = line_end(&toks, i);
                if toks[i..end].iter().any(|(t, _)| *t == Tok::LBrace) {
                    if !file.lines.is_empty() && !mixed_reported {
                        diags.push(mixed(source, *span));
                        mixed_reported = true;
                    }
                    key_scope(source, &toks, &mut i, &mut file, &mut diags, &known);
                } else if !file.lines.is_empty() || !file.blocks.is_empty() {
                    diags.push(err(
                        source,
                        "E0201",
                        *span,
                        "header lines come before the music",
                        Some("move this line above the first staff line"),
                    ));
                    i = end;
                } else {
                    if let Some(key) = key_line(source, &toks[i..end], &mut diags) {
                        if file.key.is_some() {
                            diags.push(err(
                                source,
                                "E0203",
                                *span,
                                "the key is already set",
                                Some(
                                    "to change key part-way, wrap blocks in a key scope such as `key D major {`",
                                ),
                            ));
                        } else {
                            file.key = Some(key);
                        }
                    }
                    i = end;
                }
            }
            Tok::Name(word) if word == "form" && !colon_next => {
                let end = line_end(&toks, i);
                form_line(source, &toks[i..end], &mut file, &mut diags);
                i = end;
            }
            // `form: verse chorus`, where no part has that name.
            Tok::Name(word) if word == "form" && !file.parts.iter().any(|p| p.name == "form") => {
                let message = "`form` has no `:` after it";
                let help = "write `form` and then the names, such as `form verse chorus verse`";
                diags.push(err(source, "E0415", toks[i + 1].1, message, Some(help)));
                i = line_end(&toks, i);
            }
            Tok::Name(word) if word == "block" && !colon_next => {
                if !file.lines.is_empty() && !mixed_reported {
                    diags.push(mixed(source, *span));
                    mixed_reported = true;
                }
                let is_first = file.blocks.is_empty();
                let block = block(source, &toks, &mut i, &mut diags, &known, is_first);
                file.blocks.push(block);
            }
            Tok::Name(_) if colon_next => {
                if !file.blocks.is_empty() && !mixed_reported {
                    diags.push(mixed(source, *span));
                    mixed_reported = true;
                }
                let line = staff_line(source, &toks, &mut i, &mut diags, &known, false, true);
                file.lines.push(line);
            }
            Tok::Other(d) => {
                diags.push((**d).clone());
                i = line_end(&toks, i);
            }
            // `upbeat {`, or `upbeat 1/8`, as if it were a header line.
            Tok::Name(w) if w == "upbeat" && !colon_next => {
                let message = "an upbeat goes in its own block";
                let help = "write `block upbeat {`, and its notes in it";
                diags.push(err(source, "E0412", *span, message, Some(help)));
                if matches!(toks.get(i + 1), Some((Tok::LBrace, _))) {
                    // Read as the block it is, whose word would be right before the `{`.
                    let mut block = block(
                        source,
                        &toks,
                        &mut i,
                        &mut diags,
                        &known,
                        file.blocks.is_empty(),
                    );
                    block.upbeat = true;
                    file.blocks.push(block);
                } else {
                    i = line_end(&toks, i);
                }
            }
            Tok::LBrace => {
                diags.push(scope_error(
                    source,
                    *span,
                    "a key scope's `{` goes at the end of the `key` line",
                    Some("write `key G major {`"),
                ));
                brace_line_reported = true;
                i = line_end(&toks, i);
            }
            Tok::RBrace if brace_line_reported => i = line_end(&toks, i),
            Tok::RBrace => {
                diags.push(err(
                    source,
                    "E0207",
                    *span,
                    "this `}` closes nothing",
                    Some("take it out, or look for a missing `{` before it"),
                ));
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

/// `form NAME { NAME }` (contract 0.14, D3), the tokens of its line. E0415 for what is no name; whether the
/// blocks are there is checked when all of them are read.
fn form_line(source: &str, line: &[(Tok, Span)], file: &mut File, diags: &mut Vec<Diagnostic>) {
    let such_as = "such as `form verse chorus verse`";
    let span = line[0].1;
    let mut wrong = |at: Span, message: &str, help: &str| {
        diags.push(err(source, "E0415", at, message, Some(help)));
    };
    if let Some(first) = &file.form {
        let (at, _) = crate::line_and_column(source, first.span);
        let message = format!("there is a `form` already, in line {at}");
        return wrong(span, &message, "write the whole order on one line");
    }
    let mut names: Vec<(String, Span)> = Vec::new();
    // What is in each `(` still open, with its place, behind what is outside of all.
    let mut open: Vec<(Span, Vec<FormItem>)> = vec![(span, Vec::new())];
    let mut i = 1;
    let is_read = loop {
        let Some((tok, at)) = line.get(i) else {
            break true;
        };
        let depth = open.len() - 1;
        i += 1;
        let text = text_of(source, *at);
        let items = &mut open.last_mut().expect("never closed").1;
        let is_word = text.starts_with(|c: char| c.is_ascii_alphabetic())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        // `times 3`, belonging to what is before it (0.14, D6).
        let number = match line.get(i) {
            Some((Tok::Int(n), at)) => Some((*n, *at)),
            _ => None,
        };
        if text.eq_ignore_ascii_case("times") || number.is_some() && is_nearly_times(text) {
            i += usize::from(number.is_some());
            let Some(item) = items.last_mut() else {
                wrong(
                    *at,
                    "`times` goes after the name of a block",
                    "such as `form verse times 2`",
                );
                break false;
            };
            let of = text_of(source, item.span());
            if item.times.is_some() {
                let help = format!("write one number for `{of}`");
                wrong(*at, "this has a `times` already", &help);
                break false;
            }
            match times(source, *at, number, of) {
                Ok(n) => item.times = Some((n, *at)),
                Err((at, message, help)) => {
                    wrong(at, &message, &help);
                    break false;
                }
            }
            continue;
        }
        if is_word {
            names.push((text.to_string(), *at));
            items.push(FormItem {
                what: FormPart::Block(text.to_string(), *at),
                times: None,
            });
            continue;
        }
        match tok {
            Tok::Paren(true) => {
                open.push((*at, Vec::new()));
                continue;
            }
            Tok::Paren(false) if depth == 0 => {
                let help = "write `(` before the first block that belongs to it, or take it out";
                wrong(*at, "there is no `(` for this `)`", help);
            }
            Tok::Paren(false) => {
                let (from, group) = open.pop().expect("two or more");
                let around = Span {
                    start: from.start,
                    end: at.end,
                };
                if group.is_empty() {
                    let help = "such as `(verse chorus) times 2`";
                    wrong(around, "there is no block in these brackets", help);
                    break false;
                }
                open.last_mut().expect("never closed").1.push(FormItem {
                    what: FormPart::Group(group, around),
                    times: None,
                });
                continue;
            }
            Tok::Int(n) if *n > 1 && !items.is_empty() => {
                let of = text_of(source, items.last().expect("one").span());
                let help = format!("write `{of} times {n}`");
                wrong(*at, "`times` goes before this number", &help);
            }
            Tok::Int(_) | Tok::Range(..) => wrong(
                *at,
                "a `form` is made of names, not of bar numbers",
                "write the name of a block, such as `form verse chorus verse`",
            ),
            _ => wrong(
                *at,
                "a `form` is only names, with spaces between them",
                such_as,
            ),
        }
        break false;
    };
    if line.len() == 1 {
        let message = "`form` needs the names of the blocks, in the order they are played";
        wrong(span, message, such_as);
    }
    if is_read && open.len() > 1 {
        let (at, _) = open.last().expect("two or more");
        let help = "write `)` after the last block that belongs to it";
        wrong(*at, "this `(` is not closed", help);
    }
    let items = open.swap_remove(0).1;
    file.form = Some(Form { span, names, items });
}

/// A word that someone may have written for `times`, where a number follows.
fn is_nearly_times(word: &str) -> bool {
    matches!(word, "x" | "X") || crate::resolve::edit_distance(&word.to_lowercase(), "times") <= 1
}

/// The number of `x3`.
pub fn short_times(word: &str) -> Option<u32> {
    let number = word.strip_prefix(['x', 'X'])?;
    let digits = number.bytes().all(|b| b.is_ascii_digit());
    number.parse().ok().filter(|_| digits)
}

/// How often a section is played at most.
pub const MOST_TIMES: u32 = 99;

/// The number of `times 3`, or where a mistake is, what it is and what helps (contract 0.14, D6). `of` is what is
/// played that often, as written.
fn times(
    source: &str,
    at: Span,
    number: Option<(u32, Span)>,
    of: &str,
) -> Result<u32, (Span, String, String)> {
    let word = text_of(source, at);
    if let Some(n) = short_times(word) {
        let help = format!("write `{of} times {}`", n.max(2));
        return Err((at, format!("`{word}` is written `times {n}`"), help));
    }
    let Some((n, number)) = number else {
        let help = format!("such as `{of} times 3`");
        return Err((at, "`times` needs a number".into(), help));
    };
    let both = Span {
        start: at.start,
        end: number.end,
    };
    match n {
        _ if word != "times" => Err((
            at,
            format!("`{word}` is written `times`"),
            format!("write `{of} times {}`", n.max(2)),
        )),
        0 | 1 => Err((
            both,
            "`times` says how often this is played in all, so it starts from 2".into(),
            format!("write `{of} times 2`, or leave out the `times {n}`"),
        )),
        n if n > MOST_TIMES => Err((
            both,
            format!("a section is played at most {MOST_TIMES} times"),
            format!("write a smaller number, such as `{of} times 3`"),
        )),
        n => Ok(n),
    }
}

/// Whether a `}` behind the line at `i` closes the braces that line stands in. Without one, the `}` before it was
/// forgotten.
fn stands_inside(toks: &[(Tok, Span)], i: usize) -> bool {
    let mut open = 0;
    let mut before = &Tok::Newline;
    for (tok, _) in &toks[line_end(toks, i)..] {
        match tok {
            Tok::Name(w)
                if *before == Tok::Newline && open == 0 && (w == "block" || w == "key") =>
            {
                return false;
            }
            Tok::LBrace => open += 1,
            Tok::RBrace if open == 0 => return true,
            Tok::RBrace => open -= 1,
            _ => {}
        }
        before = tok;
    }
    false
}

/// The text of a key as written, such as `G# major`.
fn key_name(key: Key) -> String {
    let sign = match key.tonic_alter {
        1 => "#",
        -1 => "b",
        _ => "",
    };
    let mode = if key.mode == Mode::Minor {
        "minor"
    } else {
        "major"
    };
    format!("{}{sign} {mode}", key.tonic.as_str())
}

/// "4 flats", "1 sharp" or "no sharps or flats" for a key signature of `fifths`.
fn accidentals_phrase(fifths: i32) -> String {
    let n = fifths.abs();
    let kind = if fifths > 0 { "sharp" } else { "flat" };
    match n {
        0 => "no sharps or flats".to_string(),
        1 => format!("1 {kind}"),
        _ => format!("{n} {kind}s"),
    }
}

/// A `key` line without its braces: `key NOTE MODE`, the tokens from the keyword to
/// the end of the line or the `{`. Reports what is wrong (E0210, E0502) and returns
/// the key only when it is a good one (K2, K3).
fn key_line(source: &str, line: &[(Tok, Span)], diags: &mut Vec<Diagnostic>) -> Option<Key> {
    let keyword = line[0].1;
    let body_end = line
        .iter()
        .position(|(t, _)| *t == Tok::LBrace)
        .unwrap_or(line.len());
    let body = &line[1..body_end];
    let missing = || {
        err(
            source,
            "E0210",
            keyword,
            "`key` needs a tonic and a mode",
            Some("such as `key G major` or `key E minor`"),
        )
    };
    // `key G major major`: one word too many.
    if let [(Tok::Note(_), _), (Tok::Name(m), _), (_, extra), ..] = body
        && matches!(m.as_str(), "major" | "minor")
    {
        diags.push(err(
            source,
            "E0210",
            *extra,
            "`key` takes one tonic and one mode",
            Some("write `key G major`"),
        ));
        return None;
    }
    // `key g major`: a tonic is a capital letter.
    if let Some((Tok::Name(w), tonic_span)) = body.first()
        && matches!(w.as_str(), "a" | "b" | "c" | "d" | "e" | "f" | "g")
    {
        diags.push(err(
            source,
            "E0210",
            *tonic_span,
            "a key's tonic is a capital letter A to G",
            Some("write `key G major`"),
        ));
        return None;
    }
    let [(Tok::Note(n), tonic_span), (mode_tok, mode_span)] = body else {
        diags.push(missing());
        return None;
    };
    if n.octave.is_some() || n.length.is_some() {
        diags.push(err(
            source,
            "E0210",
            *tonic_span,
            "a key's tonic has no octave or length",
            Some("write `key G major`"),
        ));
        return None;
    }
    if !matches!(n.accidental, None | Some(1) | Some(-1)) {
        diags.push(err(
            source,
            "E0210",
            *tonic_span,
            "a key's tonic has at most one `#` or `b`",
            Some("such as `key F# minor`"),
        ));
        return None;
    }
    let mode = match mode_tok {
        Tok::Name(m) if m == "major" => Mode::Major,
        Tok::Name(m) if m == "minor" => Mode::Minor,
        Tok::Name(m) => {
            diags.push(err(
                source,
                "E0210",
                *mode_span,
                &format!("`{m}` is not a mode"),
                Some("write major or minor"),
            ));
            return None;
        }
        // `Major`: the lexer calls it an unknown word, but the mistake is the capital.
        Tok::Other(_)
            if matches!(
                word_at(source, *mode_span).to_ascii_lowercase().as_str(),
                "major" | "minor"
            ) =>
        {
            diags.push(err(
                source,
                "E0210",
                *mode_span,
                &format!("`{}` is not a mode", word_at(source, *mode_span)),
                Some("write major or minor, in lower case"),
            ));
            return None;
        }
        _ => {
            diags.push(missing());
            return None;
        }
    };
    let key = Key {
        tonic: n.letter,
        tonic_alter: n.accidental.unwrap_or(0),
        mode,
    };
    let fifths = key.fifths();
    if fifths.abs() > 7 {
        // The same-sounding key, if one needs at most 7 accidentals (K3).
        let pitch_class = (n.letter.semitone() + i32::from(key.tonic_alter)).rem_euclid(12);
        let same = [
            Letter::C,
            Letter::D,
            Letter::E,
            Letter::F,
            Letter::G,
            Letter::A,
            Letter::B,
        ]
        .into_iter()
        .flat_map(|letter| {
            (-1..=1).map(move |alter| Key {
                tonic: letter,
                tonic_alter: alter,
                mode,
            })
        })
        .filter(|k| {
            (k.tonic.semitone() + i32::from(k.tonic_alter)).rem_euclid(12) == pitch_class
                && k.fifths().abs() <= 7
        })
        .min_by_key(|k| k.fifths().abs());
        let help = same.map(|k| {
            let n = k.fifths();
            let has = if n == 0 {
                "has no sharps or flats".to_string()
            } else {
                format!("needs {}", accidentals_phrase(n))
            };
            format!("{} sounds the same and {has}", key_name(k))
        });
        diags.push(err(
            source,
            "E0502",
            *tonic_span,
            &format!(
                "{} would need {}; a key signature has at most 7",
                key_name(key),
                accidentals_phrase(fifths).replace("no sharps or flats", "none"),
            ),
            help.as_deref(),
        ));
        return None;
    }
    Some(key)
}

/// The source text a span covers.
fn word_at(source: &str, span: Span) -> &str {
    &source[span.start as usize..span.end as usize]
}

/// E0211: a key scope's braces or contents are wrong.
fn scope_error(source: &str, span: Span, message: &str, help: Option<&str>) -> Diagnostic {
    err(source, "E0211", span, message, help)
}

/// `key NOTE MODE "{" { block } "}"`, starting at the `key` keyword. Each block
/// read gets the scope's key and is added to `file`. Leaves `i` after the `}`.
fn key_scope(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    file: &mut File,
    diags: &mut Vec<Diagnostic>,
    known: &HashSet<String>,
) {
    let keyword_span = toks[*i].1;
    let end = line_end(toks, *i);
    let key = key_line(source, &toks[*i..end], diags);
    // Anything after the `{` on the `key` line is a mistake.
    let brace = toks[*i..end]
        .iter()
        .position(|(t, _)| *t == Tok::LBrace)
        .map_or(end, |n| *i + n);
    let closes_on_line = toks
        .get(brace + 1..end)
        .is_some_and(|rest| rest.iter().any(|(t, _)| *t == Tok::RBrace));
    if let Some((_, span)) = toks.get(brace + 1).filter(|_| brace + 1 < end) {
        diags.push(scope_error(
            source,
            *span,
            "inside a key scope, write blocks",
            Some(if closes_on_line {
                "put the blocks on their own lines, such as `block 1 {`"
            } else {
                "put the line in a block, such as `block 1 {`"
            }),
        ));
        if closes_on_line {
            // A scope written on one line is closed by its own `}`: one error, not two.
            *i = end;
            return;
        }
    }
    *i = end;
    let scope = file.scopes.len();
    let text_end = toks.get(brace).map_or(end, |_| brace);
    file.scopes.push(ScopeInfo {
        text: source[keyword_span.start as usize
            ..toks
                .get(text_end)
                .map_or(source.len(), |(_, s)| s.start as usize)]
            .trim()
            .to_string(),
        key,
    });
    let mut seen_block = false;
    let in_block = "put the line in a block, such as `block 1 {`";
    loop {
        match toks.get(*i) {
            None => {
                diags.push(scope_error(
                    source,
                    keyword_span,
                    "this key scope has no closing `}`",
                    Some("end the scope with `}` on its own line"),
                ));
                return;
            }
            Some((Tok::Newline, _)) => *i += 1,
            Some((Tok::RBrace, _)) => {
                *i += 1;
                if let Some((tok, span)) = toks.get(*i)
                    && *tok != Tok::Newline
                {
                    diags.push(scope_error(
                        source,
                        *span,
                        "a key scope's closing `}` ends its line",
                        None,
                    ));
                    *i = line_end(toks, *i);
                }
                return;
            }
            Some((Tok::Name(word), _))
                if word == "block" && !matches!(toks.get(*i + 1), Some((Tok::Colon, _))) =>
            {
                let mut b = block(source, toks, i, diags, known, false);
                seen_block = true;
                b.key = key;
                b.scope = Some(scope);
                file.blocks.push(b);
            }
            Some((Tok::Name(word), span))
                if word == "let" && !matches!(toks.get(*i + 1), Some((Tok::Colon, _))) =>
            {
                if seen_block {
                    diags.push(err(
                        source,
                        "E0118",
                        *span,
                        "a `let` goes at the top of the file or at the start of a key scope",
                        Some("move it above the first block of the scope"),
                    ));
                    *i = line_end(toks, *i);
                } else {
                    let_line(source, toks, i, file, Some(scope), diags);
                }
            }
            Some((Tok::Name(word), span))
                if word == "key" && !matches!(toks.get(*i + 1), Some((Tok::Colon, _))) =>
            {
                let line_end = line_end(toks, *i);
                if toks[*i..line_end].iter().any(|(t, _)| *t == Tok::LBrace) {
                    diags.push(err(
                        source,
                        "E0312",
                        *span,
                        "key scopes do not nest",
                        Some("close the outer scope first"),
                    ));
                    // Read it as a scope anyway, so its braces stay balanced.
                    key_scope(source, toks, i, file, diags, known);
                } else {
                    diags.push(scope_error(
                        source,
                        *span,
                        "inside a key scope, write blocks",
                        Some(in_block),
                    ));
                    *i = line_end;
                }
            }
            Some((Tok::Name(word), span))
                if word == "form" && !matches!(toks.get(*i + 1), Some((Tok::Colon, _))) =>
            {
                if !stands_inside(toks, *i) {
                    diags.push(scope_error(
                        source,
                        keyword_span,
                        "this key scope has no closing `}`",
                        Some("end the scope with `}` on its own line"),
                    ));
                    return;
                }
                let message = "the `form` line stands outside the key scope";
                let help = "write it below the last `}`";
                diags.push(err(source, "E0415", *span, message, Some(help)));
                *i = line_end(toks, *i);
            }
            Some((Tok::Name(word), span))
                if matches!(
                    word.as_str(),
                    "title"
                        | "time"
                        | "tempo"
                        | "part"
                        | "chord-symbols"
                        | "ornaments"
                        | "final-rit"
                        | "style"
                ) && !matches!(toks.get(*i + 1), Some((Tok::Colon, _))) =>
            {
                diags.push(err(
                    source,
                    "E0201",
                    *span,
                    "header lines come before the music",
                    Some("move this line above the first staff line"),
                ));
                *i = line_end(toks, *i);
            }
            Some((Tok::Other(d), _)) => {
                diags.push((**d).clone());
                *i = line_end(toks, *i);
            }
            Some((_, span)) => {
                diags.push(scope_error(
                    source,
                    *span,
                    "inside a key scope, write blocks",
                    Some(in_block),
                ));
                *i = line_end(toks, *i);
            }
        }
    }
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

/// `upbeat` behind `block`, with an error for another word for it, and for what does not go with it. Leaves `i`
/// at the `{`.
fn upbeat_word(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    range: Option<BarRange>,
    diags: &mut Vec<Diagnostic>,
) -> bool {
    let word = |i: usize| {
        let (tok, at) = toks.get(i)?;
        matches!(tok, Tok::Name(_) | Tok::Other(_)).then(|| text_of(source, *at))
    };
    // In small letters, the words of other languages are names (contract 0.14, D3).
    let is_upbeat = |w: &str| {
        let lower = w.to_ascii_lowercase();
        ["upbeat", "pickup"].contains(&lower.as_str())
            || lower != w && ["anacrusis", "auftakt", "levare", "levee"].contains(&lower.as_str())
    };
    let first = *i;
    let Some(said) = word(first).filter(|w| is_upbeat(w)) else {
        return false;
    };
    *i += 1;
    // Everything up to the `{` belongs to it.
    let brace = toks[*i..]
        .iter()
        .position(|(t, _)| matches!(t, Tok::LBrace | Tok::Newline));
    let end = brace.map_or(toks.len(), |n| *i + n);
    let message = if said != "upbeat" {
        let message = match said.to_ascii_lowercase().as_str() {
            "upbeat" => format!("`{said}` is written `upbeat`"),
            "pickup" => "a pickup is called `upbeat` here".into(),
            _ => format!("`{said}` is called `upbeat` here"),
        };
        Some((toks[first].1, message))
    } else if let Some(r) = range {
        Some((
            r.span,
            "an upbeat is not counted, so it has no bar number".into(),
        ))
    } else {
        let more = (*i < end).then(|| toks[*i].1);
        more.map(|at| {
            (
                at,
                format!("`{}` does not go with `upbeat`", text_of(source, at)),
            )
        })
    };
    *i = end;
    if let Some((at, message)) = message {
        let help = "write `block upbeat {`; the bar behind it is bar 1";
        diags.push(err(source, "E0412", at, &message, Some(help)));
    }
    true
}

/// Whether the `print` of a block starts here, or its text without the word.
fn starts_print(source: &str, toks: &[(Tok, Span)], i: usize) -> bool {
    toks.get(i).is_some_and(|(tok, at)| {
        matches!(tok, Tok::Str(_) | Tok::BadStr)
            || text_of(source, *at).eq_ignore_ascii_case("print")
            // `prnt "Chorus"`.
            || matches!(toks.get(i + 1), Some((Tok::Str(_), _)))
                && crate::resolve::edit_distance(text_of(source, *at), "print") <= 2
    })
}

/// `print "Chorus"`, the last thing before the `{` of a block whose beginning is `head`, such as `block chorus`.
/// Leaves `i` at the `{`, or where a text without its closing quote took that too, at the end of the line, with
/// true.
fn block_print(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    head: &str,
    name: Option<&str>,
    diags: &mut Vec<Diagnostic>,
) -> (Option<String>, bool) {
    if !starts_print(source, toks, *i) {
        return (None, false);
    }
    let end = toks[*i..]
        .iter()
        .position(|(t, _)| matches!(t, Tok::LBrace | Tok::Newline))
        .map_or(toks.len(), |n| *i + n);
    let (first, rest) = (&toks[*i], &toks[*i + 1..end]);
    *i = end;
    let has_word = !matches!(first.0, Tok::Str(_) | Tok::BadStr);
    let args = if has_word {
        rest
    } else {
        &toks[end - rest.len() - 1..end]
    };
    let example = || {
        let name = name.unwrap_or("chorus").replace('-', " ");
        let mut letters = name.chars();
        let first = letters.next().map(|c| c.to_ascii_uppercase());
        first.into_iter().chain(letters).collect::<String>()
    };
    let write = |text: &str| format!("write `{head} print \"{text}\" {{`");
    let such_as = || format!("such as `{head} print \"{}\" {{`", example());
    let mut wrong = |at: Span, message: &str, help: String| {
        diags.push(err(source, "E0209", at, message, Some(&help)));
    };
    let Some((tok, at)) = args.first() else {
        wrong(first.1, "`print` needs a text in quotes", such_as());
        return (None, false);
    };
    let text = match tok {
        Tok::Str(text) => text.trim(),
        Tok::BadStr => {
            let text = text_of(source, *at).trim_start_matches('"');
            let text = text.trim_end().trim_end_matches('{').trim();
            let text = if text.is_empty() {
                example()
            } else {
                text.into()
            };
            let quote = Span {
                start: at.start,
                end: at.start + 1,
            };
            wrong(quote, "this `\"` is not closed on its line", write(&text));
            return (None, true);
        }
        _ => {
            let to = args.last().map_or(at.end, |(_, at)| at.end);
            let text = &source[at.start as usize..to as usize];
            let text = text.replace('"', "");
            let help = write(text.trim_matches([' ', ':', '\'', '‘', '’']));
            wrong(*at, "the text after `print` goes in quotes", help);
            return (None, false);
        }
    };
    if text.is_empty() {
        wrong(*at, "there is no text between the quotes", such_as());
    } else if !has_word {
        wrong(*at, "`print` goes before the text", write(text));
    } else if text_of(source, first.1) != "print" {
        let word = text_of(source, first.1);
        let message = match word.eq_ignore_ascii_case("print") {
            true => "`print` is written in small letters".into(),
            false => format!("`{word}` is written `print`"),
        };
        wrong(first.1, &message, write(text));
    } else if let Some((more, at)) = args.get(1) {
        match more {
            Tok::Str(more) => {
                let help = format!(
                    "put all of it in one pair of quotes, such as `print \"{text} {}\"`",
                    more.trim()
                );
                wrong(*at, "a block prints one text", help);
            }
            Tok::Name(w) if w == "free" => {
                let help = format!("write `{head} free print \"{text}\" {{`");
                wrong(*at, "`free` goes before `print`", help);
            }
            _ => {
                let message = "`block` needs `{` at the end of its line";
                wrong(*at, message, write(text));
            }
        }
    }
    (Some(text.to_string()), false)
}

/// The name of a block (contract 0.14, D3), if it has one: the bar numbers it has beside it are a mistake, and a
/// `free` before it too, which is the last thing that is given back. Leaves `i` behind them.
fn block_name(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    range: Option<BarRange>,
    diags: &mut Vec<Diagnostic>,
) -> (Option<(String, Span)>, Option<BarRange>, bool) {
    let word = |i: usize| {
        let (tok, at) = toks.get(i)?;
        let text = text_of(source, *at);
        let is_word = matches!(tok, Tok::Str(_))
            || *tok != Tok::BadStr && text.starts_with(|c: char| c.is_ascii_alphabetic());
        let is_line = matches!(toks.get(i + 1), Some((Tok::Colon, _)));
        (is_word && !is_line).then_some((text, *at))
    };
    let is_free = |i: usize| word(i).is_some_and(|(w, _)| w.eq_ignore_ascii_case("free"));
    // As a name could be written, or a name for an example.
    let slug = |text: &str| {
        let text = text.trim_matches('"').trim().to_ascii_lowercase();
        let text = text.replace([' ', '_'], "-");
        if is_name(&text) {
            text
        } else {
            "chorus".into()
        }
    };
    let mut wrong = |at: Span, message: &str, help: String| {
        diags.push(err(source, "E0209", at, message, Some(&help)));
    };
    if matches!(toks.get(*i + 1), Some((Tok::Str(_) | Tok::BadStr, _)))
        && starts_print(source, toks, *i)
    {
        return (None, range, false);
    }
    let free_before = is_free(*i)
        && word(*i + 1).is_some()
        && !is_free(*i + 1)
        && !starts_print(source, toks, *i + 1);
    let first = *i + usize::from(free_before);
    let Some((text, at)) = word(first).filter(|_| !is_free(first)) else {
        return (None, range, false);
    };
    let name = slug(text);
    let free_at = toks[*i].1;
    *i = first + 1;
    let mut words = vec![name.clone()];
    // What is printed comes last, and is read by itself.
    while let Some((more, _)) = word(*i).filter(|_| !is_free(*i) && !starts_print(source, toks, *i))
    {
        words.push(slug(more));
        *i += 1;
    }
    let numbers = match toks.get(*i) {
        Some((Tok::Int(_) | Tok::Range(..), at)) => {
            *i += 1;
            Some(*at)
        }
        _ => None,
    };
    // One mistake at a time.
    let both = |bars: Span| {
        let bars = text_of(source, bars);
        let message = "a block has bar numbers or a name, not both";
        let help = format!("write `block {name} {{` or `block {bars} {{`");
        (message, help)
    };
    if let Some(range) = range {
        let (message, help) = both(range.span);
        wrong(at, message, help);
    } else if let Some(bars) = numbers {
        let (message, help) = both(bars);
        wrong(bars, message, help);
    } else if words.len() > 1 {
        let help = format!("write `block {} {{`", words.join("-"));
        wrong(at, "a block's name is one word", help);
    } else if free_before {
        let help = format!("write `block {name} free {{`");
        wrong(free_at, "`free` goes after the name", help);
    } else if name == "times" {
        let message = "a block cannot be called `times`, which the `form` line uses";
        wrong(
            at,
            message,
            "choose another name, such as `block verse {`".into(),
        );
    } else if text.starts_with('"') {
        let help = format!("write `block {name} {{`");
        wrong(at, "a block's name has no quotes", help);
    } else if text.bytes().any(|b| b.is_ascii_uppercase()) {
        let help = format!("write `block {name} {{`");
        wrong(at, "a block's name is written in small letters", help);
    } else if !is_name(text) {
        let message = "a block's name has only letters, digits and `-`";
        let help = format!("such as `block {name} {{`");
        wrong(at, message, help);
    }
    (Some((name, at)), None, free_before)
}

/// `block [range | name] "{" { NL } { staff_line } "}"`, starting at the `block` keyword.
/// Leaves `i` after the closing brace.
fn block(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    diags: &mut Vec<Diagnostic>,
    known: &HashSet<String>,
    is_first: bool,
) -> Block {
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
    let upbeat = upbeat_word(source, toks, i, range, diags);
    let (name, range, free_before) = match upbeat {
        true => (None, range, false),
        false => block_name(source, toks, i, range, diags),
    };
    let is_free = |tok: Option<&(Tok, Span)>| matches!(tok, Some((Tok::Name(w), _)) if w == "free");
    // `Free`: read as the word it is.
    let capital = toks.get(*i).filter(|(tok, at)| {
        let text = &source[at.start as usize..at.end as usize];
        matches!(tok, Tok::Other(_) | Tok::Name(_))
            && text != "free"
            && text.eq_ignore_ascii_case("free")
    });
    if let Some((_, at)) = capital {
        *i += 1;
        let message = "`free` is written in small letters";
        let help = match &name {
            Some((name, _)) => format!("write `block {name} free {{`"),
            None => "such as `block 1 free {`".into(),
        };
        diags.push(err(source, "E0209", *at, message, Some(&help)));
    }
    // `free free`: said once, and read as one.
    let mut again = None;
    while is_free(toks.get(*i)) && is_free(toks.get(*i + 1)) {
        *i += 1;
        again = again.or(Some(toks[*i].1));
    }
    if let Some(at) = again {
        let bars = range.map_or("1", |r| text_of(source, r.span));
        let bars = name.as_ref().map_or(bars, |(name, _)| name);
        let help = format!("write `block {bars} free {{`");
        diags.push(err(
            source,
            "E0209",
            at,
            "`free` is written twice",
            Some(&help),
        ));
    }
    let free = free_before || capital.is_some() || is_free(toks.get(*i));
    if is_free(toks.get(*i)) && starts_print(source, toks, *i + 1) {
        *i += 1;
    }
    if let Some((Tok::Name(word), span)) = toks.get(*i)
        && word != "print"
        && matches!(
            toks.get(*i + 1),
            Some((Tok::LBrace | Tok::Int(_) | Tok::Range(..), _))
        )
    {
        *i += 1;
        // The wrong word, or the right one before the bar numbers: one error, then read on.
        let numbers = toks.get(*i).filter(|(tok, _)| *tok != Tok::LBrace);
        if let Some((_, at)) = numbers {
            *i += 1;
            is_free(toks.get(*i)).then(|| *i += 1);
            let text = &source[at.start as usize..at.end as usize];
            let message = format!("`{word}` goes after the bar numbers");
            let help = format!("write `block {text} free {{`");
            let known = free && range.is_none();
            let (message, help) = match known {
                true => (message.as_str(), help.as_str()),
                false => (
                    "`block` needs `{` at the end of its line",
                    "such as `block 1..2 {`",
                ),
            };
            diags.push(err(source, "E0209", *span, message, Some(help)));
        }
    }
    let called = name.as_ref().map(|(name, _)| name.as_str());
    let bars = called.or(range.map(|r| text_of(source, r.span)));
    let words = [Some("block"), bars, free.then_some("free")];
    let head: Vec<&str> = words.into_iter().flatten().collect();
    let (print, cut) = match upbeat {
        true => (None, false),
        false => block_print(source, toks, i, &head.join(" "), called, diags),
    };
    let mut block = Block {
        keyword_span,
        range,
        name,
        print,
        free,
        upbeat,
        lines: Vec::new(),
        key: None,
        scope: None,
    };
    // Without its `{`, still read the block's lines, so one mistake gives one error.
    let has_brace = cut || matches!(toks.get(*i), Some((Tok::LBrace, _)));
    if has_brace {
        *i += usize::from(!cut);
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
        let help = match &block.name {
            Some((name, _)) => format!("such as `block {name} {{`"),
            None => "such as `block 1..2 {`".into(),
        };
        diags.push(err(
            source,
            "E0209",
            keyword_span,
            "`block` needs `{` at the end of its line",
            Some(&help),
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
                let line = staff_line(source, toks, i, diags, known, true, is_first);
                block.lines.push(line);
            }
            Some((Tok::Other(d), _)) => {
                diags.push((**d).clone());
                *i = line_end(toks, *i);
            }
            // E0118: a `let` goes above the blocks.
            Some((Tok::Name(word), span)) if word == "let" => {
                let header_end = toks.get(*i).map_or(0, |_| {
                    toks[..*i]
                        .iter()
                        .rposition(|(t, _)| *t == Tok::LBrace)
                        .map_or(keyword_span.end, |n| toks[n].1.start) as usize
                });
                let header = source[keyword_span.start as usize..header_end].trim();
                diags.push(err(
                    source,
                    "E0118",
                    *span,
                    "a `let` goes at the top of the file or at the start of a key scope",
                    Some(&format!("move it above `{header}`")),
                ));
                *i = line_end(toks, *i);
            }
            Some((Tok::Name(word), span)) if word == "form" && stands_inside(toks, *i) => {
                let message = "the `form` line stands outside the blocks";
                let help = "write it below the last block";
                diags.push(err(source, "E0415", *span, message, Some(help)));
                *i = line_end(toks, *i);
            }
            // Another block, or a header, before this one's `}`: it was never closed.
            Some((Tok::Name(word), _))
                if matches!(
                    word.as_str(),
                    "block"
                        | "form"
                        | "title"
                        | "time"
                        | "tempo"
                        | "part"
                        | "key"
                        | "chord-symbols"
                        | "ornaments"
                        | "final-rit"
                        | "style"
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
            Some("put anything after `}` on the next line"),
        ));
        *i = line_end(toks, *i);
    }
    block
}

/// `let NAME = [chord]` (contract 0.6, D7), starting at the `let`. Reads the whole line and
/// defines the name if the line is right; every mistake is E0118.
fn let_line(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    file: &mut File,
    scope: Option<usize>,
    diags: &mut Vec<Diagnostic>,
) {
    let start = *i;
    let end = line_end(toks, start);
    *i = end;
    let shape = "a `let` is written `let name = [C4 E4 G4]`";
    let Some((Tok::Name(name), name_span)) = toks.get(start + 1).filter(|_| start + 1 < end) else {
        diags.push(err(source, "E0118", toks[start].1, shape, None));
        return;
    };
    if let Some(what) = playing_word(name) {
        diags.push(err(
            source,
            "E0118",
            *name_span,
            &format!("`{name}` is {what}, so it cannot name a chord"),
            Some("choose another name, such as `tri`"),
        ));
        return;
    }
    if reserved(name) || file.parts.iter().any(|p| p.name == *name) {
        let what = if reserved(name) {
            "is a word of the language"
        } else {
            "is already the name of a part"
        };
        diags.push(err(
            source,
            "E0118",
            *name_span,
            &format!("`{name}` {what}, so it cannot name a chord"),
            Some("choose another name, such as `tri`"),
        ));
        return;
    }
    if !matches!(toks.get(start + 2), Some((Tok::Equals, _))) || start + 2 >= end {
        diags.push(err(source, "E0118", *name_span, shape, None));
        return;
    }
    if start + 3 >= end || !matches!(toks[start + 3].0, Tok::LBracket) {
        let at = toks
            .get(start + 3)
            .filter(|_| start + 3 < end)
            .map_or(toks[start + 2].1, |t| t.1);
        diags.push(err(
            source,
            "E0118",
            at,
            "a `let` names one chord, written in brackets",
            Some(&format!("write `let {name} = [C4 E4 G4]`")),
        ));
        return;
    }
    let mut k = start + 3;
    let Some(mut chord) = parse_chord(source, toks, &mut k, diags, true) else {
        return;
    };
    if let Some((base, dots)) = chord.length {
        diags.push(err(
            source,
            "E0118",
            Span {
                start: chord.close.end,
                end: chord.span.end,
            },
            "a `let` names the notes, not a length",
            Some(&format!(
                "write the length where you use it, such as `{name}/{base}{}`",
                ".".repeat(dots as usize)
            )),
        ));
        chord.length = None;
    }
    if let Some(tie) = chord.tie.take() {
        diags.push(err(
            source,
            "E0118",
            tie,
            "a `let` names the notes, not a tie",
            Some(&format!(
                "write the tie where you use it, such as `{name}~`"
            )),
        ));
    }
    if let Some((_, at)) = chord.ornament.take() {
        let mark = &source[at.start as usize..at.end as usize];
        diags.push(err(
            source,
            "E0118",
            at,
            "a `let` names the notes, not an ornament",
            Some(&format!(
                "write the ornament where you use it, such as `{name}{mark}`"
            )),
        ));
    }
    if let Some((_, at)) = std::mem::take(&mut chord.marks).into_iter().next() {
        let mark = &source[at.start as usize..at.end as usize];
        diags.push(err(
            source,
            "E0118",
            at,
            "a `let` names the notes, not a mark",
            Some(&format!(
                "write the mark where you use it, such as `{name}{mark}`"
            )),
        ));
    }
    if let Some((_, extra)) = toks.get(k + 1).filter(|_| k + 1 < end) {
        diags.push(err(
            source,
            "E0118",
            *extra,
            "a `let` names one chord and nothing else",
            Some("remove what follows the `]`"),
        ));
    }
    file.lets.push(LetSyntax {
        name: name.clone(),
        name_span: *name_span,
        chord,
        scope,
    });
}

/// What to write instead of a word in a chord name, when that is plain: where an alteration
/// belongs if `after_quality`, else where the quality does.
fn name_word_help(after_quality: bool, word: &str) -> Option<String> {
    if after_quality {
        crate::chordname::alteration_help(word)
    } else {
        crate::chordname::quality_help(word)
    }
}

/// A chord from its `[` at `toks[*i]` to its `]`, with the pitches or the name inside. Leaves
/// `*i` on the last token it read. None when the chord is empty or not closed (reported).
/// `in_let` when a `let` names the chord, so its notes take no fingers.
fn parse_chord(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    diags: &mut Vec<Diagnostic>,
    in_let: bool,
) -> Option<ChordSyntax> {
    // Notes up to the `]`. A chord that is not closed, or holds anything but
    // pitches, is reported as a word that is not a note.
    let open = toks[*i].1;
    let mut notes: Vec<NoteSyntax> = Vec::new();
    let mut named: Option<NamedSyntax> = None;
    let mut want_bass = false;
    // A finger on a word of the chord's name, or after the `]`.
    let mut stray_finger: Option<Span> = None;
    let mut j = *i + 1;
    let mut closed = None;
    // The `{` of a `cresc` or `rit` inside the brackets, whose `}` belongs to the same mistake.
    let mut braces = 0;
    while let Some((t, sp)) = toks.get(j) {
        // E0216: `[C4 E4!tr]`. The note is read without it, so nothing else is reported.
        let undecorated = match t {
            Tok::Note(n) if n.ornament.is_some() || !n.marks.is_empty() => {
                diags.push(match (n.ornament, n.marks.first()) {
                    (None, Some((_, at))) => mark_in_chord(source, *at),
                    (Some((_, at)), _) => ornament_in_chord(source, at),
                    (None, None) => unreachable!("one of them is there"),
                });
                Some(Tok::Note(NoteSyntax {
                    ornament: None,
                    marks: Vec::new(),
                    ..n.clone()
                }))
            }
            _ => None,
        };
        match undecorated.as_ref().unwrap_or(t) {
            // E0216 again, after a chord's name or on its own: `[C4 maj7!tr]`, `[C4 E4 !tr]`.
            Tok::Loose(Sort::Ornament(_), _) => diags.push(ornament_in_chord(source, *sp)),
            Tok::Loose(Sort::Played(_), _) => diags.push(mark_in_chord(source, *sp)),
            // E0114: a named chord lists no notes, except the one after `bass`.
            Tok::Note(n) if named.is_some() => {
                if want_bass {
                    want_bass = false;
                    if n.octave.is_some() || n.length.is_some() || n.tie.is_some() {
                        // The bass is a letter and its sign: the octave comes from the chord.
                        let sign = match n.accidental {
                            Some(1) => "#",
                            Some(2) => "##",
                            Some(-1) => "b",
                            Some(-2) => "bb",
                            Some(_) => "=",
                            None => "",
                        };
                        diags.push(err(
                            source,
                            "E0115",
                            *sp,
                            &format!(
                                "`bass` takes a letter and its sign, not `{}`",
                                pitch_text(source, n)
                            ),
                            Some(&format!(
                                "write `bass {}{sign}`; the bass goes below the chord, and a length goes after the `]`",
                                n.letter.as_str()
                            )),
                        ));
                    }
                    stray_finger = stray_finger.or(n.finger.map(|(_, at)| at));
                    if let Some(named) = named.as_mut() {
                        named.bass = Some(n.clone());
                    }
                } else {
                    let help = named_notes_help(source, &notes, named.as_ref(), n);
                    diags.push(err(
                        source,
                        "E0114",
                        *sp,
                        "a named chord cannot also list notes",
                        Some(&help),
                    ));
                }
            }
            Tok::Note(n) => notes.push(n.clone()),
            // E0219: `[C4 p E4]/1`.
            Tok::Name(word) if is_dynamic(word) => {
                let at = match hand_after(source, toks, &mut j, *sp) {
                    Ok((_, at)) => at,
                    Err(_) => *sp,
                };
                let ends = toks[*i..]
                    .iter()
                    .find(|(t, _)| matches!(t, Tok::ChordEnd { .. } | Tok::Newline));
                let help = match ends {
                    _ if in_let => {
                        format!("write it where you use the chord, before its name: `{word} tri/1`")
                    }
                    Some((Tok::ChordEnd { .. }, end)) => moved_out(source, open.start, end.end, at),
                    _ => format!("such as `{word} [C4 E4]/1`"),
                };
                diags.push(err(
                    source,
                    "E0219",
                    at,
                    "a dynamic goes before the chord",
                    Some(&help),
                ));
            }
            // E0230: `[C4 "dolce" E4]/1`.
            Tok::Str(_) => {
                let message = "words for the player go before the chord";
                let help = format!("such as `{} [C4 E4]/1`", text_of(source, *sp));
                diags.push(err(source, "E0230", *sp, message, Some(&help)));
            }
            // E0224: `[C3 ped E3]/1`.
            Tok::Name(_) | Tok::Star if matches!(text_of(source, *sp), "ped" | "*") => {
                let word = text_of(source, *sp);
                let message = format!("`{word}` goes before the chord");
                let help = format!("such as `{word} [C3 E3]/1`");
                diags.push(err(source, "E0224", *sp, &message, Some(&help)));
            }
            // E0227: `[C4 clef treble E4]/1`.
            Tok::Name(word) if word == "clef" => {
                let read = read_clef(source, toks, &mut j);
                let shown = read.map_or("clef treble", |(_, at)| text_of(source, at));
                let help = format!("such as `{shown} [C4 E4]/1`");
                let message = "a clef goes before the chord";
                diags.push(err(source, "E0227", *sp, message, Some(&help)));
            }
            // E0228: `[C5 F5 trill-end { E5 }]/1`.
            Tok::Name(_) | Tok::Other(_)
                if opens_brace(toks, j) && trill_end_word(text_of(source, *sp)) =>
            {
                let message = "the end of a trill goes after the chord";
                let help = "such as `[C5 F5]/2!tr trill-end { E5 F }`";
                diags.push(err(source, "E0228", *sp, message, Some(help)));
                while toks[j].0 != Tok::LBrace {
                    j += 1;
                }
                braces += 1;
            }
            // E0219: `[C4 a-tempo E4]/1`.
            Tok::Name(word) if word == "a-tempo" => {
                let message = "`a-tempo` goes before the chord";
                let help = "such as `a-tempo [C4 E4]/1`";
                diags.push(err(source, "E0219", *sp, message, Some(help)));
            }
            // E0220: `[C4 rit { E4 }]/1`; E0225: `[C4 small { E4 }]/1`.
            Tok::Name(_) | Tok::Other(_)
                if opens_brace(toks, j) && braced_word(text_of(source, *sp)).is_some() =>
            {
                let (word, code) = braced_word(text_of(source, *sp)).expect("just looked");
                let message = format!("`{word}` goes around the chord");
                let help = format!("such as `{word} {{ [C4 E4]/1 }}`");
                diags.push(err(source, code, *sp, &message, Some(&help)));
                while toks[j].0 != Tok::LBrace {
                    j += 1;
                }
                braces += 1;
            }
            // E0222: `[C4 triplet { E4 }]/8`.
            Tok::Name(_) | Tok::Other(_)
                if (tuplet_word(text_of(source, *sp)).is_some()
                    || text_of(source, *sp) == "run")
                    && toks[j + 1..]
                        .iter()
                        .find(|(t, _)| !matches!(t, Tok::Int(_) | Tok::Colon | Tok::Fraction(..)))
                        .is_some_and(|(t, _)| *t == Tok::LBrace) =>
            {
                let message = format!("`{}` goes around the chord", text_of(source, *sp));
                let (code, help) = match text_of(source, *sp) {
                    "run" => ("E0223", "such as `run 1/4 { [C4 E4] D4 E4 }`"),
                    _ => ("E0222", "such as `triplet { [C4 E4]/8 D4 E4 }`"),
                };
                diags.push(err(source, code, *sp, &message, Some(help)));
                while toks[j].0 != Tok::LBrace {
                    j += 1;
                }
                braces += 1;
            }
            Tok::RBrace if braces > 0 => braces -= 1,
            // E0221: `[C4 tempo 60 E4]/1`.
            Tok::Name(word) if word == "tempo" => {
                let message = "a new tempo goes before the chord";
                let help = "such as `tempo 60 [C4 E4]/1`";
                diags.push(err(source, "E0221", *sp, message, Some(help)));
                j += tempo_args(source, &toks[j + 1..]).len();
            }
            // E0113: `[C4 bass E]` has no quality. The bass is read, so nothing else is reported.
            Tok::Name(word) if notes.len() == 1 && named.is_none() && word == "bass" => {
                diags.push(err(
                    source,
                    "E0113",
                    *sp,
                    "`bass` is not a chord quality",
                    Some(&format!(
                        "write a quality before `bass`: `[{} maj bass {}]`",
                        pitch_text(source, &notes[0]),
                        match toks.get(j + 1) {
                            Some((Tok::Note(n), _)) => pitch_text(source, n),
                            _ => "E",
                        }
                    )),
                ));
                want_bass = matches!(toks.get(j + 1), Some((Tok::Note(_), _)));
                named = Some(NamedSyntax {
                    root: (notes[0].letter, notes[0].accidental.unwrap_or(0)),
                    quality: WordSyntax {
                        text: word.clone(),
                        span: *sp,
                    },
                    alterations: Vec::new(),
                    bass: None,
                });
            }
            // The word after the root: the quality, then alterations, then `bass`.
            // A word the lexer could not read (`7b9`, `Maj7`) is one too when it is plain what
            // was meant (0.7, D11).
            Tok::Name(_) | Tok::Int(_) | Tok::Other(_)
                if notes.len() == 1
                    && (!matches!(t, Tok::Other(_))
                        || name_word_help(
                            named.is_some(),
                            &source[sp.start as usize..sp.end as usize],
                        )
                        .is_some()) =>
            {
                let text = source[sp.start as usize..sp.end as usize].to_string();
                match named.as_mut() {
                    None => {
                        if !crate::chordname::is_quality(&text) {
                            let help = name_word_help(false, &text).unwrap_or_else(|| {
                                format!("the qualities are {}", crate::chordname::quality_names())
                            });
                            diags.push(err(
                                source,
                                "E0113",
                                *sp,
                                &format!("`{text}` is not a chord quality"),
                                Some(&help),
                            ));
                        }
                        named = Some(NamedSyntax {
                            root: (notes[0].letter, notes[0].accidental.unwrap_or(0)),
                            quality: WordSyntax { text, span: *sp },
                            alterations: Vec::new(),
                            bass: None,
                        });
                    }
                    Some(_) if want_bass => {
                        diags.push(err(
                            source,
                            "E0115",
                            *sp,
                            "`bass` needs a note after it",
                            Some("write the bass note, such as `bass E`"),
                        ));
                        want_bass = false;
                    }
                    Some(n) if text == "bass" && n.bass.is_none() => want_bass = true,
                    Some(n) => {
                        if !crate::chordname::is_alteration(&text) {
                            diags.push(err(
                                source,
                                "E0113",
                                *sp,
                                &format!("`{text}` is not a chord alteration"),
                                Some(&name_word_help(true, &text).unwrap_or_else(|| {
                                    format!(
                                        "the alterations are {}",
                                        crate::chordname::alteration_names()
                                    )
                                })),
                            ));
                        }
                        n.alterations.push(WordSyntax { text, span: *sp });
                    }
                }
            }
            Tok::ChordEnd {
                length,
                tie,
                ornament,
                marks,
                finger,
            } => {
                stray_finger = stray_finger.or(*finger);
                closed = Some((*length, *tie, *ornament, marks.clone(), *sp));
                break;
            }
            Tok::Newline | Tok::RBrace | Tok::Pipe | Tok::RepeatSign { .. } => break,
            // `]/3`: the chord is closed, but its length is not one (E0103); the chord is read
            // with no length so nothing else is reported.
            Tok::Other(d) if source[sp.start as usize..].starts_with(']') => {
                diags.push((**d).clone());
                closed = Some((None, None, None, Vec::new(), *sp));
                break;
            }
            // E0109: `[C4 ~E4]` or `[C4 ~ E4]`: the `~` belongs to the pitch before it.
            Tok::StrayTie => {
                let help = match notes.last_mut() {
                    Some(n) if n.tie.is_none() => {
                        n.tie = Some(*sp);
                        format!(
                            "write `~` with no space, such as `{}~`",
                            pitch_text(source, n)
                        )
                    }
                    _ => "write `~` right after the pitch it joins".to_string(),
                };
                diags.push(err(
                    source,
                    "E0109",
                    *sp,
                    "a tie goes right after its note",
                    Some(&help),
                ));
            }
            // One error for the pair: `[C4 7(b9)]`, `[(C4 E4)]`.
            Tok::Paren(_) if toks[*i..j].iter().any(|(t, _)| matches!(t, Tok::Paren(_))) => {}
            Tok::Paren(_) if named.is_some() => {
                let message = "a chord name has no parentheses";
                let help = "write the alterations after the quality, such as `[C4 7 b9]`";
                diags.push(err(source, "E0113", *sp, message, Some(help)));
            }
            Tok::Paren(_) => {
                let message = "a slur goes around whole chords, outside the brackets";
                let help = "such as `([C4 E4]/2 [D4 F4])`";
                diags.push(err(source, "E0218", *sp, message, Some(help)));
            }
            // `[C4 E4 ^3]`: it says itself what is wrong.
            Tok::Other(d) if source[sp.start as usize..].starts_with('^') => {
                diags.push((**d).clone());
            }
            _ => {
                let text = &source[sp.start as usize..sp.end as usize];
                // `[C4 maj7^3]`: the word is read without its finger.
                if let Some(at) = text.find('^').filter(|&at| {
                    notes.len() == 1
                        && if named.is_some() {
                            crate::chordname::is_alteration(&text[..at])
                        } else {
                            crate::chordname::is_quality(&text[..at])
                        }
                }) {
                    stray_finger = stray_finger.or(Some(sub_span(*sp, at, text.len())));
                    let word = WordSyntax {
                        text: text[..at].to_string(),
                        span: sub_span(*sp, 0, at),
                    };
                    match named.as_mut() {
                        Some(named) => named.alterations.push(word),
                        None => {
                            named = Some(NamedSyntax {
                                root: (notes[0].letter, notes[0].accidental.unwrap_or(0)),
                                quality: word,
                                alterations: Vec::new(),
                                bass: None,
                            });
                        }
                    }
                } else if let Some(at) = text
                    .find('!')
                    .filter(|at| mark_name(source, &text[at + 1..], *sp).is_ok())
                {
                    // E0216: `[C4 maj7!tr]`.
                    let at = sub_span(*sp, at, text.len());
                    diags.push(match mark_name(source, text_at(source, at), at) {
                        Ok(Sort::Played(_)) => mark_in_chord(source, at),
                        _ => ornament_in_chord(source, at),
                    });
                } else if let Some(at) = sign_at(text)
                    .filter(|&at| at > 0 && text[..at].bytes().all(|b| b.is_ascii_alphanumeric()))
                {
                    // E0216: `[C4 maj7']`.
                    diags.push(mark_in_chord(source, sub_span(*sp, at, text.len())));
                } else {
                    diags.push(not_a_note(source, text, *sp));
                }
            }
        }
        j += 1;
    }
    if want_bass {
        diags.push(err(
            source,
            "E0115",
            open,
            "`bass` needs a note after it",
            Some("write the bass note, such as `bass E`"),
        ));
    }
    match closed {
        Some(_) if notes.is_empty() => {
            diags.push(err(
                source,
                "E0112",
                open,
                "a chord needs at least one note",
                Some("write the notes between the brackets, such as `[C4 E4 G4]`"),
            ));
            *i = j;
            None
        }
        Some((length, tie, ornament, marks, end)) => {
            // E0217: only the written-out notes of a chord in a bar have fingers. Said once, and
            // the chord is read without them, so nothing else is reported.
            let on_a_note = notes.iter().find_map(|n| n.finger).map(|(_, at)| at);
            let wrong = if in_let || named.is_some() {
                let first = [on_a_note, stray_finger].into_iter().flatten();
                first.min_by_key(|at| at.start)
            } else {
                stray_finger
            };
            if let Some(at) = wrong {
                let on = if in_let {
                    FingerOn::Let
                } else if named.is_some() {
                    FingerOn::Name
                } else {
                    FingerOn::Chord
                };
                diags.push(chord_finger(source, at, on));
                for n in &mut notes {
                    n.finger = None;
                }
            }
            // E0111: a chord has one length, written after the `]`. The pitch is
            // read without its length, so no bar error follows.
            let pitches: Vec<String> = notes
                .iter()
                .map(|n| {
                    let finger = n
                        .finger
                        .map_or("", |(_, at)| &source[at.start as usize..at.end as usize]);
                    format!("{}{finger}", pitch_text(source, n))
                })
                .collect();
            let shown = length
                .or_else(|| notes.iter().find_map(|n| n.length))
                .map_or(String::new(), |(base, dots)| {
                    format!("/{base}{}", ".".repeat(dots as usize))
                });
            for n in notes.iter().filter(|n| n.length.is_some()) {
                let text = source[n.span.start as usize..n.span.end as usize].trim_end_matches('~');
                diags.push(err(
                    source,
                    "E0111",
                    n.span,
                    &format!("`{text}` has a length, but a chord has one length, after the `]`"),
                    Some(&format!(
                        "write the length once, after the `]`, such as `[{}]{shown}`",
                        pitches.join(" ")
                    )),
                ));
            }
            *i = j;
            Some(ChordSyntax {
                notes,
                named,
                length,
                tie,
                ornament,
                marks,
                sym: None,
                label: None,
                open,
                close: Span {
                    start: end.start,
                    end: end.start + 1,
                },
                span: Span {
                    start: open.start,
                    end: end.end,
                },
            })
        }
        None => {
            // E0110. The chord is read as closed at the end of the line, so no
            // second error follows (a length it lacks is not reported either).
            let help = match notes.last() {
                Some(n) => format!(
                    "write `]` after the last pitch, such as `{}]`",
                    pitch_text(source, n)
                ),
                None => "write `]` to close it".to_string(),
            };
            diags.push(err(
                source,
                "E0110",
                open,
                "the chord opened here is not closed",
                Some(&help),
            ));
            *i = j - 1;
            None
        }
    }
}

/// `staff_ref ":" bar { "|" bar } [ "|" ]`, starting at the staff name. Stops
/// before the newline or a closing brace. `opens_piece`: no block stands before it.
fn staff_line(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    diags: &mut Vec<Diagnostic>,
    known: &HashSet<String>,
    in_block: bool,
    opens_piece: bool,
) -> StaffLine {
    let (Tok::Name(name), span) = &toks[*i] else {
        unreachable!("called on a staff name")
    };
    let mut line = StaffLine {
        staff: name.clone(),
        staff_span: *span,
        bars: vec![Vec::new()],
        pipes: Vec::new(),
        repeats: Vec::new(),
        endings: Vec::new(),
        jumps: Vec::new(),
        dynamics: Vec::new(),
        hairpins: Vec::new(),
        words: Vec::new(),
        slurs: Vec::new(),
        tempos: Vec::new(),
        bends: Vec::new(),
        tuplets: Vec::new(),
        pedals: Vec::new(),
        small: Vec::new(),
        octaves: Vec::new(),
        clefs: Vec::new(),
        trill_ends: Vec::new(),
    };
    // Where each token would go, with the number of errors before it was read: a place whose
    // token gave an error holds a note that could not be read (see `grace_places`), unless the
    // token was not meant as one.
    let mut places: Vec<(usize, usize, usize, bool)> = Vec::new();
    // The braces whose `}` is still to come, the innermost last.
    let mut open: Vec<OpenBraces> = Vec::new();
    // How many words had no `{`, whose `}` may still come.
    let mut unopened = 0;
    // True when the rest of the line was not read, after an error that says so.
    let mut skipped = false;
    *i += 2;
    while let Some((tok, span)) = toks.get(*i) {
        let bar = line.bars.len() - 1;
        let text = &source[span.start as usize..span.end as usize];
        places.push((bar, line.bars[bar].len(), diags.len(), may_be_note(text)));
        match tok {
            Tok::RBrace if open.last().is_some_and(|b| b.what == Braced::Wrong) => {
                open.pop();
            }
            Tok::RBrace if open.last().is_some_and(|b| b.what == Braced::Unclosed) => {}
            // `cresc C5/4 D }`: the `{` is missing, which is reported already.
            Tok::RBrace if unopened > 0 && open.is_empty() && !closes_block(toks, *i, in_block) => {
                unopened -= 1;
            }
            Tok::RBrace if !open.is_empty() => {
                let b = open.pop().expect("just looked");
                let (from, to, span) = (b.from, (bar, line.bars[bar].len()), b.span);
                let empty = line.bars[from.0..].iter().all(Vec::is_empty) || from == to;
                let after_grace = matches!(line.bars[bar].last(), Some(BarItem::Grace(_)));
                match b.what {
                    // `rit { dim { C5/2 acciaccatura { D5 } } } E` is one mistake.
                    Braced::Bend(_) if after_grace && diags.len() > b.errors => {}
                    _ if after_grace => {
                        let message = match b.what {
                            Braced::Bend(kind) => format!("`{}`", kind.word()),
                            Braced::Tuplet(_, word) => format!("a {word}"),
                            Braced::Run(_) => "a run".into(),
                            Braced::Small => "`small`".into(),
                            Braced::Octave(way) => format!("`{}`", way.word()),
                            Braced::Ending(_) => "an ending".into(),
                            _ => "a hairpin".into(),
                        } + " cannot end between grace notes and their note";
                        let help = "write the `}` after the note";
                        diags.push(err(source, b.code, toks[*i].1, &message, Some(help)));
                    }
                    _ if empty && diags.len() > b.errors => {}
                    _ if empty => {
                        let word = text_of(source, span);
                        let message = format!("`{word} {{ }}` has no notes in it");
                        diags.push(err(source, b.code, span, &message, None));
                    }
                    Braced::Hairpin(kind, hand) => line.hairpins.push(HairpinSyntax {
                        kind,
                        hand,
                        from,
                        to,
                        arrives: None,
                        before_barline: None,
                        span,
                    }),
                    Braced::Bend(kind) => line.bends.push(BendSyntax {
                        kind,
                        words: b.words,
                        from,
                        to,
                        span,
                    }),
                    Braced::Ending(number) => {
                        // Closed by a sign or a `|` inside the braces, or by what comes behind them.
                        let closed = line.bars[bar].is_empty();
                        line.endings.push(EndingSyntax {
                            number,
                            bars: (from.0, bar + usize::from(!closed)),
                            span,
                        });
                        let word = text_of(source, span);
                        match toks.get(*i + 1) {
                            Some((Tok::Pipe | Tok::RepeatSign { .. }, next)) if closed => {
                                let sign = toks[*i - 1].1;
                                *i += 1;
                                // `ending 1 { D/1 :| } | E/1`: what is wrong is that no other one follows.
                                let follows = toks.get(*i + 1).map(|t| text_of(source, t.1));
                                let is_last =
                                    text_of(source, sign) == ":|" && follows != Some("ending");
                                let both = Span {
                                    start: sign.start,
                                    end: next.end,
                                };
                                let message = "there is a barline on both sides of this `}`";
                                let help = if text_of(source, sign) == ":|" {
                                    format!("leave out the `{}` behind it", text_of(source, *next))
                                } else {
                                    "leave out the one before it".into()
                                };
                                if !is_last {
                                    diags.push(err(source, "E0411", both, message, Some(&help)));
                                }
                            }
                            None | Some((Tok::Newline | Tok::RBrace, _)) => {}
                            Some((Tok::Pipe | Tok::RepeatSign { .. }, _)) => {}
                            _ if closed => {}
                            Some((_, next)) => {
                                if text_of(source, *next) != "ending" {
                                    let message = format!("a new bar starts after `{word} {{ }}`");
                                    let help = "write `|` after the `}`";
                                    diags.push(err(source, "E0411", *next, &message, Some(help)));
                                }
                                line.bars.push(Vec::new());
                                line.pipes.push(toks[*i].1);
                            }
                        }
                    }
                    Braced::Small => line.small.push(SmallSyntax {
                        place: [from, to],
                        span,
                    }),
                    Braced::Octave(way) => {
                        let items = line.bars[from.0..].iter().enumerate();
                        let mut inside = items.flat_map(|(n, bar)| {
                            let skipped = if n == 0 { from.1 } else { 0 };
                            bar.iter().skip(skipped)
                        });
                        if inside.all(|i| matches!(i, BarItem::Rest(_) | BarItem::BarRest(..))) {
                            let message = format!("`{} {{ }}` has no notes in it", way.word());
                            diags.push(err(source, b.code, span, &message, None));
                        } else {
                            line.octaves.push(OctaveSyntax {
                                place: [from, to],
                                sounds: way,
                                span,
                            });
                        }
                    }
                    Braced::Run(length) => {
                        let written = text_of(source, span);
                        match read_run(source, &line, (from, to), length, written, span) {
                            Err(d) if diags.len() == b.errors => diags.push(*d),
                            Err(_) => {}
                            Ok(sharing) => line.tuplets.push(TupletSyntax {
                                sharing,
                                word: "run",
                                from,
                                to,
                                close: toks[*i].1,
                            }),
                        }
                    }
                    Braced::Tuplet(ratio, word) => {
                        let mut inside = line.bars.iter().enumerate().flat_map(|(n, bar)| {
                            bar.iter().enumerate().map(move |(j, item)| ((n, j), item))
                        });
                        let rest = inside.find_map(|(at, item)| match item {
                            BarItem::BarRest(span, _) if from <= at && at < to => Some(*span),
                            _ => None,
                        });
                        if let Some(rest) = rest {
                            let message = format!("`R` cannot stand inside a {word}");
                            let help = "write a rest of one length, such as `r/8`";
                            diags.push(err(source, "E0222", rest, &message, Some(help)));
                        }
                        line.tuplets.push(TupletSyntax {
                            sharing: Sharing::Ratio(ratio),
                            word,
                            from,
                            to,
                            close: toks[*i].1,
                        });
                    }
                    Braced::Wrong | Braced::Unclosed => unreachable!("taken above"),
                }
            }
            Tok::Newline | Tok::RBrace => break,
            Tok::Note(n) => line
                .bars
                .last_mut()
                .expect("one bar")
                .push(BarItem::Note(n.clone())),
            Tok::LBracket => {
                if let Some(chord) = parse_chord(source, toks, i, diags, false) {
                    line.bars
                        .last_mut()
                        .expect("one bar")
                        .push(BarItem::Chord(Box::new(chord)));
                }
            }
            Tok::ChordEnd { .. } => {
                let text = &source[span.start as usize..span.end as usize];
                diags.push(not_a_note(source, text, *span));
            }
            Tok::BarRest(marks) => line
                .bars
                .last_mut()
                .expect("one bar")
                .push(BarItem::BarRest(*span, marks.clone())),
            Tok::Rest(r) => line
                .bars
                .last_mut()
                .expect("one bar")
                .push(BarItem::Rest(r.clone())),
            // `C4/2)~`: the tie goes on, so the slur cannot end here.
            Tok::StrayTie if after_close(source, *span) => {
                diags.push(err(
                    source,
                    "E0109",
                    *span,
                    "a tie goes right after its note",
                    Some("write the `)` after the last note of the tie"),
                ));
            }
            Tok::StrayTie => {
                // E0109: the `~` belongs to the note before it, which is read as tied.
                let across_barline = line.bars.last().is_some_and(Vec::is_empty);
                let before = line.bars.iter_mut().rev().find_map(|b| b.last_mut());
                let help = match before {
                    Some(BarItem::Note(n)) if n.tie.is_none() => {
                        n.tie = Some(*span);
                        let text = &source[n.span.start as usize..n.span.end as usize];
                        if across_barline {
                            format!(
                                "write the `~` right after the note, before the `|`, such as `{text}~ |`"
                            )
                        } else {
                            format!("write `~` with no space, such as `{text}~`")
                        }
                    }
                    Some(BarItem::Chord(c)) if c.tie.is_none() => {
                        c.tie = Some(*span);
                        let text = &source[c.span.start as usize..c.span.end as usize];
                        format!("write `~` with no space, such as `{text}~`")
                    }
                    Some(BarItem::Repeat(r)) if r.tie.is_none() => {
                        r.tie = Some(*span);
                        let text = &source[r.span.start as usize..r.span.end as usize];
                        format!("write `~` with no space, such as `{text}~`")
                    }
                    _ => "write `~` right after the note it joins, such as `C4/2~`".to_string(),
                };
                diags.push(err(
                    source,
                    "E0109",
                    *span,
                    "a tie goes right after its note",
                    Some(&help),
                ));
            }
            Tok::Paren(open) => {
                match misplaced_paren(source, &line, *open, *span) {
                    Some(d) => {
                        // `( )`: the pair is one mistake.
                        if !open {
                            line.slurs.pop();
                        }
                        diags.push(d);
                    }
                    None => line.slurs.push(ParenSyntax {
                        open: *open,
                        bar,
                        item: line.bars[bar].len(),
                        span: *span,
                    }),
                }
            }
            Tok::Pipe => match beside_a_sign(source, &line, toks, *i) {
                Some(d) => diags.push(d),
                None => {
                    line.bars.push(Vec::new());
                    line.pipes.push(*span);
                }
            },
            Tok::RepeatSign { ends, starts } => {
                let inside = open.iter().find(|b| matches!(b.what, Braced::Ending(_)));
                let is_last = matches!(toks.get(*i + 1), Some((Tok::RBrace, _)));
                if let Some(d) = beside_a_sign(source, &line, toks, *i) {
                    diags.push(d);
                } else if let Some(d) = inside.and_then(|_| times_in_ending(source, toks, *i)) {
                    diags.push(d);
                    line.bars.push(Vec::new());
                    line.pipes.push(*span);
                    *i += 2;
                } else if let Some(ending) = inside.filter(|_| *starts || !is_last) {
                    let word = text_of(source, ending.span);
                    let (message, help) = if *starts {
                        let message = format!("`{text}` cannot stand inside `{word} {{ }}`");
                        (message, "a new section starts behind the last ending")
                    } else {
                        let message =
                            format!("this `:|` closes `{word}`, so nothing comes after it there");
                        (message, "write the `}` right after it")
                    };
                    diags.push(err(source, "E0411", *span, &message, Some(help)));
                    if !line.bars[bar].is_empty() {
                        line.bars.push(Vec::new());
                        line.pipes.push(*span);
                    }
                } else if *ends && line.pipes.is_empty() && line.bars[0].is_empty() {
                    let message = format!("there is no bar before this `{text}`");
                    let help = if *starts && opens_piece {
                        "write `|:` here"
                    } else if *starts {
                        "write `|:` here, and `:|` at the end of the line of the block before"
                    } else {
                        "it goes after the last bar of a repeated section, such as `|: C5/1 | D :|`"
                    };
                    diags.push(err(source, "E0408", *span, &message, Some(help)));
                } else {
                    // At the start of a line, `|:` closes no bar.
                    if !(line.pipes.is_empty() && line.bars[0].is_empty()) {
                        line.bars.push(Vec::new());
                        line.pipes.push(*span);
                    }
                    let signs = [(*ends, false), (*starts, true)];
                    let signs = signs.into_iter().filter(|(is, _)| *is);
                    line.repeats.extend(signs.map(|(_, starts)| RepeatSign {
                        starts,
                        after: line.bars.len() - 1,
                        times: 2,
                        span: *span,
                    }));
                    if *ends {
                        sign_times(source, toks, i, &mut line, diags);
                    }
                }
            }
            // `r4` inside a bar: a rest with an octave. It keeps its (carried) length.
            Tok::Name(word) if rest_octave_suffix(word).is_some() => {
                diags.push(err(
                    source,
                    "E0107",
                    *span,
                    "a rest has no octave",
                    Some(&match rest_octave_suffix(word).unwrap_or_default() {
                        // A bare `r4`: the first rest of a line needs a length.
                        "" => "write `r/4`, or just `r` once a length is set".to_string(),
                        suffix => format!("write `r{suffix}`"),
                    }),
                ));
                line.bars
                    .last_mut()
                    .expect("one bar")
                    .push(BarItem::Rest(RestSyntax {
                        hidden: false,
                        length: None,
                        marks: Vec::new(),
                        span: *span,
                    }));
            }
            Tok::Repeat(r) => line
                .bars
                .last_mut()
                .expect("one bar")
                .push(BarItem::Repeat(r.clone())),
            // A bare `q`: the last chord again, with the running length.
            Tok::Name(word) if word == "q" => {
                line.bars
                    .last_mut()
                    .expect("one bar")
                    .push(BarItem::Repeat(RepeatSyntax {
                        length: None,
                        tie: None,
                        ornament: None,
                        marks: Vec::new(),
                        span: *span,
                    }))
            }
            // A bare `r`: a rest whose length carries.
            Tok::Name(word) if word == "r" => {
                line.bars
                    .last_mut()
                    .expect("one bar")
                    .push(BarItem::Rest(RestSyntax {
                        hidden: false,
                        length: None,
                        marks: Vec::new(),
                        span: *span,
                    }))
            }
            Tok::Mark(show) => {
                // `!sym` and `!nosym` belong to the chord right before them.
                let word = if *show { "!sym" } else { "!nosym" };
                match line.bars.last_mut().and_then(|bar| bar.last_mut()) {
                    Some(BarItem::Chord(c)) if c.named.is_some() && c.sym.is_none() => {
                        c.sym = Some((*show, *span));
                    }
                    Some(BarItem::Use(u)) if u.sym.is_none() => u.sym = Some((*show, *span)),
                    // The first mark stands.
                    item @ Some(BarItem::Chord(_) | BarItem::Use(_))
                        if !matches!(&item, Some(BarItem::Chord(c)) if c.sym.is_none()) =>
                    {
                        diags.push(err(
                            source,
                            "E0116",
                            *span,
                            "this chord is already marked",
                            None,
                        ));
                    }
                    _ => diags.push(err(
                        source,
                        "E0116",
                        *span,
                        &format!("`{word}` marks a named chord, and nothing before it is one"),
                        Some(&format!(
                            "write the chord with a name, such as `[C4 maj]/1 {word}`, or remove the mark"
                        )),
                    )),
                }
            }
            // An ornament with a space before it (E0120), or right after `!sym`. It is read as
            // meant for what is before it.
            Tok::Loose(mark, touching) => {
                let after_rest = matches!(
                    line.bars.last().and_then(|bar| bar.last()),
                    Some(BarItem::Rest(_) | BarItem::BarRest(..))
                );
                let place = match line.bars.last_mut().and_then(|bar| bar.last_mut()) {
                    Some(BarItem::Note(n)) => Some((&mut n.ornament, &mut n.marks, n.span)),
                    Some(BarItem::Chord(c)) => Some((&mut c.ornament, &mut c.marks, c.span)),
                    Some(BarItem::Repeat(r)) => Some((&mut r.ornament, &mut r.marks, r.span)),
                    Some(BarItem::Use(u)) => Some((&mut u.ornament, &mut u.marks, u.span)),
                    _ => None,
                };
                let twice = match (&place, mark) {
                    (Some((Some(_), _, _)), Sort::Ornament(_)) => {
                        Some(second_ornament(source, *span))
                    }
                    (Some((_, marks, _)), Sort::Played(m)) => second_mark(source, marks, *m, *span),
                    _ => None,
                };
                match place {
                    _ if after_rest && !touching => diags.push(match mark {
                        Sort::Ornament(_) => {
                            let message = "a rest cannot have an ornament";
                            err(source, "E0216", *span, message, None)
                        }
                        Sort::Played(Mark::Fermata)
                            if matches!(
                                line.bars.last().and_then(|bar| bar.last()),
                                Some(BarItem::Rest(RestSyntax { hidden: true, .. }))
                            ) =>
                        {
                            hidden_fermata(source, *span)
                        }
                        Sort::Played(Mark::Fermata) => {
                            let rest = line.bars.last().and_then(|bar| bar.last());
                            let on = rest.map_or("r/4", |r| text_of(source, r.span()));
                            let message = "`!fermata` goes right after its rest, with no space";
                            let help = format!("`{on}!fermata`");
                            err(source, "E0120", *span, message, Some(&help))
                        }
                        Sort::Played(m) => rest_mark(source, *m, *span),
                    }),
                    _ if twice.is_some() => diags.extend(twice),
                    _ if !touching => {
                        let on = place.map_or("C4/1", |(_, _, at)| {
                            &source[at.start as usize..at.end as usize]
                        });
                        let mark = match text.trim_end_matches('~') {
                            "'-" => "-'",
                            mark => mark,
                        };
                        let tie = if on.ends_with('~') || text.ends_with('~') {
                            "~"
                        } else {
                            ""
                        };
                        let on = on.trim_end_matches('~');
                        let (message, close) = if after_close(source, *span) {
                            (format!("`{text}` goes before the `)`"), ")")
                        } else {
                            let message =
                                format!("`{text}` goes right after its note, with no space");
                            (message, "")
                        };
                        let help = format!("`{on}{mark}{tie}{close}`");
                        diags.push(err(source, "E0120", *span, &message, Some(&help)));
                    }
                    Some((ornament, marks, _)) => match mark {
                        Sort::Ornament(named) => *ornament = Some((*named, *span)),
                        Sort::Played(m) => marks.push((*m, *span)),
                    },
                    // Right after something that was reported already.
                    None => {}
                }
            }
            // `C4/1!tr:above`, `C4/1':above`, `C4/1^3 :below`: a side that is not right after a finger.
            Tok::Colon if side_after(toks, *i).is_some() => {
                let (side, end) = side_after(toks, *i).expect("just looked");
                let at = Span {
                    start: span.start,
                    end,
                };
                let line = source[..span.start as usize].rsplit('\n').next();
                let line = without_brackets(line.unwrap_or(""));
                let before = line.rsplit(char::is_whitespace).next().unwrap_or("");
                let sign = sign_at(before);
                let bang = before.rfind('!');
                let name = bang.map_or("", |n| before[n + 1..].trim_end_matches('_'));
                let is_played = matches!(mark_name(source, name, at), Ok(Sort::Played(_)));
                diags.push(
                    if sign.max(bang.filter(|_| is_played)) > before.rfind('^') {
                        err(
                            source,
                            "E0120",
                            at,
                            "only a finger takes a side",
                            Some(&format!(
                                "remove `:{side}`; the mark prints on the correct side by itself"
                            )),
                        )
                    } else if bang > before.rfind('^') {
                        err(
                            source,
                            "E0120",
                            at,
                            "an ornament always prints above its note",
                            Some(&format!("remove `:{side}`")),
                        )
                    } else {
                        err(
                            source,
                            "E0217",
                            at,
                            &format!("`:{side}` goes right after a finger, with no space"),
                            Some(&format!("such as `^3:{side}`")),
                        )
                    },
                );
                *i += 1;
            }
            Tok::Use(u) => line
                .bars
                .last_mut()
                .expect("one bar")
                .push(BarItem::Use(u.clone())),
            // A hairpin. `dim` and `cresc` may still name a chord, when no `{` follows.
            Tok::Name(_) | Tok::Other(_)
                if hairpin_word(text).is_some()
                    && (!known.contains(text) || opens_brace(toks, words_after(toks, *i))) =>
            {
                let (kind, right) = hairpin_word(text).expect("just looked");
                let hand = hand_after(source, toks, i, *span);
                let own_words = (words_after(toks, *i) > *i).then(|| toks[*i + 1].1);
                *i = words_after(toks, *i);
                let braced = matches!(toks.get(*i + 1), Some((Tok::LBrace, _)));
                let after_grace = matches!(line.bars[bar].last(), Some(BarItem::Grace(_)));
                let whole = hand.as_ref().map_or(*span, |(_, at)| *at);
                let shown = kind_word(kind);
                let inside = open.iter().any(|b| matches!(b.what, Braced::Hairpin(..)));
                let mut wrong = |message: &str, help: Option<String>| {
                    diags.push(err(source, "E0220", whole, message, help.as_deref()));
                };
                if let Err(d) = &hand {
                    diags.push(d.clone());
                } else if !right {
                    wrong(
                        &format!("`{text}` is written `{shown}`"),
                        Some(format!("such as `{shown} {{ C5/4 D E F }}`")),
                    );
                    unopened += usize::from(!braced);
                } else if let Some(at) = own_words {
                    let words = text_of(source, at);
                    wrong(
                        &format!("`{shown}` takes no words"),
                        Some(format!(
                            "write them before it, such as `{words} {shown} {{ C5/4 D E F }}`"
                        )),
                    );
                    unopened += usize::from(!braced);
                } else if inside && braced {
                    wrong("a hairpin cannot start inside another", None);
                } else if !braced {
                    wrong(
                        &format!("`{shown}` needs braces around its notes"),
                        Some(format!("such as `{shown} {{ C5/4 D E F }}`")),
                    );
                    unopened += 1;
                } else if after_grace {
                    wrong(
                        "a hairpin goes before the grace notes",
                        Some(format!(
                            "such as `{shown} {{ acciaccatura {{ D5 }} C5/4 }}`"
                        )),
                    );
                }
                if braced {
                    *i += 1;
                    let hand = hand.ok().and_then(|(hand, _)| hand);
                    open.push(OpenBraces {
                        words: None,
                        what: if closing_brace(toks, *i).is_none() {
                            Braced::Unclosed
                        } else if inside {
                            Braced::Wrong
                        } else {
                            Braced::Hairpin(kind, hand)
                        },
                        from: (bar, line.bars[bar].len()),
                        span: whole,
                        brace: toks[*i].1,
                        errors: diags.len(),
                        code: "E0220",
                    });
                }
            }
            // `poco rit { … }`.
            Tok::Name(word)
                if matches!(word.as_str(), "poco" | "molto")
                    && !known.contains(word)
                    && toks
                        .get(*i + 1)
                        .is_some_and(|(_, at)| bend_word(text_of(source, *at)).is_some()) =>
            {
                let at = toks[*i + 1].1;
                let kind = bend_word(text_of(source, at)).expect("just looked").0;
                let shown = kind.word();
                let message = format!("`{word}` goes in the words that `{shown}` prints");
                let help = format!("such as `{shown} \"{word} {shown}.\" {{ C5/4 D E F }}`");
                let whole = Span {
                    start: span.start,
                    end: at.end,
                };
                diags.push(err(source, "E0220", whole, &message, Some(&help)));
                *i += 1;
                if opens_brace(toks, *i) {
                    while toks[*i].0 != Tok::LBrace {
                        *i += 1;
                    }
                    open.push(OpenBraces {
                        what: match closing_brace(toks, *i) {
                            None => Braced::Unclosed,
                            Some(_) => Braced::Wrong,
                        },
                        words: None,
                        from: (bar, line.bars[bar].len()),
                        span: whole,
                        brace: toks[*i].1,
                        errors: diags.len(),
                        code: "E0220",
                    });
                } else {
                    unopened += 1;
                }
            }
            // `rit { … }` or `accel { … }`, read like a hairpin. A `"` that is not closed has its own error.
            Tok::Name(_) | Tok::Other(_)
                if bend_word(text).is_some()
                    && matches!(toks.get(*i + 1), Some((Tok::BadStr, _))) => {}
            Tok::Name(_) | Tok::Other(_)
                if bend_word(text).is_some()
                    && (!known.contains(text) || opens_brace(toks, words_after(toks, *i))) =>
            {
                let (kind, right) = bend_word(text).expect("just looked");
                let shown = kind.word();
                let hand = matches!(toks.get(*i + 1), Some((Tok::Colon, _)));
                let whole = match hand_after(source, toks, i, *span) {
                    Ok((_, at)) => at,
                    Err(_) => Span {
                        start: span.start,
                        end: toks[*i].1.end,
                    },
                };
                let words: Vec<&(Tok, Span)> =
                    toks[*i + 1..=words_after(toks, *i)].iter().collect();
                *i += words.len();
                // `rit poco { … }`.
                let how_much = toks.get(*i + 1).and_then(|(tok, _)| match tok {
                    Tok::Name(word) if matches!(word.as_str(), "poco" | "molto") => Some(word),
                    _ => None,
                });
                let how_much = how_much.filter(|word| !known.contains(*word));
                *i += usize::from(how_much.is_some());
                let printed = words.iter().find_map(|(tok, _)| match tok {
                    Tok::Str(text) => Some(text.trim().to_string()),
                    _ => None,
                });
                let braced = matches!(toks.get(*i + 1), Some((Tok::LBrace, _)));
                let after_grace = matches!(line.bars[bar].last(), Some(BarItem::Grace(_)));
                let outer = open.iter().find_map(|b| match b.what {
                    Braced::Bend(kind) => Some(kind.word()),
                    _ => None,
                });
                let such_as = || Some(format!("such as `{shown} {{ C5/4 D E F }}`"));
                let wrong = if hand {
                    let message = format!("`{shown}` is for everyone, so it takes no hand");
                    Some((message, such_as()))
                } else if !right {
                    Some((format!("`{text}` is written `{shown}`"), such_as()))
                } else if let Some(word) = how_much {
                    let message = format!("`{word}` goes in the words that `{shown}` prints");
                    let help = format!("such as `{shown} \"{word} {shown}.\" {{ C5/4 D E F }}`");
                    Some((message, Some(help)))
                } else if !braced {
                    let message = format!("`{shown}` needs braces around its notes");
                    let help = words.first().map(|(_, at)| {
                        let words = text_of(source, *at);
                        format!("such as `{shown} {words} {{ C5/4 D E F }}`")
                    });
                    Some((message, help.or_else(such_as)))
                } else if printed.as_ref().is_some_and(String::is_empty) {
                    Some(("these words are empty".into(), such_as()))
                } else if words.len() > 1 {
                    let one = format!("`{shown} \"{}\" {{`", joined(source, &words));
                    let message = format!("`{shown}` prints one text");
                    Some((message, Some(format!("write the words together: {one}"))))
                } else if let Some(outer) = outer {
                    let message = format!("`{shown}` cannot start inside `{outer} {{ }}`");
                    let help = format!("close the `{outer}` before it");
                    Some((message, Some(help)))
                } else if after_grace {
                    let help = format!("such as `{shown} {{ acciaccatura {{ D5 }} C5/4 }}`");
                    Some((format!("`{shown}` goes before the grace notes"), Some(help)))
                } else {
                    None
                };
                if let Some((message, help)) = wrong {
                    diags.push(err(source, "E0220", whole, &message, help.as_deref()));
                }
                if !braced {
                    unopened += 1;
                }
                if braced {
                    *i += 1;
                    open.push(OpenBraces {
                        what: match outer {
                            _ if closing_brace(toks, *i).is_none() => Braced::Unclosed,
                            Some(_) => Braced::Wrong,
                            None => Braced::Bend(kind),
                        },
                        words: printed,
                        from: (bar, line.bars[bar].len()),
                        span: whole,
                        brace: toks[*i].1,
                        errors: diags.len(),
                        code: "E0220",
                    });
                }
            }
            // `ending 1 { … }`: whole bars.
            Tok::Name(_)
                if ending_word(text)
                    && (!known.contains(text)
                        || matches!(toks.get(*i + 1), Some((Tok::LBrace | Tok::Int(_), _)))) =>
            {
                let number = match toks.get(*i + 1) {
                    Some((Tok::Int(n), _)) => {
                        *i += 1;
                        Some(*n)
                    }
                    _ => None,
                };
                let whole = Span {
                    start: span.start,
                    end: toks[*i].1.end,
                };
                let shown = text_of(source, whole);
                let braced = matches!(toks.get(*i + 1), Some((Tok::LBrace, _)));
                let outer = open.last().filter(|b| b.what != Braced::Unclosed);
                let such_as = "such as `ending 1 { D/1 :| } ending 2 { E/1 }`";
                let wrong = if text != "ending" {
                    Some((format!("`{text}` is written `ending`"), such_as))
                } else if number.is_none() {
                    Some(("`ending` needs its number".into(), such_as))
                } else if !braced {
                    Some((format!("`{shown}` needs braces around its bars"), such_as))
                } else if let Some(outer) = outer {
                    let around = text_of(source, outer.span);
                    let message = format!("`{shown}` cannot start inside `{around} {{ }}`");
                    Some((message, "close that before it"))
                } else if !line.bars[bar].is_empty() {
                    let message = format!("`{shown}` starts in the middle of a bar");
                    Some((message, "an ending has whole bars: write `|` before it"))
                } else {
                    None
                };
                let is_wrong = wrong.is_some();
                if let Some((message, help)) = wrong {
                    diags.push(err(source, "E0411", whole, &message, Some(help)));
                }
                if outer.is_none() && !line.bars[bar].is_empty() {
                    line.bars.push(Vec::new());
                    line.pipes.push(whole);
                }
                if braced {
                    *i += 1;
                    let bar = line.bars.len() - 1;
                    open.push(OpenBraces {
                        words: None,
                        what: match number {
                            _ if closing_brace(toks, *i).is_none() => Braced::Unclosed,
                            Some(number) if !is_wrong => Braced::Ending(number),
                            _ => Braced::Wrong,
                        },
                        from: (bar, line.bars[bar].len()),
                        span: whole,
                        brace: toks[*i].1,
                        errors: diags.len(),
                        code: "E0411",
                    });
                } else {
                    unopened += 1;
                }
            }
            // `small { … }` or `8va { … }`, read like a hairpin.
            Tok::Name(_) | Tok::Other(_)
                if size_word(text).is_some()
                    && (!known.contains(text) || opens_brace(toks, *i)) =>
            {
                let (what, shown) = size_word(text).expect("just looked");
                let hand = matches!(toks.get(*i + 1), Some((Tok::Colon, _)));
                let whole = match hand_after(source, toks, i, *span) {
                    Ok((_, at)) => at,
                    Err(_) => Span {
                        start: span.start,
                        end: toks[*i].1.end,
                    },
                };
                let braced = matches!(toks.get(*i + 1), Some((Tok::LBrace, _)));
                let after_grace = matches!(line.bars[bar].last(), Some(BarItem::Grace(_)));
                let same = |b: &OpenBraces| match (b.what, what) {
                    (Braced::Octave(_), Braced::Octave(_)) => true,
                    (outer, inner) => outer == inner,
                };
                let outer = open.iter().find(|b| same(b)).map(|b| b.what);
                let such_as = match what {
                    Braced::Octave(_) => format!("such as `{shown} {{ C6/8 D E F }}`"),
                    _ => format!("such as `{shown} {{ C5/8 D E F }}`"),
                };
                let wrong = if hand {
                    let message =
                        format!("`{shown}` is for the notes of its own line, so it takes no hand");
                    Some((message, such_as))
                } else if matches!(text.get(..2), Some("15" | "22")) {
                    let message =
                        format!("`{text}` is not in zhiyin: the lines are for one octave");
                    Some((message, "write `8va` or `8vb`".into()))
                } else if text != shown {
                    Some((format!("`{text}` is written `{shown}`"), such_as))
                } else if !braced {
                    let message = format!("`{shown}` needs braces around its notes");
                    Some((message, such_as))
                } else if let Some(outer) = outer {
                    let (outer, help) = match outer {
                        Braced::Octave(way) => (way.word(), "close the first one before it"),
                        _ => ("small", "the notes there are small already"),
                    };
                    let message = format!("`{shown}` cannot start inside `{outer} {{ }}`");
                    Some((message, help.into()))
                } else if after_grace {
                    let help = format!("such as `{shown} {{ acciaccatura {{ D5 }} C5/4 }}`");
                    Some((format!("`{shown}` goes before the grace notes"), help))
                } else {
                    None
                };
                let code = what.code();
                if let Some((message, help)) = wrong {
                    diags.push(err(source, code, whole, &message, Some(&help)));
                }
                if braced {
                    *i += 1;
                    open.push(OpenBraces {
                        words: None,
                        what: match outer {
                            _ if closing_brace(toks, *i).is_none() => Braced::Unclosed,
                            Some(_) => Braced::Wrong,
                            None => what,
                        },
                        from: (bar, line.bars[bar].len()),
                        span: whole,
                        brace: toks[*i].1,
                        errors: diags.len(),
                        code,
                    });
                } else {
                    unopened += 1;
                }
            }
            // `triplet { … }` or `tuplet 5:4 { … }`, read like a hairpin.
            Tok::Name(_) | Tok::Other(_)
                if tuplet_word(text).is_some()
                    && (!known.contains(text)
                        || matches!(toks.get(*i + 1), Some((Tok::LBrace | Tok::Int(_), _)))) =>
            {
                let word = tuplet_word(text).expect("just looked");
                let numbers = tuplet_numbers(source, toks, i);
                let braced = matches!(toks.get(*i + 1), Some((Tok::LBrace, _)));
                let whole = Span {
                    start: span.start,
                    end: toks[*i].1.end,
                };
                let outer = open.iter().find_map(|b| b.what.sharing());
                let ratio = match word.read(&numbers) {
                    Err((at, message, help)) => {
                        let at = at.unwrap_or(*span);
                        diags.push(err(source, "E0222", at, &message, help.as_deref()));
                        None
                    }
                    Ok(_) if !braced => {
                        let message = format!("`{text}` needs braces around its notes");
                        let help = word.such_as();
                        diags.push(err(source, "E0222", whole, &message, Some(&help)));
                        None
                    }
                    Ok(_) if let Some(outer) = outer => {
                        let message = match outer {
                            "run" => format!("a {} cannot stand inside a run", word.meant),
                            _ => "a tuplet cannot stand inside another".into(),
                        };
                        let help = "close the first one before it";
                        diags.push(err(source, "E0222", whole, &message, Some(help)));
                        None
                    }
                    Ok(ratio) => Some(ratio),
                };
                if braced {
                    *i += 1;
                    open.push(OpenBraces {
                        words: None,
                        what: match ratio {
                            _ if closing_brace(toks, *i).is_none() => Braced::Unclosed,
                            Some(ratio) => Braced::Tuplet(ratio, word.meant),
                            None => Braced::Wrong,
                        },
                        from: (bar, line.bars[bar].len()),
                        span: whole,
                        brace: toks[*i].1,
                        errors: diags.len(),
                        code: "E0222",
                    });
                } else {
                    unopened += 1;
                }
            }
            // `run 3/8 { … }`, read like a tuplet.
            Tok::Name(_) | Tok::Other(_)
                if matches!(text.to_lowercase().as_str(), "run" | "runs")
                    && (!known.contains(text)
                        || matches!(
                            toks.get(*i + 1),
                            Some((Tok::LBrace | Tok::Int(_) | Tok::Fraction(..), _))
                        )) =>
            {
                let numbers = tuplet_numbers(source, toks, i);
                // `run /4 {` or `run 1 / 2 {`: what is wrong before the `{` is one mistake.
                let brace = toks[*i + 1..]
                    .iter()
                    .take(4)
                    .position(|(t, _)| *t == Tok::LBrace);
                let odd = |(t, _): &(Tok, Span)| {
                    matches!(t, Tok::Other(_) | Tok::Int(_) | Tok::Fraction(..))
                };
                if let Some(n) = brace.filter(|&n| toks[*i + 1..*i + 1 + n].iter().all(odd)) {
                    *i += n;
                }
                let braced = matches!(toks.get(*i + 1), Some((Tok::LBrace, _)));
                let whole = Span {
                    start: span.start,
                    end: toks[*i].1.end,
                };
                let written = numbers.at.map(|at| text_of(source, at));
                let length = match &toks[*i].0 {
                    Tok::Fraction(a, b) if written == Some(&format!("{a}/{b}")) => Some((*a, *b)),
                    _ => None,
                };
                let such_as = "such as `run 3/8 { C5 D E F G }`";
                let outer = open.iter().find_map(|b| b.what.sharing());
                let wrong = match (length, outer) {
                    _ if text != "run" => {
                        Some((*span, format!("`{text}` is written `run`"), such_as))
                    }
                    (None, _) => {
                        let message = "`run` needs the length of all its notes together";
                        Some((*span, message.into(), such_as))
                    }
                    (Some((a, b)), _) if a == 0 || !UNITS.contains(&b) => Some((
                        numbers.at.unwrap_or(*span),
                        format!("`{a}/{b}` is not a length for a run"),
                        "the lower number is 1, 2, 4, 8, 16, 32 or 64",
                    )),
                    _ if !braced => {
                        let message =
                            format!("`{}` needs braces around its notes", text_of(source, whole));
                        Some((*span, message, such_as))
                    }
                    (_, Some(outer)) => {
                        let message = match outer {
                            "run" => "a run cannot stand inside another".into(),
                            _ => format!("a run cannot stand inside a {outer}"),
                        };
                        Some((*span, message, "close the first one before it"))
                    }
                    _ => None,
                };
                if let Some((at, message, help)) = &wrong {
                    diags.push(err(source, "E0223", *at, message, Some(help)));
                }
                if braced {
                    *i += 1;
                    open.push(OpenBraces {
                        words: None,
                        what: match length {
                            _ if closing_brace(toks, *i).is_none() => Braced::Unclosed,
                            Some((a, b)) if wrong.is_none() => {
                                Braced::Run(Time::new(a.into(), b.into()))
                            }
                            _ => Braced::Wrong,
                        },
                        from: (bar, line.bars[bar].len()),
                        span: whole,
                        brace: toks[*i].1,
                        errors: diags.len(),
                        code: "E0223",
                    });
                } else {
                    unopened += 1;
                }
            }
            Tok::Str(words) => {
                let hand = matches!(toks.get(*i + 1), Some((Tok::Colon, _)));
                let _ = hand_after(source, toks, i, *span);
                let such_as = "such as `\"dolce\" C5/1`";
                if words.trim().is_empty() {
                    let message = "there are no words between the quotes";
                    diags.push(err(source, "E0230", *span, message, Some(such_as)));
                } else if hand {
                    let message = "words for the player take no hand";
                    let help = "write them on the line of the hand they are for";
                    diags.push(err(source, "E0230", *span, message, Some(help)));
                } else {
                    line.words.push(WordsSyntax {
                        text: words.trim().to_string(),
                        bar,
                        item: line.bars[bar].len(),
                        span: *span,
                    });
                }
            }
            Tok::BadStr => {
                let quote = Span {
                    start: span.start,
                    end: span.start + 1,
                };
                let message = "this `\"` is not closed on its line";
                diags.push(err(
                    source,
                    "E0230",
                    quote,
                    message,
                    Some("words for the player go in quotes, such as `\"dolce\" C5/1`"),
                ));
                skipped = true;
            }
            // `Più mosso D`, `Tempo I C5/1`: as they print.
            Tok::Name(_) | Tok::Other(_)
                if !known.contains(text) && mosso_words(source, &toks[*i..]).is_some() =>
            {
                *i += mosso_words(source, &toks[*i..]).expect("just looked") - 1;
                let whole = Span {
                    start: span.start,
                    end: toks[*i].1.end,
                };
                let shown = text_of(source, whole);
                let message = format!("`{shown}` is written `tempo \"{shown}\"`");
                let help = format!("such as `tempo \"{shown}\" C5/1`");
                diags.push(err(source, "E0221", whole, &message, Some(&help)));
            }
            // `dolce C5/4`, `con forza C5/4`.
            Tok::Name(_) | Tok::Other(_)
                if !known.contains(text) && player_words(source, &toks[*i..]) > 0 =>
            {
                *i += player_words(source, &toks[*i..]) - 1;
                let whole = Span {
                    start: span.start,
                    end: toks[*i].1.end,
                };
                let shown = text_of(source, whole);
                let message = "words for the player go in quotes";
                let help = format!("such as `\"{shown}\" C5/1`");
                diags.push(err(source, "E0230", whole, message, Some(&help)));
            }
            // `a-tempo`, and what is almost that.
            Tok::Name(word) if word == "a-tempo" => {
                let hand = matches!(toks.get(*i + 1), Some((Tok::Colon, _)));
                let _ = hand_after(source, toks, i, *span);
                let bend = open.iter().find_map(|b| match b.what {
                    Braced::Bend(kind) => Some(kind.word()),
                    _ => None,
                });
                let wrong = if hand {
                    let message = "`a-tempo` is for everyone, so it takes no hand";
                    Some((message.into(), "such as `a-tempo C5/1`".into()))
                } else {
                    bend.map(|bend| {
                        (
                            format!("`a-tempo` cannot stand inside `{bend} {{ }}`"),
                            "write it after the `}`, before the note it starts on".to_string(),
                        )
                    })
                };
                match wrong {
                    Some((message, help)) => {
                        diags.push(err(source, "E0219", *span, &message, Some(&help)));
                    }
                    None => line.tempos.push(NewTempoSyntax {
                        tempo: None,
                        bar,
                        item: line.bars[bar].len(),
                        span: *span,
                    }),
                }
            }
            Tok::Star => line.pedals.push(PedalSyntax {
                down: false,
                bar,
                item: line.bars[bar].len(),
                span: *span,
            }),
            Tok::Name(word) if word == "ped" => {
                let next = toks.get(*i + 1).map(|(tok, _)| tok);
                match next {
                    Some(Tok::LBrace) => {
                        let message = "`ped` takes no braces: `*` lifts the pedal";
                        let help = "such as `ped C3/4 E G *`";
                        diags.push(err(source, "E0224", *span, message, Some(help)));
                        *i = line_end(toks, *i);
                        skipped = true;
                        break;
                    }
                    Some(Tok::Colon) => {
                        let _ = hand_after(source, toks, i, *span);
                        let message = "the pedal is for both hands, so `ped` takes no hand";
                        let help = "such as `ped C3/4 E G *`";
                        diags.push(err(source, "E0224", *span, message, Some(help)));
                    }
                    _ => line.pedals.push(PedalSyntax {
                        down: true,
                        bar,
                        item: line.bars[bar].len(),
                        span: *span,
                    }),
                }
            }
            // `clef treble`. `clef` may still name a chord, when neither clef follows.
            Tok::Name(_) | Tok::Other(_)
                if text.eq_ignore_ascii_case("clef")
                    && (!known.contains(text)
                        || toks.get(*i + 1).is_some_and(|(_, at)| {
                            let next = text_of(source, *at);
                            ["treble", "bass"]
                                .iter()
                                .any(|c| next.eq_ignore_ascii_case(c))
                        })) =>
            {
                let start = *i;
                match read_clef(source, toks, i) {
                    Err(d) => diags.push(d),
                    Ok((_, at)) if matches!(toks.get(*i + 1), Some((Tok::LBrace, _))) => {
                        let message = "a clef takes no braces: it holds until the next one";
                        let help = format!("such as `{} C4/1`", text_of(source, at));
                        diags.push(err(source, "E0227", toks[start].1, message, Some(&help)));
                        *i = line_end(toks, *i);
                        skipped = true;
                        break;
                    }
                    Ok((clef, span)) => line.clefs.push(ClefSyntax {
                        clef,
                        bar,
                        item: line.bars[bar].len(),
                        span,
                    }),
                }
            }
            // `segno`, `fine`, `dc-al-fine`, and what is almost one of them. Each may still name a chord.
            Tok::Name(_) | Tok::Other(_)
                if !known.contains(text) && jump_word(source, &toks[*i..]).is_some() =>
            {
                let (word, count) = jump_word(source, &toks[*i..]).expect("just looked");
                *i += count - 1;
                let whole = Span {
                    start: span.start,
                    end: toks[*i].1.end,
                };
                let (shown, name) = (text_of(source, whole), word.as_str());
                let hand = matches!(toks.get(*i + 1), Some((Tok::Colon, _)));
                let _ = hand_after(source, toks, i, whole);
                let wrong = if shown != name {
                    Some(format!("`{shown}` is written `{name}`"))
                } else if hand {
                    Some(format!("`{name}` is for everyone, so it takes no hand"))
                } else if opens_brace(toks, *i) {
                    Some(format!("`{name}` takes no braces"))
                } else {
                    None
                };
                match wrong {
                    Some(message) => {
                        let help = format!("such as {}", jump_example(word));
                        diags.push(err(source, "E0414", whole, &message, Some(&help)));
                        if opens_brace(toks, *i) {
                            *i = line_end(toks, *i);
                            skipped = true;
                            break;
                        }
                    }
                    None => line.jumps.push(JumpSyntax {
                        word,
                        bar,
                        item: line.bars[bar].len(),
                        span: whole,
                    }),
                }
            }
            Tok::Name(_) | Tok::Other(_) if near_ped(text) && !known.contains(text) => {
                let message = format!("`{text}` is written `ped`");
                let help = "such as `ped C3/4 E G *`";
                diags.push(err(source, "E0224", *span, &message, Some(help)));
            }
            Tok::Name(_) | Tok::Other(_) if near_a_tempo(text) && !known.contains(text) => {
                let message = format!("`{text}` is written `a-tempo`");
                let help = "such as `a-tempo C5/1`";
                diags.push(err(source, "E0219", *span, &message, Some(help)));
            }
            // `a tempo C5/1`, as it prints; but `a` may name a chord, before `tempo 60`.
            Tok::Name(word)
                if word == "a"
                    && !known.contains(word)
                    && matches!(toks.get(*i + 1), Some((Tok::Name(next), _)) if next == "tempo") =>
            {
                *i += 1;
                let at = Span {
                    start: span.start,
                    end: toks[*i].1.end,
                };
                let message = "`a tempo` is written `a-tempo`";
                let help = "such as `a-tempo C5/1`";
                diags.push(err(source, "E0219", at, message, Some(help)));
                *i += tempo_args(source, &toks[*i + 1..]).len();
            }
            // A name from a `let`. The grace-note words are special only before `{`, so a chord
            // may have one as its name, as it could before 0.7.
            Tok::Name(word)
                if known.contains(word) && !matches!(toks.get(*i + 1), Some((Tok::LBrace, _))) =>
            {
                line.bars
                    .last_mut()
                    .expect("one bar")
                    .push(BarItem::Use(UseSyntax {
                        name: word.clone(),
                        length: None,
                        tie: None,
                        ornament: None,
                        marks: Vec::new(),
                        sym: None,
                        span: *span,
                    }));
            }
            Tok::Name(_) | Tok::Other(_)
                if trill_end_word(text) && (!known.contains(text) || opens_brace(toks, *i)) =>
            {
                match read_trill_end(source, toks, i, &line) {
                    Grace::Read(end) => line.trill_ends.push(end),
                    Grace::Inside(d) => diags.push(d),
                    Grace::Skip(d) => {
                        diags.push(d);
                        *i = line_end(toks, *i);
                        skipped = true;
                        break;
                    }
                }
            }
            Tok::Name(word) if word == "acciaccatura" || word == "appoggiatura" => {
                match grace(source, toks, i, word == "appoggiatura") {
                    Grace::Read(g) => line
                        .bars
                        .last_mut()
                        .expect("one bar")
                        .push(BarItem::Grace(g)),
                    // A mistake inside the braces: the braces are read, the line goes on.
                    Grace::Inside(d) => diags.push(d),
                    // No braces to read: one error, then skip the line.
                    Grace::Skip(d) => {
                        diags.push(d);
                        *i = line_end(toks, *i);
                        skipped = true;
                        break;
                    }
                }
            }
            Tok::Name(word) if word == "grace" || grace_near_miss(word).is_some() => {
                // E0212: a grace note is written with the musicians' word (D1), and the two
                // words are easy to misspell. One error, then skip the line.
                let (message, help) = not_a_grace_word(word);
                diags.push(err(source, "E0212", *span, &message, Some(&help)));
                *i = line_end(toks, *i);
                skipped = true;
                break;
            }
            Tok::Name(word) if word == "tempo" => {
                let args = tempo_args(source, &toks[*i + 1..]);
                let bend = open.iter().find_map(|b| match b.what {
                    Braced::Bend(kind) => Some(kind.word()),
                    _ => None,
                });
                match read_tempo(source, *span, args) {
                    Ok(tempo) if bend.is_some() => {
                        let bend = bend.expect("just looked");
                        let message = format!("a new tempo cannot stand inside `{bend} {{ }}`");
                        let written = text_of(source, tempo.span);
                        let help = format!(
                            "write it after the `}}`, where the `{bend}` arrives: `{bend} {{ C5/4 D E F }} | {written} C5/1`"
                        );
                        diags.push(err(source, "E0221", tempo.span, &message, Some(&help)));
                    }
                    Ok(tempo) => line.tempos.push(NewTempoSyntax {
                        bar,
                        item: line.bars[bar].len(),
                        span: tempo.span,
                        tempo: Some(tempo),
                    }),
                    Err(TempoError::Range(d)) => diags.push(d),
                    Err(TempoError::Shape(message, help)) => {
                        let help = match args {
                            // The tempo's own word, or one for the player.
                            [(Tok::Int(_), number), (Tok::Str(_), words)] => {
                                let (number, words) =
                                    (text_of(source, *number), text_of(source, *words));
                                format!(
                                    "for the tempo's word, `tempo 4={number} {words}`; for words to the player, write them first: `{words} tempo {number}`"
                                )
                            }
                            _ => help.unwrap_or("such as `tempo 60` or `tempo 4=60`").into(),
                        };
                        diags.push(err(source, "E0221", *span, &message, Some(&help)));
                    }
                }
                *i += args.len();
            }
            Tok::Name(word) if is_dynamic(word) => {
                let level = level(word).expect("a dynamic word");
                let hairpin = open.iter().find_map(|b| match b.what {
                    Braced::Hairpin(kind, _) => Some(kind_word(kind)),
                    _ => None,
                });
                match hand_after(source, toks, i, *span) {
                    Ok((_, span)) if hairpin.is_some() => {
                        let hairpin = hairpin.expect("just looked");
                        diags.push(err(
                            source,
                            "E0219",
                            span,
                            "a dynamic cannot stand inside a hairpin",
                            Some(&format!(
                                "write it before the `{hairpin}` or after its `}}`: a hairpin goes from one dynamic to the next"
                            )),
                        ));
                    }
                    Ok((hand, span)) => line.dynamics.push(DynamicSyntax {
                        level,
                        hand,
                        bar,
                        item: line.bars[bar].len(),
                        span,
                    }),
                    Err(d) => diags.push(d),
                }
            }
            Tok::Name(word) => {
                let after_bar_rest = matches!(
                    line.bars.last().and_then(|bar| bar.last()),
                    Some(BarItem::BarRest(..))
                );
                let mut d = lowercase_note(source, word, *span)
                    .unwrap_or_else(|| not_a_note(source, word, *span));
                if d.code == "E0206" && word == "rest" {
                    d.help = Some("write `r` for a rest, or `r/4` for a quarter rest".into());
                } else if d.code == "E0206" && mark_name(source, word, *span).is_ok() {
                    d.help = Some(format!(
                        "a mark goes right after its note, such as `C5/1!{word}`"
                    ));
                } else if d.code == "E0206" && matches!(word.as_str(), "pppp" | "ffff") {
                    d.help = Some("the dynamics go from `ppp` to `fff`".into());
                } else if after_bar_rest && d.code == "E0206" {
                    d.help =
                        Some("write `R` once for each bar of silence, separated by `|`".into());
                }
                diags.push(d);
            }
            // `Acciaccatura { D4 }`: a capital letter is a misspelling too (E0212).
            Tok::Other(_)
                if grace_near_miss(&source[span.start as usize..span.end as usize]).is_some()
                    || source[span.start as usize..span.end as usize]
                        .eq_ignore_ascii_case("grace") =>
            {
                let text = &source[span.start as usize..span.end as usize];
                let (message, help) = not_a_grace_word(text);
                diags.push(err(source, "E0212", *span, &message, Some(&help)));
                *i = line_end(toks, *i);
                skipped = true;
                break;
            }
            // `Tempo 60 C5/1`.
            Tok::Other(_) if text.eq_ignore_ascii_case("tempo") => {
                let message = format!("`{text}` is written `tempo`");
                let help = "such as `tempo 60` or `tempo 4=60`";
                diags.push(err(source, "E0221", *span, &message, Some(help)));
                *i += tempo_args(source, &toks[*i + 1..]).len();
            }
            Tok::LBrace => {
                diags.push(err(
                    source,
                    "E0206",
                    *span,
                    "`{` is not a note",
                    Some("in a bar, braces follow a word, such as `cresc { C5/4 D }`"),
                ));
                *i = line_end(toks, *i);
                skipped = true;
                break;
            }
            Tok::Other(d) => {
                let text = &source[span.start as usize..span.end as usize];
                // `tri/1^3` names a chord that exists: its finger is what is wrong.
                let finger = d.code == "E0217";
                let unknown = unknown_use(source, text, *span).filter(|_| !finger);
                diags.push(unknown.unwrap_or_else(|| (**d).clone()));
            }
            _ => {
                let text = &source[span.start as usize..span.end as usize];
                diags.push(not_a_note(source, text, *span));
            }
        }
        *i += 1;
    }
    for b in open.iter().filter(|b| !skipped && b.what != Braced::Wrong) {
        let message = "this `{` is not closed on its line";
        diags.push(err(source, b.code, b.brace, message, None));
    }
    let mut unread = HashSet::new();
    for (k, &(bar, at, errors, note)) in places.iter().enumerate() {
        if note && places.get(k + 1).map_or(diags.len(), |next| next.2) > errors {
            unread.insert((bar, at));
        }
    }
    // A closing `|` at the end of a line ends the last bar; it does not open a new one.
    if line.bars.len() > 1 && line.bars.last().is_some_and(Vec::is_empty) {
        line.bars.pop();
    }
    let last = |s: &&RepeatSign| s.starts && s.after == line.bars.len();
    if let Some(sign) = line.repeats.iter().find(last).filter(|_| !skipped) {
        let text = text_of(source, sign.span);
        let message = format!("there is no bar after this `{text}`");
        let help = if text == "|:" {
            "it goes before the first bar of a repeated section, such as `|: C5/1 | D :|`"
        } else {
            "write `:|` here, and `|:` at the start of the line of the next block"
        };
        diags.push(err(source, "E0408", sign.span, &message, Some(help)));
    }
    grace_places(source, &mut line, &unread, diags);
    // `cresc { … } ff :|`; the sign may be on another line.
    for h in &mut line.hairpins {
        let bar_is_done = line.bars.get(h.to.0).is_none_or(|b| b.len() == h.to.1);
        let mut here = line.dynamics.iter().filter(|d| (d.bar, d.item) == h.to);
        h.before_barline = here.next().filter(|_| bar_is_done).cloned();
    }
    // `dim { … } pp |`: right after the `}`, a barline may still stand before the note (D6).
    let mut arrivals: Vec<(usize, usize)> = Vec::new();
    for (k, d) in line.dynamics.iter_mut().enumerate() {
        let bar_is_done = line.bars.get(d.bar).is_none_or(|b| b.len() == d.item);
        let after_brace = line.hairpins.iter().any(|h| h.to == (d.bar, d.item));
        if after_brace && bar_is_done && line.bars.get(d.bar + 1).is_some_and(|b| !b.is_empty()) {
            let hairpin = line.hairpins.iter().position(|h| h.to == (d.bar, d.item));
            (d.bar, d.item) = (d.bar + 1, 0);
            arrivals.push((k, hairpin.expect("just looked")));
        }
    }
    // `cresc { … } ff | p`: a dynamic after that barline too, so the first is where the hairpin
    // arrives (contract 0.10, D3). Of two before the barline the second is an error, below.
    for &(k, hairpin) in arrivals.iter().rev() {
        let place = |d: &DynamicSyntax| (d.bar, d.item);
        let here = place(&line.dynamics[k]);
        let first = line.dynamics[..k].iter().all(|d| place(d) != here);
        let is_moved = |j: usize| arrivals.iter().any(|a| a.0 == j);
        let mut later = line.dynamics.iter().enumerate().skip(k + 1);
        if first && later.any(|(j, d)| place(d) == here && !is_moved(j)) {
            line.hairpins[hairpin].arrives = Some(line.dynamics.remove(k));
        }
    }
    // The same for `rit { … } a-tempo |` (0.9, Q18).
    for t in &mut line.tempos {
        let bar_is_done = line.bars.get(t.bar).is_none_or(|b| b.len() == t.item);
        let after_brace = line.bends.iter().any(|b| b.to == (t.bar, t.item));
        if after_brace && bar_is_done && line.bars.get(t.bar + 1).is_some_and(|b| !b.is_empty()) {
            (t.bar, t.item) = (t.bar + 1, 0);
        }
    }
    dynamic_places(source, &line, &unread, diags);
    words_places(source, &line, &unread, diags);
    tempo_places(source, &line, &unread, diags);
    // `C3/1 | *`: a `*` after the last barline is at that barline.
    let last_bar = line.bars.len() - 1;
    for p in line.pedals.iter_mut().filter(|p| p.bar > last_bar) {
        (p.bar, p.item) = (last_bar, line.bars[last_bar].len());
    }
    pedal_places(source, &line, &unread, diags);
    clef_places(source, &line, &unread, diags);
    if !skipped {
        jump_places(source, &line, diags);
        slur_places(source, &line, &unread, diags);
    }
    line
}

/// Whether the line being read has a `:` already.
fn is_after_colon(toks: &[(Tok, Span)]) -> bool {
    let line = toks.iter().rev().take_while(|(t, _)| *t != Tok::Newline);
    line.into_iter().any(|(t, _)| *t == Tok::Colon)
}

/// Whether the token at `i` is the `times` of a `:| times 3`, or was meant as one.
fn is_times(source: &str, toks: &[(Tok, Span)], i: usize) -> bool {
    let Some((Tok::Name(_) | Tok::Other(_), at)) = toks.get(i) else {
        return false;
    };
    let text = text_of(source, *at);
    let has_number = matches!(toks.get(i + 1), Some((Tok::Int(_), _)));
    text == "times" || short_times(text).is_some() || has_number && is_nearly_times(text)
}

/// The `times 3` behind the `:|` or `:|:` at `i` (contract 0.14, D6), and a `|:` right behind that. Leaves `i` at
/// the last token that was read.
fn sign_times(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    line: &mut StaffLine,
    diags: &mut Vec<Diagnostic>,
) {
    let (sign, word) = (toks[*i].1, *i + 1);
    if let Some((Tok::Int(n), at)) = toks.get(word) {
        *i = word;
        let help = format!("write `:| times {}`", (*n).max(2));
        let message = "`times` goes before this number";
        diags.push(err(source, "E0408", *at, message, Some(&help)));
        return;
    }
    if !is_times(source, toks, word) {
        return;
    }
    let at = toks[word].1;
    let number = match toks.get(word + 1) {
        Some((Tok::Int(n), at)) => Some((*n, *at)),
        _ => None,
    };
    // `times 3.5`: what is wrong is the number.
    let next = toks.get(word + 1).map_or("", |t| text_of(source, t.1));
    *i = word + usize::from(next.starts_with(|c: char| c.is_ascii_digit()));
    let sign = text_of(source, sign);
    match times(source, at, number, ":|") {
        Err((at, message, help)) => diags.push(err(source, "E0408", at, &message, Some(&help))),
        Ok(n) if sign == ":|:" => {
            let message = "`times` goes between the two signs, after the section it is for";
            let help = format!("write `:| times {n} |:`");
            diags.push(err(source, "E0408", at, message, Some(&help)));
        }
        Ok(n) => {
            if let Some(sign) = line.repeats.last_mut() {
                sign.times = n;
            }
            match toks.get(*i + 1) {
                Some((Tok::RepeatSign { ends, starts }, at)) if !ends && *starts => {
                    *i += 1;
                    line.repeats.push(RepeatSign {
                        starts: true,
                        after: line.bars.len() - 1,
                        times: 2,
                        span: *at,
                    });
                }
                Some((Tok::Pipe | Tok::RepeatSign { .. }, at)) => {
                    *i += 1;
                    let message = "the `:|` before `times` is the barline here";
                    let help = format!("leave out this `{}`", text_of(source, *at));
                    diags.push(err(source, "E0408", *at, message, Some(&help)));
                }
                _ => {}
            }
        }
    }
}

/// E0411: `ending 1 { D/1 :| times 3 }`.
fn times_in_ending(source: &str, toks: &[(Tok, Span)], i: usize) -> Option<Diagnostic> {
    let (word, number) = (toks.get(i + 1)?.1, toks.get(i + 2)?);
    let is_sign = text_of(source, toks[i].1) == ":|" && is_times(source, toks, i + 1);
    if !is_sign || !matches!(number.0, Tok::Int(_)) {
        return None;
    }
    let both = Span {
        start: word.start,
        end: number.1.end,
    };
    let message = "the endings say how often this section is played";
    let help = "leave it out, and write one ending for each time";
    Some(err(source, "E0411", both, message, Some(help)))
}

/// E0408: a barline or repeat sign right beside another, where one of them is a repeat sign, which is a
/// barline itself. An empty section, `|: :|`, is an empty bar like any other.
fn beside_a_sign(
    source: &str,
    line: &StaffLine,
    toks: &[(Tok, Span)],
    i: usize,
) -> Option<Diagnostic> {
    let sign = |i: usize| match toks.get(i) {
        Some((Tok::Pipe, _)) => Some((false, false)),
        Some((Tok::RepeatSign { ends, starts }, _)) => Some((*ends, *starts)),
        _ => None,
    };
    let (before, here) = (sign(i.checked_sub(1)?)?, sign(i)?);
    if before.0 == here.0 && before.1 == here.1 || before.1 && here.0 {
        return None;
    }
    let (ends, starts) = (before.0 || here.0, before.1 || here.1);
    let both = Span {
        start: toks[i - 1].1.start,
        end: toks[i].1.end,
    };
    let one = match (ends, starts) {
        (true, true) => ":|:",
        (true, _) => ":|",
        _ => "|:",
    };
    let at_start = line.bars.len() == 1 && line.pipes.is_empty();
    let message = "a repeat sign is a barline itself";
    let help = if at_start {
        format!("write only `{one}`")
    } else {
        format!("write `{one}` in place of `{}`", text_of(source, both))
    };
    Some(err(source, "E0408", both, message, Some(&help)))
}

/// What belongs to a `tempo` in a bar: every token after it that can be part of a number, a beat or
/// a word, right or wrong, so that a mistake there is one error.
fn tempo_args<'a>(source: &str, after: &'a [(Tok, Span)]) -> &'a [(Tok, Span)] {
    if let Some(count) = mosso_words(source, after) {
        return &after[..count];
    }
    let belongs = |first: bool, (tok, at): &(Tok, Span)| match tok {
        Tok::Str(_) | Tok::BadStr | Tok::Int(_) | Tok::Fraction(..) | Tok::Range(..) => true,
        Tok::Equals => true,
        _ => {
            let text = text_of(source, *at);
            // `tempo 60 8va { … }`: the line over the notes is no part of the tempo.
            text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '=' | '-'))
                && !matches!(text, "8va" | "8vb")
                || is_tempo_word(text) && (first || matches!(tok, Tok::Other(_)))
        }
    };
    // `tempo:rh 60`, `tempo: 60`: the hand, or the `:`, belongs to it too, and is the mistake.
    let hand = match after {
        [(Tok::Colon, _), (Tok::Name(_), _), ..] => 2,
        [(Tok::Colon, _), ..] => 1,
        _ => 0,
    };
    let words = after[hand..].iter().enumerate();
    let end = words
        .map(|(n, t)| !belongs(n == 0, t))
        .position(|ends| ends);
    &after[..end.map_or(after.len(), |n| hand + n)]
}

/// True for the usual tempo words, which a person may write without quotes.
fn is_tempo_word(text: &str) -> bool {
    let mut words = crate::resolve::TEMPO_WORDS.iter();
    words.any(|(word, _)| text.eq_ignore_ascii_case(word))
}

/// How many tokens at the start of `toks` are `Più mosso`, `Meno mosso` or `Tempo I` without their quotes.
fn mosso_words(source: &str, toks: &[(Tok, Span)]) -> Option<usize> {
    let word = |n: usize| {
        let (tok, at) = toks.get(n)?;
        let is_word = matches!(tok, Tok::Name(_) | Tok::Other(_));
        is_word.then(|| text_of(source, *at).to_lowercase())
    };
    let (first, second) = (word(0)?, word(1)?);
    let is_one = match first.as_str() {
        "più" | "piu" | "meno" => second == "mosso",
        "tempo" => matches!(second.as_str(), "i" | "primo"),
        _ => false,
    };
    is_one.then_some(2)
}

/// The words for the player that a person is likely to write without quotes (contract 0.13, D7).
const PLAYER_WORDS: [&str; 24] = [
    "agitato",
    "calando",
    "cantabile",
    "dolce",
    "dolcissimo",
    "espr",
    "espress",
    "espressivo",
    "grazioso",
    "legatissimo",
    "legato",
    "leggiero",
    "maestoso",
    "morendo",
    "perdendosi",
    "scherzando",
    "sempre",
    "semplice",
    "simile",
    "smorz",
    "smorzando",
    "sostenuto",
    "stretto",
    "tranquillo",
];

/// How many tokens at the start of `toks` are such words: `sempre legato`, `con forza`.
fn player_words(source: &str, toks: &[(Tok, Span)]) -> usize {
    let word = |n: usize| {
        let (tok, at) = toks.get(n)?;
        let is_word = matches!(tok, Tok::Name(_) | Tok::Other(_));
        is_word.then(|| text_of(source, *at).trim_end_matches('.').to_lowercase())
    };
    let mut count = 0;
    while let Some(here) = word(count) {
        count += match here.as_str() {
            "con" if matches!(toks.get(count + 1), Some((Tok::Name(next), _)) if !is_dynamic(next)) => {
                2
            }
            here if PLAYER_WORDS.contains(&here) => 1,
            _ => break,
        };
    }
    count
}

/// The index of the last of the texts in quotes right after `toks[i]`, or `i` where there is none.
fn words_after(toks: &[(Tok, Span)], i: usize) -> usize {
    let texts = toks[i + 1..]
        .iter()
        .take_while(|(t, _)| matches!(t, Tok::Str(_)));
    i + texts.count()
}

/// Some texts in quotes as one, without them.
fn joined(source: &str, texts: &[&(Tok, Span)]) -> String {
    let texts = texts
        .iter()
        .map(|(_, at)| text_of(source, *at).trim_matches('"').trim());
    texts.collect::<Vec<_>>().join(" ")
}

fn text_of(source: &str, at: Span) -> &str {
    &source[at.start as usize..at.end as usize]
}

/// Why a tempo could not be read.
enum TempoError {
    /// A number out of range, whose error is the same everywhere.
    Range(Diagnostic),
    /// The message, and the help when there is something special to say.
    Shape(String, Option<&'static str>),
}

/// Reads what follows a `tempo`: `100`, `4=112`, `4=112 "Allegretto"` or `"Andante"`.
fn read_tempo(source: &str, word: Span, args: &[(Tok, Span)]) -> Result<TempoSyntax, TempoError> {
    let needs_number = || TempoError::Shape("`tempo` needs a number".into(), None);
    let whole = Span {
        start: word.start,
        end: args.last().map_or(word.end, |(_, at)| at.end),
    };
    if args.iter().any(|(tok, _)| *tok == Tok::BadStr) {
        return Err(TempoError::Shape(
            "this `\"` is not closed on its line".into(),
            Some("such as `tempo \"Più mosso\"`"),
        ));
    }
    if mosso_words(source, args).is_some() {
        return Err(TempoError::Shape(
            "a tempo word goes in quotes".into(),
            Some("such as `tempo \"Più mosso\"` or `tempo \"Tempo I\"`"),
        ));
    }
    let (number, text) = match args {
        [(Tok::Colon, _)]
        | [
            (Tok::Colon, _),
            (Tok::Int(_) | Tok::Str(_) | Tok::Other(_), _),
            ..,
        ] => {
            return Err(TempoError::Shape(
                "in a bar, `tempo` takes no `:`".into(),
                Some("such as `tempo 60`"),
            ));
        }
        // `tempo Andante`, `tempo 4=60 Andante`.
        [.., (Tok::Name(_) | Tok::Other(_), at)] if is_tempo_word(text_of(source, *at)) => {
            return Err(TempoError::Shape(
                "a tempo word goes in quotes".into(),
                Some("such as `tempo \"Andante\"` or `tempo 4=92 \"Andante\"`"),
            ));
        }
        [(Tok::Colon, _), ..] => {
            return Err(TempoError::Shape(
                "a tempo is for everyone, so it takes no hand".into(),
                Some("such as `tempo 60`"),
            ));
        }
        [(Tok::Str(text), at)] => (None, Some((text, *at))),
        [number] => (Some(number), None),
        [number, (Tok::Str(text), at)] => (Some(number), Some((text, *at))),
        _ => return Err(needs_number()),
    };
    if text.is_some_and(|(text, _)| text.trim().is_empty()) {
        return Err(TempoError::Shape("this tempo word is empty".into(), None));
    }
    let range = |quarters: Option<Time>, digits: &str, at: Span| {
        // MIDI stores 60,000,000 / tempo in 24 bits, so 4 is the slowest it can hold.
        let fits = quarters.is_some_and(|q| (4.into()..=999.into()).contains(&q));
        if fits && !leading_zero(digits) {
            return Ok(());
        }
        Err(TempoError::Range(err(
            source,
            "E0205",
            at,
            &format!("tempo {} is out of range", text_of(source, at)),
            Some("write 4 to 999 quarter notes per minute"),
        )))
    };
    let speed = match number {
        None => TempoSpeed::Word,
        // `tempo 112 "Allegretto"` does not say whether the number should print.
        Some((Tok::Int(_), _)) if text.is_some() => {
            return Err(TempoError::Shape(
                "a tempo with a word needs its beat too".into(),
                Some("such as `tempo 4=112 \"Allegretto\"`"),
            ));
        }
        Some((Tok::Int(n), at)) => {
            range(
                Some(Time::from_integer((*n).into())),
                text_of(source, *at),
                *at,
            )?;
            TempoSpeed::Quarters(*n)
        }
        Some((_, at)) => {
            let (beat, digits) = text_of(source, *at)
                .split_once('=')
                .ok_or_else(needs_number)?;
            let (base, dots) = match beat {
                "2" => (2, 0),
                "2." => (2, 1),
                "4" => (4, 0),
                "4." => (4, 1),
                "8" => (8, 0),
                "8." => (8, 1),
                "" => return Err(needs_number()),
                _ => {
                    return Err(TempoError::Shape(
                        format!("`{beat}` is not a beat for a tempo"),
                        Some("the beat is 2, 2., 4, 4., 8 or 8., such as `tempo 4.=60`"),
                    ));
                }
            };
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Err(needs_number());
            }
            let metronome = digits.parse().ok().map(|per_minute| Metronome {
                beat: Duration::new(base, dots),
                per_minute,
            });
            range(metronome.map(Metronome::quarters), digits, *at)?;
            TempoSpeed::Beat(metronome.expect("in range"))
        }
    };
    Ok(TempoSyntax {
        speed,
        word: text.map(|(text, at)| (text.trim().to_string(), at)),
        span: whole,
    })
}

/// Checks that each new tempo has a note, chord, rest or grace notes to start on (E0221, and E0219 for
/// `a-tempo`). `unread` is as in `grace_places`.
fn tempo_places(
    source: &str,
    line: &StaffLine,
    unread: &HashSet<(usize, usize)>,
    diags: &mut Vec<Diagnostic>,
) {
    for (k, t) in line.tempos.iter().enumerate() {
        let written = text_of(source, t.span);
        let (code, what) = match t.tempo {
            Some(_) => ("E0221", "a new tempo"),
            None => ("E0219", "`a-tempo`"),
        };
        let bar = line.bars.get(t.bar).map_or(&[][..], Vec::as_slice);
        let before = t.item.checked_sub(1).and_then(|j| bar.get(j));
        let twice = line.tempos[..k]
            .iter()
            .any(|e| (e.bar, e.item) == (t.bar, t.item));
        let (message, help) = if unread.contains(&(t.bar, t.item)) {
            continue;
        } else if twice {
            (
                "there is a new tempo here already".into(),
                "keep one of the two".into(),
            )
        } else if let Some(BarItem::Grace(g)) = before {
            let graces = &source[g.span.start as usize..t.span.start as usize];
            let help = format!("`{written} {}`", graces.trim_end());
            (format!("{what} goes before the grace notes"), help)
        } else if t.item >= bar.len() {
            let on = before.map_or("C4/1", |b| text_of(source, b.span()));
            let help = if line.bends.iter().any(|b| b.to == (t.bar, t.item)) {
                "write it before the note after the `}`, on the line where that note is".into()
            } else {
                format!("it goes before the note it starts on: `{written} {on}`")
            };
            (
                format!("`{written}` has no note after it in this bar"),
                help,
            )
        } else {
            continue;
        };
        diags.push(err(source, code, t.span, &message, Some(&help)));
    }
}

/// Checks that each text for the player has a note, chord or rest to stand on, and that there is one at a
/// place (E0230, contract 0.13, D7). `unread` is as in `grace_places`.
fn words_places(
    source: &str,
    line: &StaffLine,
    unread: &HashSet<(usize, usize)>,
    diags: &mut Vec<Diagnostic>,
) {
    for (k, w) in line.words.iter().enumerate() {
        let written = text_of(source, w.span);
        let bar = line.bars.get(w.bar).map_or(&[][..], Vec::as_slice);
        let before = w.item.checked_sub(1).and_then(|j| bar.get(j));
        let mut earlier = line.words[..k].iter();
        let (message, help) = if unread.contains(&(w.bar, w.item)) {
            continue;
        } else if let Some(e) = earlier.rfind(|e| (e.bar, e.item) == (w.bar, w.item)) {
            (
                "there are words for this place already".to_string(),
                format!("write them together: `\"{} {}\"`", e.text, w.text),
            )
        } else if let Some(BarItem::Grace(g)) = before {
            let graces = &source[g.span.start as usize..w.span.start as usize];
            let help = format!("`{written} {}`", graces.trim_end());
            (
                "words for the player go before the grace notes".into(),
                help,
            )
        } else if w.item >= bar.len() {
            let on = before.map_or("C4/1", |b| text_of(source, b.span()));
            (
                format!("`{written}` has no note after it in this bar"),
                format!("words for the player go before the note they start on: `{written} {on}`"),
            )
        } else {
            continue;
        };
        diags.push(err(source, "E0230", w.span, &message, Some(&help)));
    }
}

/// Checks where each `ped` and `*` stands (E0224, contract 0.12, D5). `unread` is as in `grace_places`.
fn pedal_places(
    source: &str,
    line: &StaffLine,
    unread: &HashSet<(usize, usize)>,
    diags: &mut Vec<Diagnostic>,
) {
    for (k, p) in line.pedals.iter().enumerate() {
        let word = p.word();
        let bar = line.bars.get(p.bar).map_or(&[][..], Vec::as_slice);
        let before = p.item.checked_sub(1).and_then(|j| bar.get(j));
        // At one place the pedal may come up and go down again, once.
        let mut here = line.pedals[..k].iter();
        let earlier = here.rfind(|e| (e.bar, e.item) == (p.bar, p.item));
        let (message, help) = if unread.contains(&(p.bar, p.item)) {
            continue;
        } else if let Some(e) = earlier.filter(|e| e.down || !p.down) {
            if e.down == p.down {
                let help = "keep one of the two".to_string();
                (format!("there is a `{word}` here already"), Some(help))
            } else {
                let help =
                    "write a `*` after the notes that the pedal holds, such as `ped C3/4 E G *`";
                let message = "the pedal goes down and up at the same place";
                (message.into(), Some(help.to_string()))
            }
        } else if let Some(BarItem::Grace(g)) = before {
            let graces = &source[g.span.start as usize..p.span.start as usize];
            let help = format!("`{word} {}`", graces.trim_end());
            (format!("`{word}` goes before the grace notes"), Some(help))
        } else if p.down && p.item >= bar.len() {
            let on = before.map_or("C3/1", |b| text_of(source, b.span()));
            (
                "`ped` has no note after it in this bar".into(),
                Some(format!("it goes before the note it starts on: `ped {on}`")),
            )
        } else {
            continue;
        };
        diags.push(err(source, "E0224", p.span, &message, help.as_deref()));
    }
}

/// True when a `)` stands right before `at`.
fn after_close(source: &str, at: Span) -> bool {
    source[..at.start as usize].ends_with(')')
}

/// E0218 for a `(` written after its first note, as in `C5/4( D E)`, and for `( )` around nothing.
fn misplaced_paren(source: &str, line: &StaffLine, open: bool, at: Span) -> Option<Diagnostic> {
    let touches = |c: char| !c.is_whitespace() && !matches!(c, ':' | '|' | '{' | '}' | '(' | ')');
    if open && source[..at.start as usize].ends_with(touches) {
        let message = "a slur opens before its first note, not after it";
        let help = "write a space and the `(`, then the note, such as `(C5/4 D E)`";
        return Some(err(source, "E0218", at, message, Some(help)));
    }
    let here = (line.bars.len() - 1, line.bars.last().map_or(0, Vec::len));
    let last = line.slurs.last().filter(|_| !open)?;
    // `(pC5/1)`: its note could not be read, and that is reported already.
    let is_empty = source[last.span.end as usize..at.start as usize]
        .trim()
        .is_empty();
    (last.open && (last.bar, last.item) == here && is_empty).then(|| {
        let message = "a slur needs two notes or more";
        err(source, "E0218", last.span, message, None)
    })
}

/// E0218 for a `(` with no note after it in its bar, and a `)` with none before it. `unread` is as
/// in `grace_places`.
fn slur_places(
    source: &str,
    line: &StaffLine,
    unread: &HashSet<(usize, usize)>,
    diags: &mut Vec<Diagnostic>,
) {
    for s in &line.slurs {
        let filled = line.bars.get(s.bar).map_or(0, Vec::len);
        let wrong = if unread.contains(&(s.bar, s.item)) {
            None
        } else if s.open && s.item >= filled {
            Some((
                "`(` has no note after it in this bar",
                "write it right before the first note of the slur",
            ))
        } else if !s.open && s.item == 0 {
            Some((
                "`)` has no note before it in this bar",
                "write it right after the last note of the slur",
            ))
        } else {
            None
        };
        if let Some((message, help)) = wrong {
            diags.push(err(source, "E0218", s.span, message, Some(help)));
        }
    }
}

/// What a pair of braces around notes is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Braced {
    Hairpin(HairpinKind, Option<Hand>),
    Bend(Bend),
    /// With its word.
    Tuplet(TupletRatio, &'static str),
    /// `run 3/8`: how long all of it is.
    Run(Time),
    /// `small`: printed at the size of grace notes.
    Small,
    /// `8va` or `8vb`: printed an octave away.
    Octave(Octave),
    /// `ending 1`: bars under a bracket with its number.
    Ending(u32),
    /// One inside another of its kind, which already has its error.
    Wrong,
    /// One whose `}` is missing: nothing after it counts as inside, so that this is the one error.
    Unclosed,
}

impl Braced {
    /// The code of the mistakes of `small` and the lines for an octave.
    fn code(self) -> &'static str {
        match self {
            Braced::Octave(_) => "E0226",
            _ => "E0225",
        }
    }

    /// The word of a tuplet or a run, whose notes share their time.
    fn sharing(self) -> Option<&'static str> {
        match self {
            Braced::Tuplet(_, word) => Some(word),
            Braced::Run(_) => Some("run"),
            _ => None,
        }
    }
}

/// How the notes from `from` to `to` share the `length` of their run, `written` as `run 3/8` at
/// `span` (contract 0.12, D2); or what is wrong with them, all E0223.
fn read_run(
    source: &str,
    line: &StaffLine,
    (from, to): ((usize, usize), (usize, usize)),
    length: Time,
    written: &str,
    span: Span,
) -> Result<Sharing, Box<Diagnostic>> {
    let wrong = |at: Span, message: &str, help: &str| {
        Err(Box::new(err(source, "E0223", at, message, Some(help))))
    };
    let mut count = 0;
    for (n, bar) in line.bars.iter().enumerate().take(to.0 + 1).skip(from.0) {
        for (j, item) in bar.iter().enumerate() {
            if (n, j) < from || (n, j) >= to {
                continue;
            }
            let (what, own) = match item {
                BarItem::Grace(_) => continue,
                BarItem::Rest(_) | BarItem::BarRest(..) => {
                    let help = "write its notes and rests with lengths, without `run`";
                    return wrong(item.span(), "a run has no rests", help);
                }
                BarItem::Note(n) => ("note", n.length),
                BarItem::Chord(c) => ("chord", c.length),
                BarItem::Use(u) => ("chord", u.length),
                BarItem::Repeat(r) => ("chord", r.length),
            };
            if own.is_some() {
                let message = format!("a {what} in a run has no length of its own");
                let help = format!("`{written}` is the length of all its notes together");
                return wrong(item.span(), &message, &help);
            }
            count += 1;
        }
        if n < to.0 {
            let help = "close it with `}` before the `|`";
            return wrong(line.pipes[n], "a run stays inside one bar", help);
        }
    }
    if count < 2 {
        let help = "write one note with its length, such as `C5/4`";
        return wrong(span, "a run has at least two notes", help);
    }
    let too = |what: &str, help: &str| {
        let message = format!("{count} notes are too {what} for `{written}`");
        wrong(span, &message, help)
    };
    if count > 64 {
        return too("many", "a run has at most 64 notes");
    }
    let each = length / count;
    // The printed length with which the notes would take at least the whole length of the run, and
    // less than twice it: the longest one with half of it shorter than a note's share.
    let base = UNITS
        .into_iter()
        .rev()
        .find(|&b| Time::new(1, b.into()) >= each);
    let share = |b: u32| each * i64::from(b);
    // Dots, where the notes then fit exactly and the number would not be a plain ratio.
    let plain = |b: u32| (length * i64::from(b)).is_integer();
    let dotted = UNITS.iter().find_map(|&b| match share(b) {
        s if s == Time::new(3, 2) => Some(Duration::new(b as u8, 1)),
        s if s == Time::new(7, 4) => Some(Duration::new(b as u8, 2)),
        _ => None,
    });
    let base = match (base, dotted) {
        (Some(b), _) if share(b) == Time::from_integer(1) => {
            return Ok(Sharing::Run(Duration::new(b as u8, 0), None));
        }
        (Some(b), None) => b,
        (Some(b), Some(_)) if plain(b) => b,
        (_, Some(dotted)) => return Ok(Sharing::Run(dotted, None)),
        (None, None) => return too("few", "the longest printed note is a whole note"),
    };
    if share(base) <= Time::new(1, 2) {
        return too("many", "the shortest printed note is a 64th");
    }
    // Eleven eighths in 3/4 are eleven in the time of six.
    let (notes, time) = if plain(base) {
        (count, *(length * i64::from(base)).numer())
    } else {
        (*share(base).denom(), *share(base).numer())
    };
    let small = |n: i64| u8::try_from(n).unwrap_or(u8::MAX);
    let ratio = TupletRatio {
        notes: small(notes),
        time: small(time),
    };
    if !ratio.is_valid() {
        let message = format!("{count} notes cannot share `{written}` in print");
        return wrong(
            span,
            &message,
            "give the run a simpler length, such as `run 1/2`",
        );
    }
    let mut printed = Duration::new(base as u8, 0);
    printed.tuplet = Some(ratio);
    let number = (notes != count).then_some(count as u8);
    Ok(Sharing::Run(printed, number))
}

/// A word for a tuplet, right or almost right.
struct TupletWord {
    /// `triplet` or `tuplet`.
    meant: &'static str,
    /// What to write instead of it, when it is not one of the two.
    instead: Option<String>,
    /// The numbers of the example in its help.
    example: (u8, u8),
}

/// The tuplet a word means: `triplet`, `tuplet`, one of them misspelled, or a name musicians have
/// for one, such as `quintuplet`.
fn tuplet_word(word: &str) -> Option<TupletWord> {
    let named = |numbers: (u8, u8)| TupletWord {
        meant: "tuplet",
        instead: Some(format!("tuplet {}:{}", numbers.0, numbers.1)),
        example: numbers,
    };
    let lower = word.to_lowercase();
    let near = |w: &str| crate::resolve::edit_distance(&lower, w) <= 1;
    Some(match lower.as_str() {
        "duplet" => named((2, 3)),
        "quadruplet" => named((4, 3)),
        "quintuplet" => named((5, 4)),
        "sextuplet" => named((6, 4)),
        "septuplet" => named((7, 4)),
        _ if near("triplet") => TupletWord {
            meant: "triplet",
            instead: (word != "triplet").then(|| "triplet".into()),
            example: (3, 2),
        },
        _ if near("tuplet") => TupletWord {
            meant: "tuplet",
            instead: (word != "tuplet").then(|| "tuplet".into()),
            example: (5, 4),
        },
        _ => return None,
    })
}

impl TupletWord {
    /// `triplet { C5/8 D E }`, or `tuplet 5:4 { C5/16 D E F G }`.
    fn sample(&self) -> String {
        let (notes, time) = self.example;
        let names = "D E F G A B".split(' ').take(usize::from(notes) - 1);
        let rest: String = names.map(|n| format!(" {n}")).collect();
        match self.meant {
            "triplet" => "`triplet { C5/8 D E }`".into(),
            _ => {
                let length = if notes < 5 { 8 } else { 16 };
                format!("`tuplet {notes}:{time} {{ C5/{length}{rest} }}`")
            }
        }
    }

    fn such_as(&self) -> String {
        format!("such as {}", self.sample())
    }

    /// The ratio that the word and the `numbers` after it say; or where the mistake is, if it is not
    /// the word, with its message and help.
    fn read(
        &self,
        numbers: &TupletNumbers,
    ) -> Result<TupletRatio, (Option<Span>, String, Option<String>)> {
        if let Some(instead) = &self.instead {
            let message = format!("`{}` is written `{instead}`", numbers.word);
            return Err((None, message, Some(self.such_as())));
        }
        let what = || {
            Some(format!(
                "{} is five notes in the time of four",
                self.sample()
            ))
        };
        let (notes, time) = match (self.meant, numbers.both) {
            ("triplet", None) if numbers.at.is_none() => (3, 2),
            ("triplet", both) => {
                let help = both.map(|(a, b)| format!("write `tuplet {a}:{b} {{ … }}`"));
                let message = "`triplet` is always 3 in the time of 2, so it takes no numbers";
                return Err((None, message.into(), help.or(Some(self.such_as()))));
            }
            (_, None) => return Err((None, "`tuplet` needs two numbers".into(), what())),
            (_, Some(both)) => both,
        };
        let small = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
        let ratio = TupletRatio {
            notes: small(notes),
            time: small(time),
        };
        if notes == time {
            let message = format!("`{notes}:{time}` changes nothing");
            return Err((numbers.at, message, what()));
        }
        if !ratio.is_valid() {
            let message = "the numbers of a tuplet go from 2 to 64";
            return Err((numbers.at, message.into(), None));
        }
        Ok(ratio)
    }
}

/// What stands between a tuplet's word and its `{`.
struct TupletNumbers {
    /// The word itself.
    word: String,
    /// Where the numbers are, if there is one.
    at: Option<Span>,
    /// `5:4`.
    both: Option<(u32, u32)>,
}

/// Reads the `5:4` that may follow the word at `toks[*i]`, or a part of it, leaving `*i` on its last
/// token.
fn tuplet_numbers(source: &str, toks: &[(Tok, Span)], i: &mut usize) -> TupletNumbers {
    let word = text_of(source, toks[*i].1).to_string();
    let after = &toks[*i + 1..];
    let is_part = |n: usize| {
        let (tok, at) = &after[n];
        let digits = text_of(source, *at).starts_with(|c: char| c.is_ascii_digit());
        let after_colon = n > 0 && after[n - 1].0 == Tok::Colon;
        *tok == Tok::Colon || digits || after_colon && matches!(tok, Tok::Name(_))
    };
    let count = (0..after.len()).take_while(|&n| is_part(n)).count();
    let at = count.checked_sub(1).map(|last| Span {
        start: after[0].1.start,
        end: after[last].1.end,
    });
    let both = match &after[..count] {
        [(Tok::Int(a), _), (Tok::Colon, _), (Tok::Int(b), _)] => Some((*a, *b)),
        _ => None,
    };
    *i += count;
    TupletNumbers { word, at, both }
}

/// What is before a `{` in a bar, being read up to its `}`: a hairpin, `rit`, a tuplet, `small`.
struct OpenBraces {
    what: Braced,
    /// What a `rit` or `accel` prints, when that is written.
    words: Option<String>,
    /// The bar and the item it starts before.
    from: (usize, usize),
    /// The word, with its hand.
    span: Span,
    brace: Span,
    /// How many errors there were when it opened.
    errors: usize,
    /// The code of its own mistakes.
    code: &'static str,
}

fn kind_word(kind: HairpinKind) -> &'static str {
    match kind {
        HairpinKind::Cresc => "cresc",
        HairpinKind::Dim => "dim",
    }
}

/// The hairpin a word means, and whether that is how zhiyin spells it.
fn hairpin_word(word: &str) -> Option<(HairpinKind, bool)> {
    let kind = match word.to_lowercase().trim_end_matches('.') {
        "cresc" | "crescendo" | "cres" => HairpinKind::Cresc,
        "dim" | "diminuendo" | "decrescendo" | "decresc" | "decres" => HairpinKind::Dim,
        _ => return None,
    };
    Some((kind, word == kind_word(kind)))
}

/// `ending`, or what a person may write for it.
fn ending_word(word: &str) -> bool {
    let number = |after: &str| after.bytes().all(|b| b.is_ascii_digit());
    word == "volta" || word.strip_prefix("ending").is_some_and(number)
}

/// The word that takes braces that `word` means, `cresc`, `dim`, `rit`, `accel`, `small` or `8va`, and the
/// code of its mistakes.
fn braced_word(word: &str) -> Option<(&'static str, &'static str)> {
    let hairpin = hairpin_word(word).map(|(kind, _)| kind_word(kind));
    let bend = || bend_word(word).map(|(kind, _)| kind.word());
    let small = || size_word(word).map(|(what, shown)| (shown, what.code()));
    let shown = hairpin.or_else(bend).map(|shown| (shown, "E0220"));
    shown.or_else(small)
}

/// What `word` means, right or almost right, when it is `small`, `8va` or `8vb`, and how that is spelled. `cue`
/// is another name of the size, and `15ma` a line for two octaves, which zhiyin does not have.
fn size_word(word: &str) -> Option<(Braced, &'static str)> {
    let lower = word.to_lowercase();
    let way = match lower.trim_end_matches('.') {
        "8va" | "8ve" | "ottava" | "15ma" | "15va" | "22ma" => Octave::Up,
        "8vb" | "8ba" | "15mb" | "15vb" | "22mb" => Octave::Down,
        "cue" => return Some((Braced::Small, "small")),
        lower if crate::resolve::edit_distance(lower, "small") <= 1 => {
            return Some((Braced::Small, "small"));
        }
        _ => return None,
    };
    Some((Braced::Octave(way), way.word()))
}

/// Reads the clef at `toks[*i]`, the word `clef` or almost that, leaving `*i` on its last token. An error covers
/// what belongs to it.
fn read_clef(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
) -> Result<(Clef, Span), Diagnostic> {
    let (word, start) = (text_of(source, toks[*i].1), toks[*i].1);
    let hand = matches!(toks.get(*i + 1), Some((Tok::Colon, _)));
    if hand {
        let _ = hand_after(source, toks, i, start);
    }
    let to = |i: usize| Span {
        start: start.start,
        end: toks[i].1.end,
    };
    // The word after it, if that is not music.
    let next = toks.get(*i + 1).and_then(|(tok, at)| {
        let text = text_of(source, *at);
        let named = ["treble", "bass"].map(|clef| text.eq_ignore_ascii_case(clef));
        let music = ["r", "q", "ped", "a-tempo", "tempo"].contains(&text)
            || is_dynamic(text)
            || is_jump(text)
            || lowercase_note(source, text, *at).is_some();
        let other = matches!(tok, Tok::Name(_)) && !music;
        (named.contains(&true) || other).then_some((text, named))
    });
    let clef = next.and_then(|(_, named)| match named {
        [true, _] => Some((Clef::Treble, "clef treble")),
        [_, true] => Some((Clef::Bass, "clef bass")),
        _ => None,
    });
    let which = "write `clef treble` or `clef bass`".to_string();
    *i += usize::from(next.is_some());
    let written = next.map_or(word.to_string(), |(text, _)| format!("{word} {text}"));
    let (message, help) = match (clef, next) {
        _ if hand => (
            "a clef is for the staff of its line, so it takes no hand".into(),
            which,
        ),
        (Some((clef, shown)), _) if written == shown => return Ok((clef, to(*i))),
        (Some((_, shown)), _) => (
            format!("`{written}` is written `{shown}`"),
            format!("such as `{shown} C4/1`"),
        ),
        (None, Some((other, _))) => (format!("`{other}` is not a clef of zhiyin"), which),
        (None, None) => ("`clef` needs the name of a clef".into(), which),
    };
    Err(err(source, "E0227", to(*i), &message, Some(&help)))
}

/// Checks where each clef stands (E0227, contract 0.12, D9). `unread` is as in `grace_places`.
fn clef_places(
    source: &str,
    line: &StaffLine,
    unread: &HashSet<(usize, usize)>,
    diags: &mut Vec<Diagnostic>,
) {
    for (k, c) in line.clefs.iter().enumerate() {
        let word = text_of(source, c.span);
        let bar = line.bars.get(c.bar).map_or(&[][..], Vec::as_slice);
        let before = c.item.checked_sub(1).and_then(|j| bar.get(j));
        let mut earlier = line.clefs[..k].iter();
        let (message, help) = if unread.contains(&(c.bar, c.item)) {
            continue;
        } else if earlier.any(|e| (e.bar, e.item) == (c.bar, c.item)) {
            (
                "there is a clef here already".to_string(),
                "keep one of the two".to_string(),
            )
        } else if let Some(BarItem::Grace(g)) = before {
            let graces = &source[g.span.start as usize..c.span.start as usize];
            let help = format!("`{word} {}`", graces.trim_end());
            ("a clef goes before the grace notes".into(), help)
        } else if c.item >= bar.len() {
            let help = "write it before the next note, after the `|`; the score draws it before the barline by itself";
            (
                format!("`{word}` has no note after it in this bar"),
                help.into(),
            )
        } else {
            continue;
        };
        diags.push(err(source, "E0227", c.span, &message, Some(&help)));
    }
}

/// The jump that the words at the start of `toks` mean, and how many they are: `dc-al-fine`, or what a person may
/// write for it, such as `D.C. al Fine` or `da capo al fine`.
fn jump_word(source: &str, toks: &[(Tok, Span)]) -> Option<(JumpWord, usize)> {
    let is_word = |(tok, _): &&(Tok, Span)| matches!(tok, Tok::Name(_) | Tok::Other(_));
    let words: Vec<&str> = (toks.iter().take_while(is_word).take(5))
        .map(|(_, at)| text_of(source, *at))
        .collect();
    // The longest first: `dc al fine` is no `dc`.
    (1..=words.len()).rev().find_map(|count| {
        let written = words[..count].concat().to_lowercase();
        let letters = written.replace(['.', '-', '_'], "");
        let (back, word) = [("dacapo", "dc"), ("dalsegno", "ds")]
            .into_iter()
            .find_map(|(long, short)| Some((letters.strip_prefix(long)?, short)))
            .unwrap_or((&letters, ""));
        let letters = format!("{word}{back}");
        let letters = match letters.as_str() {
            "alfine" | "fin" => "fine",
            "alcoda" => "tocoda",
            other => other,
        };
        let is_it = |w: &JumpWord| w.as_str().replace('-', "") == letters;
        let word = JumpWord::ALL.into_iter().find(is_it)?;
        Some((word, count))
    })
}

/// Where a jump word stands, for a help.
fn jump_example(word: JumpWord) -> String {
    match word {
        JumpWord::Segno | JumpWord::Coda => format!("`| {} D/1 |`", word.as_str()),
        JumpWord::End(_) => format!("`D/1 {} |`", word.as_str()),
    }
}

/// E0414: `segno` and `coda` go before the first note of a bar, the others before its barline.
fn jump_places(source: &str, line: &StaffLine, diags: &mut Vec<Diagnostic>) {
    for jump in &line.jumps {
        let items = line.bars.get(jump.bar).map_or(0, Vec::len);
        let word = jump.word.as_str();
        let such_as = jump_example(jump.word);
        let (message, help) = match jump.word {
            JumpWord::Segno | JumpWord::Coda if jump.item == 0 && items > 0 => continue,
            JumpWord::Segno | JumpWord::Coda if jump.item == items => {
                let message = format!("`{word}` has no note after it in this bar");
                let help = format!("it goes before the first note of a bar, such as {such_as}");
                (message, help)
            }
            JumpWord::Segno | JumpWord::Coda => {
                let message = format!("`{word}` stands in the middle of a bar");
                let help = format!("it goes before the first note of a bar, such as {such_as}");
                (message, help)
            }
            JumpWord::End(_) if jump.item == items && items > 0 => continue,
            JumpWord::End(_) if jump.item == 0 => {
                let message = format!("`{word}` stands at the start of a bar");
                let help =
                    format!("it goes at the end of one, before the barline, such as {such_as}");
                (message, help)
            }
            JumpWord::End(_) => {
                let message = format!("`{word}` stands in the middle of a bar");
                let help =
                    format!("it goes at the end of one, before the barline, such as {such_as}");
                (message, help)
            }
        };
        diags.push(err(source, "E0414", jump.span, &message, Some(&help)));
    }
}

/// The `}` that closes the `{` at `toks[open]`, on the same line.
fn closing_brace(toks: &[(Tok, Span)], open: usize) -> Option<usize> {
    let mut depth = 0;
    let line = &toks[open..line_end(toks, open)];
    let at = line.iter().position(|(t, _)| {
        depth += i32::from(*t == Tok::LBrace) - i32::from(*t == Tok::RBrace);
        depth == 0
    });
    at.map(|n| open + n)
}

/// True when the `}` at `toks[i]`, which closes nothing on its line, ends the block instead: it is
/// the last thing there, and no other line or `}` of the block follows.
fn closes_block(toks: &[(Tok, Span)], i: usize, in_block: bool) -> bool {
    let ends_line = matches!(toks.get(i + 1), None | Some((Tok::Newline, _)));
    let next = toks[i + 1..].iter().position(|(t, _)| *t != Tok::Newline);
    let goes_on = next.map(|n| &toks[i + 1 + n..]).is_some_and(|rest| {
        matches!(
            rest,
            [(Tok::RBrace, _), ..] | [(Tok::Name(_), _), (Tok::Colon, _), ..]
        )
    });
    in_block && ends_line && !goes_on
}

/// True when a `{` follows the word at `toks[i]`, with or without a hand between them.
fn opens_brace(toks: &[(Tok, Span)], i: usize) -> bool {
    match toks.get(i + 1) {
        Some((Tok::LBrace, _)) => true,
        Some((Tok::Colon, _)) => matches!(toks.get(i + 3), Some((Tok::LBrace, _))),
        _ => false,
    }
}

/// Reads the `:rh` or `:lh` that may follow the dynamic or hairpin at `toks[*i]`, leaving `*i` on its last
/// token: the hand, and the span of the whole. E0219 for anything else after the `:`.
fn hand_after(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    word: Span,
) -> Result<(Option<Hand>, Span), Diagnostic> {
    let Some((Tok::Colon, colon)) = toks.get(*i + 1) else {
        return Ok((None, word));
    };
    *i += 1;
    let mut end = colon.end;
    let mut hand = None;
    if let Some((tok, at)) = toks.get(*i + 1).filter(|(_, at)| at.start == colon.end)
        && !matches!(
            tok,
            Tok::Newline | Tok::RBrace | Tok::Pipe | Tok::RepeatSign { .. }
        )
    {
        *i += 1;
        end = at.end;
        hand = match &source[at.start as usize..at.end as usize] {
            "rh" => Some(Hand::Right),
            "lh" => Some(Hand::Left),
            _ => None,
        };
    }
    let span = Span {
        start: word.start,
        end,
    };
    if hand.is_some() && colon.start == word.end {
        return Ok((hand, span));
    }
    let text = &source[word.start as usize..word.end as usize];
    Err(err(
        source,
        "E0219",
        span,
        &format!(
            "`{}` is not for a hand",
            &source[span.start as usize..span.end as usize]
        ),
        Some(&format!(
            "`{text}:rh` is for the right hand alone and `{text}:lh` for the left"
        )),
    ))
}

/// Checks that each dynamic has something to start on (E0219, contract 0.9, D4). `unread` is as in
/// `grace_places`: what stands there has its own error.
fn dynamic_places(
    source: &str,
    line: &StaffLine,
    unread: &HashSet<(usize, usize)>,
    diags: &mut Vec<Diagnostic>,
) {
    let text = |at: Span| &source[at.start as usize..at.end as usize];
    for (k, d) in line.dynamics.iter().enumerate() {
        let place = (d.bar, d.item);
        let word = text(d.span);
        let bar = line.bars.get(d.bar).map_or(&[][..], Vec::as_slice);
        let before = d.item.checked_sub(1).and_then(|j| bar.get(j));
        let earlier = line.dynamics[..k].iter().find(|e| (e.bar, e.item) == place);
        let mut wrong = |message: &str, help: Option<&str>| {
            diags.push(err(source, "E0219", d.span, message, help));
        };
        match (bar.get(d.item), earlier) {
            _ if unread.contains(&place) => {}
            (Some(_), Some(e)) => wrong(
                &format!("this note already has a dynamic, `{}`", text(e.span)),
                None,
            ),
            (None, Some(e)) if line.hairpins.iter().any(|h| h.to == place) => wrong(
                &format!("this hairpin already ends at a dynamic, `{}`", text(e.span)),
                None,
            ),
            // One error for `C4/1 p f`, and the grace notes' own for `acciaccatura { D4 } p r/1`.
            (None, Some(_)) => {}
            (None | Some(BarItem::Rest(_) | BarItem::BarRest(..)), _)
                if matches!(before, Some(BarItem::Grace(_))) => {}
            (Some(_), None) => {
                if let Some(BarItem::Grace(g)) = before {
                    wrong(
                        "a dynamic goes before the grace notes",
                        Some(&format!(
                            "`{word} {}`",
                            source[g.span.start as usize..d.span.start as usize].trim_end()
                        )),
                    );
                }
            }
            (None, None) => {
                let on = before.map_or("C4/1", |b| text(b.span()));
                let note_f = if word == "f" {
                    "; for the note F, write `F`"
                } else {
                    ""
                };
                // `dim { … } pp` at the end of a line: where the hairpin goes (Q14).
                if line.hairpins.iter().any(|h| h.to == place) {
                    continue;
                }
                wrong(
                    &format!("`{word}` has no note after it in this bar"),
                    Some(&format!(
                        "a dynamic goes before the note it starts on: `{word} {on}`{note_f}"
                    )),
                );
            }
        }
    }
}

/// False for a word that is plainly not a note, even a misspelled one: a mark, a stray `~`, a
/// dynamic, or a rest with a wrong length or an octave (`r/3`, `r4`).
fn may_be_note(text: &str) -> bool {
    let rest = text
        .strip_prefix(['r', 'R', '_'])
        .is_some_and(|after| !after.starts_with(char::is_alphabetic));
    !(text.starts_with(['!', '~'])
        || text == "*"
        || text.len() > 1 && text.starts_with('"') && text.ends_with('"')
        || playing_word(text).is_some()
        || is_jump(text)
        || rest)
}

/// The most notes one `acciaccatura { }` may have (contract 0.7, section 8).
const MAX_ACCIACCATURAS: usize = 8;

/// What reading `acciaccatura { … }` or `trill-end { … }` gave.
enum Grace<T> {
    Read(T),
    Inside(Diagnostic),
    Skip(Diagnostic),
}

/// Reads `acciaccatura { … }` (or `appoggiatura { … }` when `long`) starting at the keyword, and
/// leaves `*i` on the closing `}` (contract 0.7, D1, D2, D10).
fn grace(source: &str, toks: &[(Tok, Span)], i: &mut usize, long: bool) -> Grace<GraceSyntax> {
    let (Tok::Name(word), keyword) = &toks[*i] else {
        unreachable!("called on the keyword")
    };
    let Some((Tok::LBrace, open)) = toks.get(*i + 1) else {
        // E0212: the notes go in braces. The help uses the note written after it, if any.
        let example = match toks.get(*i + 1) {
            Some((Tok::Note(n), _)) => pitch_text(source, n).to_string(),
            _ => "D4".to_string(),
        };
        return Grace::Skip(err(
            source,
            "E0212",
            *keyword,
            &format!("`{word}` needs its notes in braces"),
            Some(&format!("`{word} {{ {example} }}`")),
        ));
    };
    let Some(close) = closing_brace(toks, *i + 1) else {
        return Grace::Skip(err(
            source,
            "E0212",
            *open,
            "this `{` is not closed on its line",
            None,
        ));
    };
    let inside = &toks[*i + 2..close];
    *i = close;
    if inside.is_empty() {
        return Grace::Inside(err(
            source,
            "E0213",
            *keyword,
            &format!("`{word} {{ }}` needs at least one note"),
            None,
        ));
    }
    let mut notes = Vec::new();
    for (tok, span) in inside {
        let Some(n) = (match tok {
            Tok::Note(n) if n.ornament.is_none() && n.marks.is_empty() => Some(n),
            _ => None,
        }) else {
            let text = &source[span.start as usize..span.end as usize];
            if matches!(tok, Tok::Paren(_)) {
                let message = "a slur cannot start or end inside grace notes";
                return Grace::Inside(err(source, "E0218", *span, message, None));
            }
            if let Some(what) = playing_word(text) {
                let end = toks[close].1.end;
                return Grace::Inside(err(
                    source,
                    "E0219",
                    *span,
                    &format!("{what} goes before the grace notes"),
                    Some(&moved_out(source, keyword.start, end, *span)),
                ));
            }
            if tuplet_word(text).is_some() {
                let message = format!("`{text}` goes around the grace notes and their note");
                let help = "such as `triplet { acciaccatura { D5 } C5/8 D E }`";
                return Grace::Inside(err(source, "E0222", *span, &message, Some(help)));
            }
            if text == "run" {
                let message = "`run` goes around the grace notes and their note";
                let help = "such as `run 3/8 { acciaccatura { D5 } C5 D E F G }`";
                return Grace::Inside(err(source, "E0223", *span, message, Some(help)));
            }
            if matches!(tok, Tok::Str(_)) {
                let message = "words for the player go before the grace notes";
                let help = format!("such as `{text} acciaccatura {{ D5 }} C5/4`");
                return Grace::Inside(err(source, "E0230", *span, message, Some(&help)));
            }
            if text == "clef" {
                let message = "a clef goes before the grace notes";
                let help = "such as `clef treble acciaccatura { D5 } C5/4`";
                return Grace::Inside(err(source, "E0227", *span, message, Some(help)));
            }
            if trill_end_word(text) {
                let message = "the end of a trill goes after its note, not among grace notes";
                let help = "such as `acciaccatura { D5 } C5/2!tr trill-end { B4 C5 }`";
                return Grace::Inside(err(source, "E0228", *span, message, Some(help)));
            }
            if let Some((shown, code)) = braced_word(text) {
                let message = format!("`{shown}` goes around the grace notes and their note");
                let help = format!("such as `{shown} {{ acciaccatura {{ D5 }} C5/4 }}`");
                return Grace::Inside(err(source, code, *span, &message, Some(&help)));
            }
            return Grace::Inside(err(
                source,
                "E0213",
                *span,
                &format!("`{text}` cannot be a grace note"),
                Some("grace notes are single notes"),
            ));
        };
        if let Some(tie) = n.tie {
            return Grace::Inside(err(
                source,
                "E0213",
                tie,
                "a grace note cannot be tied",
                Some("remove the `~`"),
            ));
        }
        if long && !notes.is_empty() {
            return Grace::Inside(err(
                source,
                "E0215",
                *span,
                "an appoggiatura is one note",
                None,
            ));
        }
        // A longer run is not an ornament but a small cadenza, which `run` will write (0.12).
        if notes.len() == MAX_ACCIACCATURAS {
            return Grace::Inside(err(
                source,
                "E0215",
                *span,
                &format!("an acciaccatura has at most {MAX_ACCIACCATURAS} notes"),
                Some("write a longer run in `small { }`, or with `run`"),
            ));
        }
        // An appoggiatura's length is checked against its main note, once that is known (D2).
        if let Some(length) = n.length
            && !long
            && !matches!(length, (8, 0) | (16, 0) | (32, 0))
        {
            // E0214 at the length: from the `/` to the end of the note.
            let text = &source[n.span.start as usize..n.span.end as usize];
            let slash = text.find('/').unwrap_or(0);
            return Grace::Inside(err(
                source,
                "E0214",
                sub_span(n.span, slash, text.len()),
                &format!("`{}` is not a grace note length", &text[slash..]),
                Some("use `/8`, `/16` or `/32`"),
            ));
        }
        notes.push(n.clone());
    }
    Grace::Read(GraceSyntax {
        notes,
        long,
        span: *keyword,
    })
}

/// The most notes that may end a trill (contract 0.12, D10).
const MAX_TRILL_END: usize = 4;

/// Reads `trill-end { … }` at `toks[*i]`, or almost that word, and leaves `*i` on the closing `}`. It ends the
/// trill of the last item of `line` (E0228, contract 0.12, D10).
fn read_trill_end(
    source: &str,
    toks: &[(Tok, Span)],
    i: &mut usize,
    line: &StaffLine,
) -> Grace<TrillEndSyntax> {
    let keyword = toks[*i].1;
    let word = text_of(source, keyword);
    let such_as = "such as `F5/2!tr trill-end { E5 F }`";
    let wrong =
        |at: Span, message: &str, help: Option<&str>| err(source, "E0228", at, message, help);
    // What it comes right after; a `)` may stand between.
    let mut before = toks[..*i].iter().rev();
    let after = before.find(|(tok, _)| *tok != Tok::Paren(false));
    let bar = line.bars.len() - 1;
    let main = line.bars[bar].last();
    let (ornament, tie) = match main {
        Some(BarItem::Note(n)) => (n.ornament, n.tie),
        Some(BarItem::Chord(c)) => (c.ornament, c.tie),
        Some(BarItem::Repeat(r)) => (r.ornament, r.tie),
        Some(BarItem::Use(u)) => (u.ornament, u.tie),
        _ => (None, None),
    };
    let hand = match toks.get(*i + 1..*i + 3) {
        Some([(Tok::Colon, _), (Tok::Name(_), at)]) => Some(*at),
        _ => None,
    };
    let open = *i + if hand.is_some() { 3 } else { 1 };
    if !matches!(toks.get(open), Some((Tok::LBrace, _))) {
        return Grace::Skip(wrong(
            keyword,
            "`trill-end` needs its notes in braces",
            Some(such_as),
        ));
    }
    let Some(close) = closing_brace(toks, open) else {
        return Grace::Skip(wrong(
            toks[open].1,
            "this `{` is not closed on its line",
            None,
        ));
    };
    *i = close;
    let refuse = |at, message: &str, help| Grace::Inside(wrong(at, message, help));
    if word != "trill-end" {
        let message = format!("`{word}` is written `trill-end`");
        return refuse(keyword, &message, Some(such_as));
    }
    if let Some(at) = hand {
        let whole = Span {
            start: keyword.start,
            end: at.end,
        };
        let message = "the end of a trill is for the note before it, so it takes no hand";
        return refuse(whole, message, Some(such_as));
    }
    let is_note = !matches!(
        main,
        None | Some(BarItem::Rest(_) | BarItem::BarRest(..) | BarItem::Grace(_))
    );
    if !is_note {
        let message = "there is no trill before this `trill-end`";
        return refuse(keyword, message, Some(such_as));
    }
    match after {
        Some((Tok::RBrace, _))
            if line
                .trill_ends
                .last()
                .is_some_and(|t| (t.bar, t.item) == (bar, line.bars[bar].len() - 1)) =>
        {
            let message = "this trill has an end already";
            return refuse(
                keyword,
                message,
                Some("write all of its notes in one `trill-end { }`"),
            );
        }
        Some((Tok::RBrace, _)) => {
            let message = "`trill-end` goes right after its trill, before the `}`";
            return refuse(keyword, message, Some(such_as));
        }
        Some((Tok::Name(_) | Tok::Star, _)) if !matches!(main, Some(BarItem::Use(u)) if u.length.is_none()) =>
        {
            let message = "`trill-end` goes right after its trill";
            return refuse(keyword, message, Some(such_as));
        }
        _ => {}
    }
    if let Some((sign, at)) = ornament
        && sign.sign != Sign::Trill
    {
        let message = format!(
            "only a trill has an end, and this is `{}`",
            text_of(source, at)
        );
        return refuse(keyword, &message, Some(such_as));
    }
    if tie.is_some() {
        let message = "the trill goes on through this tie";
        let help = "write `trill-end` after the last note of the tie, such as `F5/2!tr~ F5/4 trill-end { E5 F }`";
        return refuse(keyword, message, Some(help));
    }
    let mut notes = Vec::new();
    for (tok, at) in &toks[open + 1..close] {
        let text = text_of(source, *at);
        let Tok::Note(n) = tok else {
            let message = format!("`{text}` cannot end a trill");
            return refuse(*at, &message, Some("the end of a trill is single notes"));
        };
        if let Some((_, at)) = n.ornament {
            let message = format!(
                "`{}` cannot stand on the end of a trill",
                text_of(source, at)
            );
            return refuse(at, &message, None);
        }
        if let Some((_, at)) = n.marks.first() {
            let message = format!(
                "`{}` cannot stand on the end of a trill",
                text_of(source, *at)
            );
            return refuse(*at, &message, None);
        }
        if let Some(tie) = n.tie {
            let message = "the end of a trill cannot be tied";
            return refuse(tie, message, Some("remove the `~`"));
        }
        if n.length.is_some() {
            let slash = text.find('/').unwrap_or(0);
            let message =
                "the notes that end a trill have no length: they are as fast as the trill";
            let help = format!("write `{}`", pitch_text(source, n));
            return refuse(sub_span(*at, slash, text.len()), message, Some(&help));
        }
        if notes.len() == MAX_TRILL_END {
            let message = format!("a trill ends with at most {MAX_TRILL_END} notes");
            return refuse(*at, &message, None);
        }
        notes.push(n.clone());
    }
    if notes.is_empty() {
        return refuse(keyword, "`trill-end { }` has no notes in it", None);
    }
    Grace::Read(TrillEndSyntax {
        bar,
        item: line.bars[bar].len() - 1,
        notes,
        span: keyword,
    })
}

/// True for `trill-end`, and for what is almost that: `Trill-End`, `trillend`, `nachschlag`.
fn trill_end_word(word: &str) -> bool {
    let letters = word.chars().filter(|c| !matches!(c, '-' | '_'));
    let letters = letters.collect::<String>().to_lowercase();
    matches!(letters.as_str(), "trillend" | "nachschlag")
}

/// E0212's message and help for `grace` and for a misspelled grace-note word.
fn not_a_grace_word(word: &str) -> (String, String) {
    (
        format!("`{word}` is not a word of zhiyin"),
        match grace_near_miss(word) {
            Some(meant) => format!("did you mean `{meant}`?"),
            None => "write `acciaccatura { … }` for a short grace note or `appoggiatura { … }` for a long one"
                .to_string(),
        },
    )
}

/// The grace-note word that `word` is one or two letters away from, if any (contract 0.7, D1).
/// Capitals count as the same letters, so `Acciaccatura` is a near miss.
fn grace_near_miss(word: &str) -> Option<&'static str> {
    if word.contains(['/', '~', '^', '!']) {
        return None;
    }
    let lower = word.to_lowercase();
    ["acciaccatura", "appoggiatura"]
        .into_iter()
        .find(|w| word != *w && crate::resolve::edit_distance(&lower, w) <= 2)
}

/// E0320 and E0321 (contract 0.7, D5): grace notes need a note, chord, `q` or name after them in
/// their bar, and a tie cannot pass over them. A tie that does is reported and removed, so no
/// second error follows.
///
/// `unread` holds the places (bar, item) where something was written that could not be read. A
/// grace note before one has its note, whose own error is enough.
fn grace_places(
    source: &str,
    line: &mut StaffLine,
    unread: &HashSet<(usize, usize)>,
    diags: &mut Vec<Diagnostic>,
) {
    for b in 0..line.bars.len() {
        for j in 0..line.bars[b].len() {
            let BarItem::Grace(g) = &line.bars[b][j] else {
                continue;
            };
            let at = g.span;
            match line.bars[b].get(j + 1) {
                Some(
                    BarItem::Note(_) | BarItem::Chord(_) | BarItem::Repeat(_) | BarItem::Use(_),
                ) => {}
                _ if unread.contains(&(b, j + 1)) => {}
                next => {
                    let help = matches!(next, Some(BarItem::Rest(_) | BarItem::BarRest(..)))
                        .then_some("a rest cannot have grace notes");
                    diags.push(err(
                        source,
                        "E0320",
                        at,
                        "grace notes need a note after them in the bar",
                        help,
                    ));
                }
            }
            let before = if j > 0 {
                line.bars[b].get_mut(j - 1)
            } else if b > 0 {
                line.bars[b - 1].last_mut()
            } else {
                None
            };
            let tie = match before {
                Some(BarItem::Note(n)) => n.tie.take(),
                Some(BarItem::Chord(c)) => {
                    let mut tie = c.tie.take();
                    for n in &mut c.notes {
                        tie = tie.or(n.tie.take());
                    }
                    tie
                }
                Some(BarItem::Repeat(r)) => r.tie.take(),
                Some(BarItem::Use(u)) => u.tie.take(),
                _ => None,
            };
            if let Some(tie) = tie {
                diags.push(err(
                    source,
                    "E0321",
                    tie,
                    "a tie cannot pass over grace notes",
                    Some("put the grace notes before the first note of the tie, or remove the `~`"),
                ));
            }
        }
    }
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
            [_, (Tok::Str(_), _)] if file.title.is_some() => twice(
                "the title is already set",
                Some("keep one `title` line, at the top of the file"),
            ),
            [_, (Tok::Str(text), _)] => {
                file.title = Some(text.clone());
                None
            }
            _ => wrong("`title` needs a string", "such as `title \"Minuet in G\"`"),
        };
    }
    if keyword == "chord-symbols" {
        return match line {
            [_, (Tok::Name(v), _)] if v == "on" || v == "off" => {
                file.chord_symbols = Some(v == "on");
                None
            }
            _ => Some(err(
                source,
                "E0117",
                line.get(1).map_or(whole, |(_, span)| *span),
                "`chord-symbols` is `on` or `off`",
                Some("write `chord-symbols on`"),
            )),
        };
    }
    if keyword == "ornaments" {
        // E0119 at the word that is wrong: the value, or whatever follows a right one.
        let style = match line.get(1) {
            Some((Tok::Name(v), _)) if v == "baroque" => Some(OrnamentStyle::Baroque),
            Some((Tok::Name(v), _)) if v == "modern" => Some(OrnamentStyle::Modern),
            _ => None,
        };
        let wrong_at = line.get(if style.is_some() { 2 } else { 1 });
        if style.is_some() && wrong_at.is_none() {
            if file.ornaments.is_some() {
                return twice(
                    "the ornaments style is already set",
                    Some("keep one `ornaments` line, at the top of the file"),
                );
            }
            file.ornaments = style;
            return None;
        }
        let (at, message) = match wrong_at {
            Some((_, span)) => {
                let text = &source[span.start as usize..span.end as usize];
                (*span, format!("`{text}` is not an ornaments style"))
            }
            None => (whole, "`ornaments` needs a style".to_string()),
        };
        return Some(err(
            source,
            "E0119",
            at,
            &message,
            Some("`ornaments baroque` or `ornaments modern`"),
        ));
    }
    if keyword == "final-rit" {
        // E0121 at the word that is wrong: the value, or whatever follows a right one.
        let value = match line.get(1) {
            Some((Tok::Name(v), _)) if v == "on" || v == "off" => Some(v == "on"),
            _ => None,
        };
        let wrong_at = line.get(if value.is_some() { 2 } else { 1 });
        if value.is_none() || wrong_at.is_some() {
            return Some(err(
                source,
                "E0121",
                wrong_at.map_or(whole, |(_, span)| *span),
                "`final-rit` is `on` or `off`",
                Some("`final-rit on` slows down at the end of the piece"),
            ));
        }
        if file.final_rit.is_some() {
            return twice(
                "`final-rit` is already set",
                Some("keep one `final-rit` line, at the top of the file"),
            );
        }
        file.final_rit = value;
        return None;
    }
    if keyword == "style" {
        // E0119 at the word that is wrong: the value, or whatever follows a right one.
        let known = matches!(line.get(1), Some((Tok::Name(v), _)) if v == "romantic");
        let wrong_at = line.get(if known { 2 } else { 1 });
        if known && wrong_at.is_none() {
            if file.style.is_some() {
                return twice(
                    "the style is already set",
                    Some("keep one `style` line, at the top of the file"),
                );
            }
            file.style = Some(Style::Romantic);
            return None;
        }
        let one = "the one style so far is `style romantic`";
        let (at, message, help) = match wrong_at {
            Some((_, span)) if known => (
                *span,
                "`style` takes one word".to_string(),
                "write `style romantic`",
            ),
            Some((_, span)) => {
                let text = &source[span.start as usize..span.end as usize];
                (*span, format!("`{text}` is not a style"), one)
            }
            None => (whole, "`style` needs a value".to_string(), one),
        };
        return Some(err(source, "E0119", at, &message, Some(help)));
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
                // E0323: a dynamic word, or `a-tempo`, cannot name a part (0.7, D12; 0.9, D15).
                playing_word(name).map(|what| {
                    let other = match instrument.as_str() {
                        "violin" => "vn",
                        "cello" => "vc",
                        "piano" => "pno",
                        "guitar" => "gt",
                        _ => "fl",
                    };
                    err(
                        source,
                        "E0323",
                        *name_span,
                        &format!("`{name}` is {what}, so it cannot name a part"),
                        Some(&format!("choose another name, such as `{other}`")),
                    )
                })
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
    if keyword == "tempo" {
        return match read_tempo(source, *key_span, &line[1..]) {
            Err(TempoError::Shape(message, help)) => wrong(
                &message,
                help.unwrap_or("write quarter notes per minute, such as `tempo 100`"),
            ),
            // A second tempo is one mistake, whatever its number.
            Ok(_) | Err(TempoError::Range(_)) if file.tempo.is_some() => {
                let help = format!(
                    "to change it later, write it in a bar: `{} C4/4`",
                    text_of(source, whole)
                );
                twice("the tempo is already set", Some(&help))
            }
            Err(TempoError::Range(d)) => Some(d),
            Ok(tempo) => {
                file.tempo = Some(tempo);
                None
            }
        };
    }
    let value = line.get(1);
    if line.len() > 2 {
        return time_wrong();
    }
    match (keyword.as_str(), value) {
        ("time", Some((Tok::Fraction(beats, unit), span))) => {
            if file.time.is_some() {
                return twice(
                    "the time signature is already set",
                    Some("keep one `time` line, at the top of the file"),
                );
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
        _ => time_wrong(),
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
pub(crate) fn not_a_note(source: &str, text: &str, span: Span) -> Diagnostic {
    err(
        source,
        "E0206",
        span,
        &format!("`{text}` is not a note"),
        Some("notes start with a capital letter A to G"),
    )
}

/// E0206 for `dom/2` when no `let` names `dom`: a name with a length or a tie is how a chord's
/// name is used, so say that it has not been given (0.7, D11).
fn unknown_use(source: &str, word: &str, span: Span) -> Option<Diagnostic> {
    // A mark after the name does not change what is wrong with it.
    let word = &word[..word.find(['!', '^']).unwrap_or(word.len())];
    let at = word.find(['/', '~'])?;
    let (name, length) = (&word[..at], word[at..].trim_end_matches('~'));
    // A note in lower case (`c4/2`) and a misspelled rest keep their own messages.
    if !is_name(name) || reserved(name) || lowercase_note(source, name, span).is_some() {
        return None;
    }
    use_word(word, &HashSet::from([name.to_string()]), span)?;
    if let Some(what) = playing_word(name) {
        return Some(err(
            source,
            "E0219",
            sub_span(span, 0, at),
            &format!("`{name}` is {what}, so it takes no length or tie"),
            Some(&format!(
                "write it before the note it starts on, such as `{name} C4/1`"
            )),
        ));
    }
    Some(err(
        source,
        "E0206",
        sub_span(span, 0, at),
        &format!("`{name}` is not a note or a name made with `let`"),
        Some(&if name == "rest" {
            format!("write `r{length}` for a rest")
        } else {
            format!("write a note, such as `D4{length}`, or define `{name}` with `let` first")
        }),
    ))
}

/// E0105: a word that is not a note, a name or a number.
fn unknown_word(source: &str, word: &str, span: Span) -> Diagnostic {
    err(
        source,
        "E0105",
        span,
        &format!("`{word}` is not a note, a name or a number"),
        // `r.` and `r..`: a rest with a dot but no length.
        match word.strip_prefix('r') {
            Some(dots) if !dots.is_empty() && dots.bytes().all(|b| b == b'.') => {
                let kind = if dots.len() == 1 {
                    "dotted"
                } else {
                    "double-dotted"
                };
                Some(format!("write `r/4{dots}` for a {kind} quarter rest"))
            }
            _ => Some("remove it, or check it for a typo".to_string()),
        }
        .as_deref(),
    )
}

/// The eight dynamic words (contract 0.7, D12; 0.9, D4).
fn is_dynamic(word: &str) -> bool {
    level(word).is_some()
}

/// What a word that may stand before a note is, when it cannot be a name.
fn playing_word(word: &str) -> Option<&'static str> {
    match word {
        "a-tempo" => Some("a tempo mark"),
        "ped" => Some("the pedal"),
        _ => is_dynamic(word).then_some("a dynamic"),
    }
}

/// The word that `word` means, `rit` or `accel`, and whether that is how zhiyin spells it.
fn bend_word(word: &str) -> Option<(Bend, bool)> {
    let lower = word.to_lowercase();
    let kind = match lower.trim_end_matches('.') {
        "rit" | "ritard" | "ritardando" | "ritenuto" | "rall" | "rallentando" => Bend::Rit,
        "accel" | "accelerando" => Bend::Accel,
        _ => return None,
    };
    Some((kind, word == kind.word()))
}

fn is_jump(word: &str) -> bool {
    JumpWord::ALL.iter().any(|j| j.as_str() == word)
}

/// True for `ped` written almost right: `Ped.`, `Ped`, `pedal`.
fn near_ped(word: &str) -> bool {
    let lower = word.to_lowercase();
    word != "ped" && matches!(lower.trim_end_matches('.'), "ped" | "pedal" | "pedale")
}

/// True for `a-tempo` written almost right: `atempo`, `A-tempo`, `a_tempo`.
fn near_a_tempo(word: &str) -> bool {
    let letters = word.chars().filter(|c| !matches!(c, '-' | '_' | '.'));
    word != "a-tempo" && letters.collect::<String>().eq_ignore_ascii_case("atempo")
}

fn level(word: &str) -> Option<Level> {
    Level::ALL.into_iter().find(|l| l.as_str() == word)
}

/// The text from `from` to `to` with the dynamic at `at` moved in front of it: `p [C4 E4]/1`.
fn moved_out(source: &str, from: u32, to: u32, at: Span) -> String {
    let text = |a: u32, b: u32| &source[a as usize..b as usize];
    let (before, after) = (text(from, at.start), text(at.end, to));
    format!(
        "`{} {}{}`",
        text(at.start, at.end),
        before,
        after.trim_start()
    )
}

fn sub_span(span: Span, from: usize, to: usize) -> Span {
    Span {
        start: span.start + from as u32,
        end: span.start + to as u32,
    }
}

/// True for `WORD` characters: everything but whitespace and punctuation tokens.
/// A pitch as written, without its length or tie: `C4` for `C4/4~`.
pub(crate) fn pitch_text<'a>(source: &'a str, n: &NoteSyntax) -> &'a str {
    let text = source[n.span.start as usize..n.span.end as usize].trim_end_matches('~');
    text.split(['/', '!', '^', '\'', '-'])
        .next()
        .unwrap_or(text)
}

/// The part of a chord after `]`: an optional length, then an optional `~`. The error is
/// what `note` says about a bad length.
fn chord_end(suffix: &str) -> (Option<(u8, u8)>, bool, Option<NoteError>) {
    let (text, tie) = match suffix.strip_suffix('~') {
        Some(t) => (t, true),
        None => (suffix, false),
    };
    if text.is_empty() {
        return (None, tie, None);
    }
    match note(&format!("C{text}"), Span { start: 0, end: 0 }) {
        Ok(n) if n.length.is_some() => (n.length, tie, None),
        Ok(_) => (None, tie, Some(NoteError::Malformed)),
        Err(e) => (None, tie, Some(e)),
    }
}

/// True where the next mark starts at byte `at`, in a word of marks that starts at `start`: such a
/// word is read one mark at a time.
fn mark_starts(source: &str, start: usize, at: usize) -> bool {
    if !source.is_char_boundary(at) {
        return false;
    }
    let word = &source[start..];
    let end = word
        .bytes()
        .position(|b| !in_word(b) || matches!(b, b'[' | b']'))
        .unwrap_or(word.len());
    let is_portato = at == start + 1 && read_sign(&word[..end]).1 == 2;
    word[at - start..].starts_with(['!', '^'])
        || (!is_portato && sign_at(&word[..end]).is_some())
            && at - start < end
            && sign_at(&word[at - start..end]) == Some(0)
}

/// The mark `!sym` or `!nosym` that starts at byte `at` and ends its word, if there is one.
fn mark_at(source: &str, at: usize) -> Option<&'static str> {
    let rest = source.as_bytes().get(at..)?;
    ["!sym", "!nosym"].into_iter().find(|mark| {
        rest.starts_with(mark.as_bytes())
            && rest
                .get(mark.len())
                .is_none_or(|b| !in_word(*b) || matches!(b, b'!' | b'[' | b']' | b'/' | b'~'))
    })
}

fn in_word(b: u8) -> bool {
    !matches!(
        b,
        b' ' | b'\t' | b'\r' | b'\n' | b':' | b'|' | b'{' | b'}' | b'(' | b')'
    )
}

/// `NAME = lower { lower | digit } { "-" ( lower | digit ) { lower | digit } }`.
/// `NAME "." NAME`, a staff of a part: `pno.rh`, maybe with a voice: `pno.lh.1`, `melody.2`.
fn is_staff_ref(word: &str) -> bool {
    // `pno.rh.x` is read as a staff too, so the resolver can say it is not one (E0315).
    let mut segments = word.split('.');
    segments.next().is_some_and(is_name) && {
        let rest: Vec<&str> = segments.collect();
        // `.1` and `.2` at the end are the voices of a staff (contract 0.12, D3).
        let is_number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        !rest.is_empty() && rest.iter().all(|s| is_name(s) || is_number(s))
    }
}

fn is_name(word: &str) -> bool {
    let b = word.as_bytes();
    b.first().is_some_and(u8::is_ascii_lowercase)
        && !b.ends_with(b"-")
        && !word.contains("--")
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// Names the lexer treats as chord names: every `let NAME` in the file, wherever it is.
/// Words that mean something else are left out, so `q/4` is still a repeat. `ornaments`,
/// `final-rit` and `style` cannot name a chord either, but they are kept here so that using one gives
/// no second error.
fn let_names(source: &str) -> HashSet<String> {
    source
        .lines()
        .filter_map(|line| {
            let rest = line.trim_start().strip_prefix("let ")?;
            let name: String = rest
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
                .collect();
            (is_name(&name)
                && (!reserved(&name)
                    || matches!(name.as_str(), "ornaments" | "final-rit" | "style")))
            .then_some(name)
        })
        .collect()
}

/// Words that cannot name a chord: the language's own words.
fn reserved(name: &str) -> bool {
    matches!(
        name,
        "q" | "r"
            | "bass"
            | "let"
            | "key"
            | "block"
            | "title"
            | "time"
            | "tempo"
            | "part"
            | "major"
            | "minor"
            | "chord-symbols"
            | "ornaments"
            | "final-rit"
            | "style"
    )
}

/// `NAME`, `NAME/LENGTH` or `NAME~` with a name from a `let`: a chord used in a bar.
fn use_word(word: &str, lets: &HashSet<String>, span: Span) -> Option<UseSyntax> {
    let at = word.find(['/', '~'])?;
    let (name, rest) = word.split_at(at);
    if !lets.contains(name) {
        return None;
    }
    let (rest, tie) = match rest.strip_suffix('~') {
        Some(r) => (r, true),
        None => (rest, false),
    };
    let length = if rest.is_empty() {
        None
    } else {
        note(&format!("C{rest}"), span).ok()?.length
    };
    Some(UseSyntax {
        name: name.to_string(),
        length,
        tie: tie.then_some(Span {
            start: span.end - 1,
            end: span.end,
        }),
        ornament: None,
        marks: Vec::new(),
        sym: None,
        span,
    })
}

/// A word with its `!` marks taken out: `C5/2!tr~` is `C5/2~` with a trill. The rest of the
/// lexer then reads the note as if the marks were not there.
struct Marks {
    word: String,
    ornament: Option<OrnamentSyntax>,
    marks: Vec<MarkSyntax>,
    finger: Option<FingerSyntax>,
    /// Where the marks were, as a byte offset into the word, and how long they were: what was
    /// written after them is that much further along in the source than it is in `word`.
    at: usize,
    removed: usize,
}

impl Marks {
    fn none(word: &str) -> Marks {
        Marks {
            word: word.to_string(),
            ornament: None,
            marks: Vec::new(),
            finger: None,
            at: word.len(),
            removed: 0,
        }
    }

    /// Puts the marks on the token the word without them gave, and moves what was found after
    /// them (a `~`, or an error in `diags`) to where it is in the source. Err for a rest, which
    /// takes only a fermata, with what to say.
    fn put_back(
        &self,
        source: &str,
        mut tok: Tok,
        lets: &HashSet<String>,
        word: Span,
        diags: &mut [Diagnostic],
    ) -> Result<Tok, Box<Diagnostic>> {
        if self.removed == 0 {
            return Ok(tok);
        }
        let marks_at = word.start + self.at as u32;
        let line_start = source[..marks_at as usize].rfind('\n').map_or(0, |n| n + 1);
        let column = source[line_start..marks_at as usize].chars().count() as u32 + 1;
        let shift_error = |d: &mut Diagnostic| {
            if d.column >= column {
                d.column += self.removed as u32;
            }
        };
        diags.iter_mut().for_each(shift_error);
        let shift = |tie: &mut Option<Span>| {
            if let Some(t) = tie
                .as_mut()
                .filter(|t| t.start >= marks_at && t.end < word.end)
            {
                t.start += self.removed as u32;
                t.end += self.removed as u32;
            }
        };
        // A finger belongs to one note, not to a whole chord.
        let chord = match &tok {
            Tok::Repeat(_) => Some(FingerOn::Repeat),
            Tok::Use(_) => Some(FingerOn::Let),
            Tok::Name(name) if name == "q" => Some(FingerOn::Repeat),
            Tok::Name(name) if lets.contains(name) => Some(FingerOn::Let),
            _ => None,
        };
        if let Some(((_, at), on)) = self.finger.zip(chord) {
            return Ok(Tok::Other(Box::new(chord_finger(source, at, on))));
        }
        // Of the marks, a rest takes only a fermata.
        let unfit = self.marks.iter().find(|(m, _)| *m != Mark::Fermata);
        let unfit = unfit.filter(|(_, m)| {
            self.ornament.is_none_or(|(_, o)| m.start < o.start)
                && self.finger.is_none_or(|(_, f)| m.start < f.start)
        });
        let on_a_rest = || match (self.ornament, self.finger) {
            _ if unfit.is_some() => {
                let (mark, at) = *unfit.expect("just looked");
                Some(Box::new(rest_mark(source, mark, at)))
            }
            (Some((_, at)), _) => {
                let message = "a rest cannot have an ornament";
                Some(Box::new(err(source, "E0216", at, message, None)))
            }
            (_, Some((_, at))) => Some(Box::new(rest_finger(source, at))),
            _ => None,
        };
        match &mut tok {
            Tok::Note(n) => {
                n.ornament = self.ornament;
                n.marks.clone_from(&self.marks);
                n.finger = self.finger;
                shift(&mut n.tie);
                // The note was read without its marks: with a `~`, its place stopped short of the end.
                if n.span.start >= marks_at {
                    n.span.start += self.removed as u32;
                }
                n.span.end = word.end;
            }
            Tok::Repeat(r) => {
                r.ornament = self.ornament;
                r.marks.clone_from(&self.marks);
                shift(&mut r.tie);
            }
            Tok::Use(u) => {
                u.ornament = self.ornament;
                u.marks.clone_from(&self.marks);
                shift(&mut u.tie);
            }
            // `q!tr` and `tri!tr`: with the running length.
            Tok::Name(name) if name == "q" => {
                return Ok(Tok::Repeat(RepeatSyntax {
                    length: None,
                    tie: None,
                    ornament: self.ornament,
                    marks: self.marks.clone(),
                    span: word,
                }));
            }
            Tok::Name(name) if lets.contains(name) => {
                return Ok(Tok::Use(UseSyntax {
                    name: name.clone(),
                    length: None,
                    tie: None,
                    ornament: self.ornament,
                    marks: self.marks.clone(),
                    sym: None,
                    span: word,
                }));
            }
            Tok::Rest(RestSyntax { marks, .. }) | Tok::BarRest(marks) => {
                if let Some(d) = on_a_rest() {
                    return Err(d);
                }
                if let Some((_, at)) = self.marks.first().filter(|_| self.word.starts_with('_')) {
                    return Err(Box::new(hidden_fermata(source, *at)));
                }
                marks.clone_from(&self.marks);
            }
            // `r!fermata`: with the running length.
            Tok::Name(name) if name == "r" => {
                return on_a_rest().map_or_else(
                    || {
                        Ok(Tok::Rest(RestSyntax {
                            hidden: false,
                            length: None,
                            marks: self.marks.clone(),
                            span: word,
                        }))
                    },
                    Err,
                );
            }
            // `r4!tr`: a rest with an octave, which has its own error.
            Tok::Name(name) if rest_octave_suffix(name).is_some() => {}
            // Any other name with a mark is a word that cannot be read.
            Tok::Name(name) => {
                let d = lowercase_note(source, name, word)
                    .unwrap_or_else(|| not_a_note(source, name, word));
                return Ok(Tok::Other(Box::new(d)));
            }
            Tok::Other(d) => {
                shift_error(d);
                // Quote it as it was written, with its marks.
                let written = format!("`{}` is", text_of(source, word));
                d.message = d.message.replace(&format!("`{}` is", self.word), &written);
            }
            _ => {}
        }
        Ok(tok)
    }
}

/// Takes the marks and the finger out of `word`, which starts at byte `start` (contract 0.8, D1,
/// D2, D8; 0.9, D1). They go after the length, in either order, and before the `~`; each mistake is
/// reported, and the word is read as meant.
fn take_marks(
    source: &str,
    word: &str,
    start: usize,
    lets: &HashSet<String>,
    diags: &mut Vec<Diagnostic>,
) -> Marks {
    // A `'` or a `-` after a word that is no note, chord or rest is part of that word.
    let sign = sign_at(word).filter(|&at| {
        let stem = word[..at].split(['/', '~']).next().unwrap_or("");
        !stem.starts_with(|c: char| c.is_ascii_lowercase())
            || matches!(stem, "q" | "r")
            || lets.contains(stem)
            || rest_octave_suffix(stem).is_some()
            || lowercase_note(source, stem, Span { start: 0, end: 0 }).is_some()
    });
    let Some(at) = word.find(['!', '^']).into_iter().chain(sign).min() else {
        return Marks::none(word);
    };
    let place = |from: usize, to: usize| Span {
        start: (start + from) as u32,
        end: (start + to) as u32,
    };
    let mut ornament = None;
    let mut marks_read: Vec<MarkSyntax> = Vec::new();
    let mut finger = None;
    let mut end = at;
    // A `~` between two marks: where it is, and the marks without it.
    let mut early_tie = None;
    let mut written = String::new();
    let before = diags.len();
    // `C5/2!trD5/2`: no space before the next note. The word is read as its first note.
    let next_note = without_brackets(word)[at..]
        .find(|c: char| ('A'..='G').contains(&c))
        .map(|n| at + n)
        .filter(|&n| note(&word[n..], place(n, n)).is_ok());
    if let Some(n) = next_note.or_else(|| chord_joined_on(source, start, word)) {
        diags.push(err(
            source,
            "E0104",
            place(0, word.len()),
            &format!("`{word}` runs two notes together"),
            Some(&format!("put a space before `{}`", &word[n..])),
        ));
        return Marks {
            word: word[..at].to_string(),
            ornament,
            marks: marks_read,
            finger,
            at,
            removed: word.len() - at,
        };
    }
    loop {
        let after = word[end..].trim_start_matches('~');
        if !after.starts_with(['!', '^']) && sign_at(after) != Some(0) {
            break;
        }
        if after.len() < word[end..].len() {
            let tie = end;
            end = word.len() - after.len();
            early_tie = early_tie.or(Some(place(tie, end)));
        }
        let shown = shown_before(source, start);
        // `'`, `-` and `-'`. The two signs the other way round are read as `-'` too.
        if sign_at(&word[end..]) == Some(0) {
            let (mark, len) = read_sign(&word[end..]);
            let here = place(end, end + len);
            if word[end..].starts_with("'-") {
                diags.push(err(
                    source,
                    "E0216",
                    place(end + 1, end + 2),
                    "dot and line together are written `-'`",
                    Some(&format!(
                        "`{shown}{}{written}-'{}`",
                        &word[..at],
                        &word[end + 2..]
                    )),
                ));
                marks_read.push((mark, here));
            } else {
                match second_mark(source, &marks_read, mark, here) {
                    Some(d) => diags.push(d),
                    None => marks_read.push((mark, here)),
                }
            }
            written.push_str(&word[end..end + len]);
            end += len;
            continue;
        }
        let is_finger = word[end..].starts_with('^');
        let name_at = end + 1;
        let name_end = word[name_at..]
            .find(['!', '~', '/', '^', '(', ')', '\'', '['])
            .into_iter()
            // In a finger's text a `-` is a finger change.
            .chain(sign_at(&word[name_at..]).filter(|_| !is_finger))
            .min()
            .map_or(word.len(), |n| name_at + n);
        // `!turn[Db B=]`: the brackets belong to the name.
        let name_end = ornament_brackets(source, start + end, start + name_end)
            .map_or(name_end, |n| n - start);
        let here = place(end, name_end);
        written.push_str(&word[end..name_end]);
        if is_finger {
            match read_finger(source, &word[name_at..name_end], here) {
                _ if finger.is_some() => diags.push(second_finger(source, here)),
                Ok(f) => finger = Some((f, here)),
                Err(d) => diags.push(d),
            }
            end = name_end;
            continue;
        }
        match mark_name(source, &word[name_at..name_end], here) {
            Err(d) => diags.push(d),
            Ok(Sort::Ornament(_)) if ornament.is_some() => {
                diags.push(second_ornament(source, here));
            }
            Ok(Sort::Ornament(named)) => ornament = Some((named, here)),
            Ok(Sort::Played(mark)) => match second_mark(source, &marks_read, mark, here) {
                Some(d) => diags.push(d),
                None => marks_read.push((mark, here)),
            },
        }
        end = name_end;
    }
    let (stem, marks, tail) = (&word[..at], written.as_str(), &word[end..]);
    let mut fixed = format!("{stem}{tail}");
    let only_fermata = ornament.is_none()
        && finger.is_none()
        && marks_read.iter().all(|(m, _)| *m == Mark::Fermata);
    let is_bracket = start > 0 && source.as_bytes()[start - 1] == b']';
    let shown = shown_before(source, start);
    if diags.len() == before {
        if let Some(at) = early_tie.filter(|_| !stem.ends_with('~')) {
            // E0109: `C5/2!tr~^3`.
            diags.push(err(
                source,
                "E0109",
                at,
                "`~` comes last on a note",
                Some(&format!("`{shown}{stem}{marks}~`")),
            ));
            fixed = format!("{stem}~");
        } else if stem.contains('/') && tail.starts_with('/') {
            // `C5/2^1/2`: read with its first length.
            let length = tail.trim_end_matches('~');
            let tie = &tail[length.len()..];
            diags.push(err(
                source,
                "E0104",
                place(end, end + length.len()),
                "this note already has a length",
                Some(&format!("`{shown}{stem}{marks}{tie}`")),
            ));
            fixed = format!("{stem}{tie}");
        } else if let Some(held) = stem.strip_suffix('~') {
            let tail = tail.trim_end_matches('~');
            // E0109: `C4/2~!tr`.
            diags.push(err(
                source,
                "E0109",
                place(held.len(), at),
                "`~` comes last on a note",
                Some(&format!("`{shown}{held}{tail}{marks}~`")),
            ));
            fixed = format!("{held}{tail}~");
        } else if reads_on(stem, tail) && !in_brackets(source, start) {
            // E0216: `C4/4'.`, `C'4/4`; E0217: `C^34`.
            let code = if marks.starts_with('^') {
                "E0217"
            } else {
                "E0216"
            };
            let rest = tail.trim_end_matches('~');
            let tie = &tail[rest.len()..];
            let message = if stem.contains('/') {
                format!("the whole length comes before `{marks}`")
            } else {
                format!("the octave comes before `{marks}`")
            };
            let help = format!("`{shown}{stem}{rest}{marks}{tie}`");
            diags.push(err(source, code, place(at, end), &message, Some(&help)));
        } else if tail.starts_with('/')
            // `r!tr/1`: a rest takes only a fermata, wherever another mark stands.
            && (stem != "r" || only_fermata)
            && stem != "R"
            // `tri^3/1`, `[C4 E4]^3/1`: what takes no finger is told so, wherever it stands.
            && !(finger.is_some()
                && ornament.is_none()
                && marks_read.is_empty()
                && (is_bracket || stem.starts_with(|c: char| c.is_ascii_lowercase())))
            // `[C4^1/2 E4]`: there the length itself is the mistake (E0111).
            && !in_brackets(source, start)
        {
            // E0216: `C4!tr/1`; E0217: `C4^3/1`.
            let code = if marks.starts_with('^') {
                "E0217"
            } else {
                "E0216"
            };
            let length = tail.trim_end_matches('~');
            let tie = &tail[length.len()..];
            diags.push(err(
                source,
                code,
                place(at, end),
                &format!("the length comes before `{marks}`"),
                Some(&format!("`{shown}{stem}{length}{marks}{tie}`")),
            ));
        }
    }
    // A finger with a mistake is not looked at again: one error for one mistake.
    let finger = finger.filter(|_| diags.len() == before);
    Marks {
        word: fixed,
        ornament,
        marks: marks_read,
        finger,
        at,
        removed: end - at,
    }
}

/// True when what stands after the marks, `tail`, is the rest of the note, chord or rest whose
/// start is `stem`: `C4/4'.` or `C'4/4`, but not `C4'/4`, whose whole length comes after.
fn reads_on(stem: &str, tail: &str) -> bool {
    let rest = tail.trim_end_matches('~');
    if rest.is_empty() || rest.starts_with('/') {
        return false;
    }
    // Its length reads as a note's does, whatever it is the length of.
    let word = match stem.find('/') {
        Some(at) => format!("C{}{rest}", &stem[at..]),
        None => format!("{stem}{rest}"),
    };
    note(&word, Span { start: 0, end: 0 }).is_ok()
}

/// The chord a word starting at `start` belongs to, when that is the end of one: `[C4 E4]`.
fn shown_before(source: &str, start: usize) -> &str {
    if start > 0 && source.as_bytes()[start - 1] == b']' {
        &source[source[..start].rfind('[').unwrap_or(start)..start]
    } else {
        ""
    }
}

/// The name in the mark at `at`, without its `!`.
fn text_at(source: &str, at: Span) -> &str {
    source[at.start as usize..at.end as usize].trim_start_matches('!')
}

/// Where the first `'` or `-` in `text` that is a mark stands (contract 0.9, D1). A `-` is one only
/// where nothing it could join follows: not in `a-tempo`, `E4-F4` or `^4-5`.
fn sign_at(text: &str) -> Option<usize> {
    text.char_indices().find_map(|(at, c)| {
        let is_mark = match c {
            '\'' => true,
            '-' => {
                let rest = text[at..].trim_start_matches('-');
                rest.is_empty() || rest.starts_with(['\'', '!', '^', '~', '/', ')'])
            }
            _ => false,
        };
        is_mark.then_some(at)
    })
}

/// The mark `'`, `-` or `-'` at the start of `text`, and how long it is. `'-` is read as `-'`.
fn read_sign(text: &str) -> (Mark, usize) {
    if text.starts_with("-'") || (text.starts_with("'-") && sign_at(&text[1..]) == Some(0)) {
        (Mark::Portato, 2)
    } else if text.starts_with('-') {
        (Mark::Tenuto, 1)
    } else {
        (Mark::Staccato, 1)
    }
}

/// `above` or `below` after the `:` at `toks[i]`, and where the word ends.
fn side_after(toks: &[(Tok, Span)], i: usize) -> Option<(&str, u32)> {
    match toks.get(i + 1) {
        Some((Tok::Name(side), at)) if side == "above" || side == "below" => Some((side, at.end)),
        _ => None,
    }
}

/// Where the word that ends at `end` really ends when a space splits its finger, `^ 3` or `^4- 5`:
/// the number belongs to it, so it is not reported again.
fn split_finger_end(source: &str, word: &str, end: usize) -> usize {
    let open = word.rsplit_once('^').is_some_and(|(_, f)| {
        f.is_empty()
            || f.strip_suffix('-')
                .is_some_and(|d| d.len() == 1 && d.starts_with(|c: char| c.is_ascii_digit()))
    });
    let rest = &source[end..];
    let number = rest.trim_start_matches([' ', '\t']);
    let digits = number
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(number.len());
    let whole = number[digits..]
        .chars()
        .next()
        .is_none_or(|c| !c.is_ascii() || !in_word(c as u8));
    if open && number.len() < rest.len() && digits > 0 && whole {
        end + (rest.len() - number.len()) + digits
    } else {
        end
    }
}

/// True at the `:` of `^3:below`: it belongs to the finger before it, not to a staff's name.
fn side_follows(source: &str, start: usize, i: usize) -> bool {
    source.as_bytes()[i] == b':'
        && source.as_bytes().get(i + 1) != Some(&b'|')
        && source[start..i].rsplit_once('^').is_some_and(|(_, f)| {
            f.starts_with(|c: char| c.is_ascii_digit())
                    // `^3:below:above` is one word too, so that it is one mistake.
                    && (!f.contains(':')
                        || source[i + 1..].starts_with(|c: char| c.is_ascii_lowercase()))
        })
}

/// What follows the `^`: `3`, `4-5` or `3:below` (contract 0.8, D8), or E0217.
fn read_finger(source: &str, text: &str, at: Span) -> Result<Finger, Diagnostic> {
    let wrong =
        |at: Span, message: &str, help: Option<&str>| Err(err(source, "E0217", at, message, help));
    if text.is_empty() {
        return wrong(
            at,
            "`^` needs a finger, `^1` to `^5`",
            Some("an accent is `!accent`"),
        );
    }
    let (fingers, side) = match text.split_once(':') {
        Some((f, side)) => (f, Some(side)),
        None => (text, None),
    };
    let finger = |t: &str| match t.as_bytes() {
        [d @ b'1'..=b'5'] => Some(d - b'0'),
        _ => None,
    };
    let read = match fingers.split_once('-') {
        Some((a, b)) => finger(a).zip(finger(b)).map(|(a, b)| (a, Some(b))),
        None => finger(fingers).map(|a| (a, None)),
    };
    let Some((first, change)) = read else {
        // `^4- 5` is a finger change with a space in it, not a tenuto.
        let goes_on = source[at.end as usize..]
            .trim_start_matches([' ', '\t'])
            .starts_with(|c: char| c.is_ascii_digit());
        if fingers.strip_suffix('-').and_then(finger).is_some() && !goes_on {
            let help = format!("a tenuto goes before the finger, `-^{}`", &fingers[..1]);
            return wrong(at, "a `-` after a finger is a finger change", Some(&help));
        }
        return wrong(
            at,
            &format!("`^{fingers}` is not a finger"),
            Some("the piano uses `^1` (thumb) to `^5`"),
        );
    };
    if change == Some(first) {
        return wrong(at, "a finger change needs two different fingers", None);
    }
    let place = match side {
        None => None,
        Some("above") => Some(Place::Above),
        Some("below") => Some(Place::Below),
        Some(other) => {
            let message = if other.is_empty() {
                format!("`^{text}` needs a side")
            } else {
                format!("`{other}` is not a side")
            };
            let from = 1 + fingers.len() + usize::from(!other.is_empty());
            return wrong(
                sub_span(at, from, 1 + text.len()),
                &message,
                Some("`^3:above` or `^3:below`"),
            );
        }
    };
    Ok(Finger {
        first,
        change,
        place,
    })
}

/// E0217: `C4/1 ^3`, a finger with a space before it; the help shows it on the note before it. After
/// something that takes no finger, or has one, that is what is wrong.
fn loose_finger(
    source: &str,
    word: &str,
    at: Span,
    toks: &[(Tok, Span)],
    lets: &HashSet<String>,
) -> Diagnostic {
    let mark = word.trim_end_matches('~');
    if let Err(d) = read_finger(source, &mark[1..], at) {
        return d;
    }
    let (before, there) = toks.last().map_or((None, at), |(t, sp)| (Some(t), *sp));
    let on = match before {
        Some(Tok::Note(n)) if n.finger.is_some() => return second_finger(source, at),
        Some(Tok::Note(_)) => &source[there.start as usize..there.end as usize],
        Some(Tok::Rest(_) | Tok::BarRest(_)) => return rest_finger(source, at),
        Some(Tok::Name(name)) if name == "r" => return rest_finger(source, at),
        Some(Tok::Repeat(_)) => return chord_finger(source, at, FingerOn::Repeat),
        Some(Tok::Name(name)) if name == "q" => {
            return chord_finger(source, at, FingerOn::Repeat);
        }
        Some(Tok::Use(_)) => return chord_finger(source, at, FingerOn::Let),
        Some(Tok::Name(name)) if lets.contains(name) => {
            return chord_finger(source, at, FingerOn::Let);
        }
        Some(Tok::ChordEnd { .. }) => {
            let inside = toks.iter().rev().skip(1).map(|(t, _)| t);
            let named = inside
                .take_while(|t| !matches!(t, Tok::LBracket))
                .any(|t| !matches!(t, Tok::Note(_)));
            let on = if named {
                FingerOn::Name
            } else {
                FingerOn::Chord
            };
            return chord_finger(source, at, on);
        }
        _ => "C4/1",
    };
    let tie = if on.ends_with('~') || word.ends_with('~') {
        "~"
    } else {
        ""
    };
    err(
        source,
        "E0217",
        at,
        &format!("`{word}` goes right after its note, with no space"),
        Some(&format!("`{}{mark}{tie}`", on.trim_end_matches('~'))),
    )
}

/// E0217: `C4/1^4^5`.
fn second_finger(source: &str, at: Span) -> Diagnostic {
    err(
        source,
        "E0217",
        at,
        "this note already has a finger",
        Some("to change finger on the note, write `^4-5`"),
    )
}

/// E0216: `_/1!fermata`.
fn hidden_fermata(source: &str, at: Span) -> Diagnostic {
    let message = "`_` prints nothing, so it cannot have a fermata";
    let help = "write it on a note or rest that is printed";
    err(source, "E0216", at, message, Some(help))
}

/// E0217: `r/1^3`.
fn rest_finger(source: &str, at: Span) -> Diagnostic {
    err(source, "E0217", at, "a rest cannot have a finger", None)
}

/// `[C4 maj7]/2!sym~` (E0109) and `[C4 maj7]!sym/2` (E0116): the length and the `~` belong to the
/// chord, so they come before the mark (contract 0.8, Q12).
fn sym_order(source: &str, word: &str, at: Span, toks: &[(Tok, Span)]) -> Option<Diagnostic> {
    let mark = ["!sym", "!nosym"].into_iter().find(|m| {
        word.strip_prefix(m)
            .is_some_and(|r| r.starts_with(['~', '/']))
    })?;
    let rest = &word[mark.len()..];
    let length = rest.trim_end_matches('~');
    let (code, message) = if length.is_empty() {
        ("E0109", format!("the `~` comes before `{mark}`"))
    } else {
        ("E0116", format!("the length comes before `{mark}`"))
    };
    let from = match toks.last() {
        Some((Tok::ChordEnd { .. }, _)) => {
            let open = toks.iter().rev().find(|(t, _)| matches!(t, Tok::LBracket));
            open.map(|(_, sp)| sp.start)
        }
        Some((Tok::Use(_) | Tok::Repeat(_) | Tok::Name(_), sp)) => Some(sp.start),
        _ => None,
    };
    let chord = from.map_or("[C4 maj7]/2", |from| {
        source[from as usize..at.start as usize]
            .trim_end()
            .trim_end_matches('~')
    });
    let tie = if rest.ends_with('~') { "~" } else { "" };
    Some(err(
        source,
        code,
        sub_span(at, mark.len(), word.len()),
        &message,
        Some(&format!("`{chord}{length}{tie} {mark}`")),
    ))
}

/// What a finger was written on, when that is a chord that takes none there.
enum FingerOn {
    /// After the `]`: `[C4 E4]/1^3`.
    Chord,
    /// On a named chord: `[C4 maj7 bass E^1]`.
    Name,
    /// In a `let`, or on a use of its name.
    Let,
    /// On a `q`.
    Repeat,
}

/// E0217: a finger on a whole chord, or on one whose notes are not written out in the bar.
fn chord_finger(source: &str, at: Span, on: FingerOn) -> Diagnostic {
    let (message, help) = match on {
        FingerOn::Chord => (
            "a chord's fingers go inside it, one for each note",
            "such as `[C4^1 E4^3]`",
        ),
        FingerOn::Name => (
            "a named chord has no fingers",
            "write the chord's notes out to finger them",
        ),
        FingerOn::Let => (
            "a chord named with `let` has no fingers",
            "write the chord out in the bar to finger it",
        ),
        FingerOn::Repeat => (
            "a chord repeated with `q` has no fingers",
            "write the chord out again to finger it",
        ),
    };
    err(source, "E0217", at, message, Some(help))
}

/// True inside a chord's brackets: its notes have no length of their own.
fn in_brackets(source: &str, at: usize) -> bool {
    let line = source[..at].rsplit('\n').next().unwrap_or("");
    line.rfind('[') > line.rfind(']')
}

/// E0216: `C4/1!tr!turn`.
fn second_ornament(source: &str, at: Span) -> Diagnostic {
    err(
        source,
        "E0216",
        at,
        "this note already has an ornament",
        None,
    )
}

/// E0216: `[C4 E4!tr]/1`.
fn ornament_in_chord(source: &str, at: Span) -> Diagnostic {
    err(
        source,
        "E0216",
        at,
        "a chord's ornament goes after the `]`",
        Some("such as `[C4 E4]/1!tr`; it decorates the highest note"),
    )
}

/// E0216: `[C4 E4']/1`.
fn mark_in_chord(source: &str, at: Span) -> Diagnostic {
    err(
        source,
        "E0216",
        at,
        "a chord's marks go after the `]`",
        Some("such as `[C4 E4]/1!accent`; they are for the whole chord"),
    )
}

/// What a note with this mark is: "be staccato", "have `!sfz`".
pub(crate) fn to_be(mark: Mark) -> &'static str {
    match mark {
        Mark::Staccato => "be staccato",
        Mark::Tenuto => "be tenuto",
        Mark::Portato => "be portato",
        Mark::Accent => "be accented",
        Mark::Marcato => "be marcato",
        Mark::Staccatissimo => "be staccatissimo",
        Mark::Fermata => "have a fermata",
        Mark::Arpeggio => "be rolled",
        _ => "have `!sfz`",
    }
}

/// E0216: `r/1'`.
fn rest_mark(source: &str, mark: Mark, at: Span) -> Diagnostic {
    let message = format!("a rest cannot {}", to_be(mark));
    err(source, "E0216", at, &message, None)
}

/// E0216 when a note with `marks` cannot take `mark` as well: it has it already, or one of
/// staccato, staccatissimo, tenuto and portato, or of accent and marcato, of which there is one at a time.
fn second_mark(source: &str, marks: &[MarkSyntax], mark: Mark, at: Span) -> Option<Diagnostic> {
    let (has, _) = marks.iter().find(|(m, _)| {
        *m == mark || (m.is_touch() && mark.is_touch()) || (m.is_accent() && mark.is_accent())
    })?;
    if matches!(
        (has, mark),
        (Mark::Staccato, Mark::Tenuto) | (Mark::Tenuto, Mark::Staccato)
    ) {
        return Some(err(
            source,
            "E0216",
            at,
            "dot and line together are written `-'`",
            Some("such as `C4/4-'`"),
        ));
    }
    let help = match (has, mark) {
        (Mark::Accent, Mark::Marcato) | (Mark::Marcato, Mark::Accent) => {
            Some("`!marcato` is the stronger accent; keep one of the two")
        }
        (Mark::Staccato, Mark::Staccatissimo) | (Mark::Staccatissimo, Mark::Staccato) => {
            Some("staccatissimo is the shorter one; keep one of the two")
        }
        _ => None,
    };
    if *has == Mark::Arpeggio {
        let message = "this chord is already rolled";
        return Some(err(source, "E0216", at, message, None));
    }
    let has = to_be(*has);
    let message = match (has.strip_prefix("be "), has.strip_prefix("have ")) {
        (Some(what), _) => format!("this note is already {what}"),
        (_, what) => format!("this note already has {}", what.unwrap_or(has)),
    };
    Some(err(source, "E0216", at, &message, help))
}

/// What a mark written with `!` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sort {
    Ornament(NamedOrnament),
    Played(Mark),
}

/// The mark with this name, without its `!`; or why there is none: a misspelling (E0120), or something
/// wrong in an ornament's brackets (E0229).
fn mark_name(source: &str, name: &str, at: Span) -> Result<Sort, Diagnostic> {
    let (name, brackets) = name.split_at(name.find('[').unwrap_or(name.len()));
    let ornament = |sign| {
        let from = at.start + 1 + name.len() as u32;
        ornament_notes(source, sign, brackets, from).map(Sort::Ornament)
    };
    match name {
        "tr" => return ornament(Sign::Trill),
        "mordent" => return ornament(Sign::Mordent),
        "prall" => return ornament(Sign::Prall),
        "turn" => return ornament(Sign::Turn),
        "accent" => return Ok(Sort::Played(Mark::Accent)),
        "marcato" => return Ok(Sort::Played(Mark::Marcato)),
        "staccatissimo" => return Ok(Sort::Played(Mark::Staccatissimo)),
        "sfz" => return Ok(Sort::Played(Mark::Sforzando)),
        "fermata" => return Ok(Sort::Played(Mark::Fermata)),
        "arpeggio" => return Ok(Sort::Played(Mark::Arpeggio)),
        _ => {}
    }
    if is_dynamic(name) {
        // The note it was written after, if there is one.
        let line = source[..at.start as usize].rsplit(['\n', '|', '{']).next();
        let before = line.unwrap_or("").trim_end();
        let plain = without_brackets(before);
        let from = match plain.rfind(['[', ']']) {
            Some(n) if plain[n..].starts_with(']') && !plain[n..].contains(' ') => {
                plain.rfind('[').unwrap_or(n)
            }
            _ => plain.rfind(char::is_whitespace).map_or(0, |n| n + 1),
        };
        let on = Some(&before[from..])
            .filter(|t| t.starts_with(|c: char| c == '[' || c.is_ascii_uppercase()));
        let on = on
            .filter(|_| !in_brackets(source, at.start as usize))
            .unwrap_or("C4/1");
        return Err(err(
            source,
            "E0120",
            at,
            &format!("dynamics are written without `!`: `{name}`"),
            Some(&format!("before the note they start on: `{name} {on}`")),
        ));
    }
    let help = match mark_near_miss(name) {
        Some(("", help)) => help.to_string(),
        Some((meant, _)) => format!("did you mean `!{meant}`?"),
        None => "the marks are `'`, `-`, `-'`, `!accent`, `!marcato`, `!staccatissimo`, `!sfz`, \
                 `!fermata`, `!arpeggio`, `!tr`, `!mordent`, `!prall` and `!turn`"
            .to_string(),
    };
    let message = format!("`!{name}` is not a mark of zhiyin");
    Err(err(source, "E0120", at, &message, Some(&help)))
}

/// Where the brackets of an ornament end, `!turn[Db B=]`, when they start at byte `at` of a word that
/// starts at `start` (contract 0.12, D11). With no `]` on the line, they end after the notes that could be
/// meant, so that only the missing `]` is reported.
fn ornament_brackets(source: &str, start: usize, at: usize) -> Option<usize> {
    let inside = source.get(at..)?.strip_prefix('[')?;
    let (_, name) = source[start..at].rsplit_once('!')?;
    if !name.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let name = ornament_near_miss(name)?;
    let inside = inside.split("//").next().unwrap_or("");
    let stop = inside.find(['[', ']', '|', '{', '}', '\n']);
    if let Some(end) = stop.filter(|&n| inside[n..].starts_with(']')) {
        return Some(at + 1 + end + 1);
    }
    let mut rest = &inside[..stop.unwrap_or(inside.len())];
    for _ in 0..if name == "turn" { 2 } else { 1 } {
        let word = rest.trim_start_matches([' ', '\t']);
        let len = word.find([' ', '\t', '\r', '~', '!', '^', ')']);
        let (word, after) = word.split_at(len.unwrap_or(word.len()));
        let bare = |n: NoteSyntax| n.octave.is_none() && n.length.is_none();
        if !note(word, Span { start: 0, end: 0 }).is_ok_and(bare) {
            break;
        }
        rest = after;
    }
    Some(rest.as_ptr() as usize - source.as_ptr() as usize)
}

/// Where the chord in `word`, which starts at byte `start`, begins when it is joined to an ornament,
/// `C5/2!tr[C5 E5]/2`: both have a length, so the brackets are not the ornament's.
fn chord_joined_on(source: &str, start: usize, word: &str) -> Option<usize> {
    let open = word.find('[')?;
    let end = ornament_brackets(source, start, start + open)? - start;
    let both = word[..open].contains('/') && word[end..].starts_with('/');
    (both && word[..end].ends_with(']')).then_some(open)
}

/// `text` with the brackets of its ornaments, and what is in them, as `_`: every byte stays in its place.
fn without_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(open) = text[at..].find('[').map(|n| at + n) {
        out.push_str(&text[at..open]);
        at = ornament_brackets(text, 0, open).unwrap_or(open + 1);
        match at == open + 1 {
            true => out.push('['),
            false => out.extend(std::iter::repeat_n('_', at - open)),
        }
    }
    out.push_str(&text[at..]);
    out
}

/// What an ornament with this sign says in its brackets, which start at byte `from`: the note above, the
/// one below, or for a turn both, in this order. E0229 for anything else.
fn ornament_notes(
    source: &str,
    sign: Sign,
    brackets: &str,
    from: u32,
) -> Result<NamedOrnament, Diagnostic> {
    let mut named = NamedOrnament {
        sign,
        above: None,
        below: None,
    };
    if brackets.is_empty() {
        return Ok(named);
    }
    let place = |from_byte: usize, to: usize| Span {
        start: from + from_byte as u32,
        end: from + to as u32,
    };
    let whole = place(0, brackets.len());
    let wrong =
        |at: Span, message: &str, help: &str| Err(err(source, "E0229", at, message, Some(help)));
    // The note it stands on, for the examples: C where that is not a note's word.
    let before = source[..from as usize]
        .rsplit_once('!')
        .map_or("", |b| b.0)
        .trim_end();
    let word = before.rsplit([' ', '\t', '\n', '(', '|', '{', ']']).next();
    let letter = word
        .and_then(|w| w.get(..1))
        .and_then(|w| note(w, whole).ok());
    let main = letter.map_or(Letter::C, |n| n.letter);
    let example = ornament_example(sign, main);
    let Some(inside) = brackets[1..].strip_suffix(']') else {
        return wrong(
            place(0, 1),
            "this `[` is not closed on its line",
            &format!("such as `{example}`"),
        );
    };
    let name = example.split('[').next().unwrap_or("");
    let mut notes = Vec::new();
    for word in inside.split_whitespace() {
        let at = 1 + word.as_ptr() as usize - inside.as_ptr() as usize;
        let at = place(at, at + word.len());
        let read = |word: &str| note(word, at).ok();
        let bare = |n: &NoteSyntax| {
            let sign = match n.accidental {
                None => "",
                Some(0) => "=",
                Some(1) => "#",
                Some(2) => "##",
                Some(-1) => "b",
                Some(_) => "bb",
            };
            format!("{:?}{sign}", n.letter)
        };
        match read(word) {
            Some(n) if n.octave.is_none() && n.length.is_none() && n.tie.is_none() => {
                notes.push(NeighbourSyntax {
                    letter: n.letter,
                    accidental: n.accidental,
                    span: at,
                });
            }
            Some(n) => {
                return wrong(
                    at,
                    "the notes of an ornament have no octave and no length: they are next to the note",
                    &format!("write `{}`", bare(&n)),
                );
            }
            None => {
                let first = word.chars().next().unwrap_or(' ');
                let capital = word.replacen(first, &first.to_uppercase().to_string(), 1);
                let help = if matches!(word, "#" | "b" | "=" | "##" | "bb") {
                    let letter = match sign {
                        Sign::Mordent => main.down().0,
                        _ => main.up().0,
                    };
                    format!("write its letter too, such as `{name}[{letter:?}{word}]`")
                } else if let Some(n) = read(&capital) {
                    format!("notes are capital letters: `{}`", bare(&n))
                } else {
                    "write a letter and its sign, such as `Db`".to_string()
                };
                return wrong(at, &format!("`{word}` is not a note"), &help);
            }
        }
    }
    match (sign, notes.as_slice()) {
        (_, []) => {
            let which = match sign {
                Sign::Turn => "the notes above and below",
                Sign::Mordent => "the note below",
                _ => "the note above",
            };
            let help = format!("name {which}, such as `{example}`");
            return wrong(whole, &format!("`{name}[ ]` has no note in it"), &help);
        }
        (Sign::Turn, [above, below]) => (named.above, named.below) = (Some(*above), Some(*below)),
        (Sign::Trill | Sign::Prall, [above]) => named.above = Some(*above),
        (Sign::Mordent, [below]) => named.below = Some(*below),
        (Sign::Turn, _) => {
            let message = "a turn has two notes: the one above, then the one below";
            let help = format!("such as `{example}`; a letter without a sign prints none");
            return wrong(whole, message, &help);
        }
        _ => {
            let side = match sign {
                Sign::Mordent => "below",
                _ => "above",
            };
            let message = format!("`{name}` has one note, the one {side}");
            return wrong(whole, &message, &format!("such as `{example}`"));
        }
    }
    Ok(named)
}

/// This ornament on a note with this letter, with its notes named: `!turn[D B]`.
pub(crate) fn ornament_example(sign: Sign, main: Letter) -> String {
    let (above, below) = (main.up().0, main.down().0);
    match sign {
        Sign::Trill => format!("!tr[{above:?}]"),
        Sign::Prall => format!("!prall[{above:?}]"),
        Sign::Mordent => format!("!mordent[{below:?}]"),
        Sign::Turn => format!("!turn[{above:?} {below:?}]"),
    }
}

/// The mark that `name` is a misspelling or another word of, if any; or, with no name, what to
/// write for a mark that has a sign instead of a word.
fn mark_near_miss(name: &str) -> Option<(&'static str, &'static str)> {
    let sign = |help| Some(("", help));
    match name.to_lowercase().as_str() {
        "sf" | "fz" | "sffz" | "sforz" | "sforzando" | "sforzato" => return Some(("sfz", "")),
        "marc" | "martellato" | "wedge" => return Some(("marcato", "")),
        "staccatiss" | "stroke" => return Some(("staccatissimo", "")),
        "staccato" | "stacc" | "dot" => return sign("staccato is `'`, such as `C4/4'`"),
        "tenuto" | "ten" | "line" => return sign("tenuto is `-`, such as `C4/4-`"),
        "ferm" | "fermate" | "hold" | "pause" | "corona" => return Some(("fermata", "")),
        lower if lower.starts_with('f') && crate::resolve::edit_distance(lower, "fermata") <= 2 => {
            return Some(("fermata", ""));
        }
        "arp" | "arpeggiate" | "arpeggiated" | "arpeggiato" | "roll" | "rolled" | "broken" => {
            return Some(("arpeggio", ""));
        }
        lower
            if lower.starts_with("ar") && crate::resolve::edit_distance(lower, "arpeggio") <= 3 =>
        {
            return Some(("arpeggio", ""));
        }
        "portato" => return sign("portato is `-'`, such as `C4/4-'`"),
        lower if lower.starts_with('a') && crate::resolve::edit_distance(lower, "accent") <= 2 => {
            return Some(("accent", ""));
        }
        lower if lower.starts_with('m') && crate::resolve::edit_distance(lower, "marcato") <= 2 => {
            return Some(("marcato", ""));
        }
        lower
            if lower.starts_with('s')
                && crate::resolve::edit_distance(lower, "staccatissimo") <= 3 =>
        {
            return Some(("staccatissimo", ""));
        }
        _ => {}
    }
    ornament_near_miss(name).map(|meant| (meant, ""))
}

/// The ornament that `name` is a misspelling or another word of, if any (contract 0.8, D11).
/// Capitals count as the same letters.
fn ornament_near_miss(name: &str) -> Option<&'static str> {
    let name = name.to_lowercase();
    match name.as_str() {
        "trill" | "trillo" | "tril" => return Some("tr"),
        "mord" => return Some("mordent"),
        "pralltriller" | "pralltrill" => return Some("prall"),
        "gruppetto" => return Some("turn"),
        _ => {}
    }
    [("mordent", 2), ("prall", 1), ("turn", 1), ("tr", 1)]
        .into_iter()
        .find(|(word, most)| {
            name.starts_with(&word[..1]) && crate::resolve::edit_distance(&name, word) <= *most
        })
        .map(|(word, _)| word)
}

/// The tokens, and the lexical errors the parser can't place itself (E0106).
fn lex(source: &str, lets: &HashSet<String>) -> (Vec<(Tok, Span)>, Vec<Diagnostic>) {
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
            // The first `:` of a line belongs to the staff's name: `melody:|: C5/1 :|`.
            b':' if bytes.get(i + 1) == Some(&b'|') && is_after_colon(&toks) => {
                let starts = bytes.get(i + 2) == Some(&b':');
                i += if starts { 3 } else { 2 };
                toks.push((Tok::RepeatSign { ends: true, starts }, span(i)));
            }
            b'|' if bytes.get(i + 1) == Some(&b':') => {
                i += 2;
                let (ends, starts) = (false, true);
                toks.push((Tok::RepeatSign { ends, starts }, span(i)));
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
            b'(' | b')' => {
                toks.push((Tok::Paren(c == b'('), span(i + 1)));
                i += 1;
            }
            b'[' => {
                toks.push((Tok::LBracket, span(i + 1)));
                i += 1;
            }
            b']' => {
                // `]/2.~`: the chord's length and tie touch the bracket.
                i += 1;
                loop {
                    while i < bytes.len()
                        && (in_word(bytes[i]) || side_follows(source, start, i))
                        && !matches!(bytes[i], b'[' | b']')
                        && mark_at(source, i).is_none()
                    {
                        i += 1;
                    }
                    match ornament_brackets(source, start, i) {
                        Some(end) => i = end,
                        None => break,
                    }
                }
                let marked = &source[start + 1..i];
                let found = diags.len();
                let marks = take_marks(source, marked, start + 1, lets, &mut diags);
                let suffix = marks.word.as_str();
                let (length, tie, bad) = chord_end(suffix);
                let tok = match bad {
                    None => Tok::ChordEnd {
                        length,
                        tie: tie.then(|| Span {
                            start: (i - 1) as u32,
                            end: i as u32,
                        }),
                        ornament: marks.ornament,
                        marks: marks.marks,
                        finger: marks.finger.map(|(_, at)| at),
                    },
                    // The marks were wrong, and that is reported already.
                    Some(_) if diags.len() > found => Tok::ChordEnd {
                        length: None,
                        tie: None,
                        ornament: None,
                        marks: Vec::new(),
                        finger: None,
                    },
                    Some(e) => Tok::Other(Box::new(word_error(
                        source,
                        &format!("C{suffix}"),
                        Span {
                            start: start as u32,
                            end: i as u32,
                        },
                        e,
                    ))),
                };
                toks.push((tok, span(i)));
            }
            // `“dolce”`, as a word processor writes it: read as if its quotes were straight.
            _ if source[i..].starts_with(['“', '”', '„']) => {
                let text = i + '“'.len_utf8();
                let line = source[text..].lines().next().unwrap_or("");
                let (len, mark) = match line.find(['“', '”', '"']) {
                    Some(n) => (n, line[n..].chars().next().map_or(0, char::len_utf8)),
                    None => (line.find(char::is_whitespace).unwrap_or(line.len()), 0),
                };
                i = text + len + mark;
                let words = &line[..len];
                let help = format!("write straight ones: `\"{words}\"`");
                let message = "these are curly quotes";
                diags.push(err(source, "E0105", span(i), message, Some(&help)));
                toks.push((Tok::Str(words.to_string()), span(i)));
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
                let loose = matches!(c, b'!' | b'\'' | b'-');
                // `//` starts a comment anywhere outside a string, even inside a word.
                loop {
                    while i < bytes.len()
                        && (in_word(bytes[i]) || side_follows(source, start, i))
                        && !matches!(bytes[i], b'[' | b']')
                        && !(bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/'))
                        && (i == start || mark_at(source, i).is_none())
                        // A word of marks is one mark at a time: `!sym!tr`.
                        && (i == start || !loose || !mark_starts(source, start, i))
                    {
                        i += 1;
                    }
                    let Some(end) = ornament_brackets(source, start, i) else {
                        break;
                    };
                    i = end;
                    if loose {
                        i += source[i..].bytes().take_while(|b| *b == b'~').count();
                        break;
                    }
                }
                let written = &source[start..i];
                i = split_finger_end(source, written, i);
                // `C4/1 !tr^3`: the finger belongs to the mark, whose space is the one mistake.
                if c == b'^'
                    && start > 0
                    && in_word(bytes[start - 1])
                    && matches!(toks.last(), Some((Tok::Loose(..), _)))
                    && read_finger(source, &written[1..], span(i)).is_ok()
                {
                    continue;
                }
                let found = diags.len();
                let marks = if loose || c == b'^' || c.is_ascii_digit() {
                    Marks::none(written)
                } else {
                    take_marks(source, written, start, lets, &mut diags)
                };
                let marks_wrong = diags.len() > found;
                let found = diags.len();
                let word = marks.word.as_str();
                let tok = if word.as_bytes()[0].is_ascii_digit() {
                    match number(word) {
                        Some(t) => t,
                        None => Tok::Other(Box::new(unknown_word(source, word, span(i)))),
                    }
                } else if let Some(u) = use_word(word, lets, span(i)) {
                    // `dom/2.`, `dom~`: a name from a `let`, with a length or a tie.
                    Tok::Use(u)
                } else if word == "!sym" || word == "!nosym" {
                    Tok::Mark(word == "!sym")
                } else if let Some(d) = sym_order(source, word, span(i), &toks) {
                    Tok::Other(Box::new(d))
                } else if word.starts_with('^') {
                    Tok::Other(Box::new(loose_finger(source, word, span(i), &toks, lets)))
                } else if let Some(name) = word.strip_prefix('!') {
                    // `C4/2 !tr~`: with its tie, it still belongs right after the note.
                    let bare = name.trim_end_matches('~');
                    match mark_name(source, bare, span(i)) {
                        Ok(mark) => {
                            let touching = bare == name && start > 0 && in_word(bytes[start - 1]);
                            Tok::Loose(mark, touching)
                        }
                        Err(d) => Tok::Other(Box::new(d)),
                    }
                } else if matches!(word.trim_end_matches('~'), "'" | "-" | "-'" | "'-") {
                    // `C4/1 '`.
                    let (mark, _) = read_sign(word);
                    let touching = !word.ends_with('~') && start > 0 && in_word(bytes[start - 1]);
                    Tok::Loose(Sort::Played(mark), touching)
                } else if word == "=" {
                    Tok::Equals
                } else if word == "*" {
                    Tok::Star
                } else if word.contains('*') && !in_brackets(source, start) {
                    // `C3/1*`: E0224.
                    let message = "`*` is a word of its own";
                    let help = "write a space on each side of it, such as `ped C3/4 E G *`";
                    Tok::Other(Box::new(err(source, "E0224", span(i), message, Some(help))))
                } else if let Some(mut many) = tilde_word(source, word, start, &mut diags) {
                    let (last, _) = many.pop().expect("at least one token");
                    toks.extend(many);
                    last
                } else if let Some(suffix) =
                    rest_octave_suffix(word).filter(|rest| rest.starts_with('/'))
                {
                    // `r4/4`: a rest has no octave. It keeps its length, so the bar still adds up.
                    // (A bare `r4` is a valid name; the parser reads it inside a bar.)
                    let sign = &word[..1];
                    diags.push(err(
                        source,
                        "E0107",
                        span(i),
                        "a rest has no octave",
                        Some(&format!("write `{sign}{suffix}`")),
                    ));
                    Tok::Rest(RestSyntax {
                        hidden: sign == "_",
                        length: rest_length(&format!("r{suffix}")).and_then(Result::ok),
                        marks: Vec::new(),
                        span: span(i),
                    })
                } else if word == "q~" || word.starts_with("q/") {
                    // `q/4.`, `q~`, `q/4~`: a repeated chord with its own length, maybe tied.
                    let rest = &word[1..];
                    let (rest, tie) = match rest.strip_suffix('~') {
                        Some(r) => (r, true),
                        None => (rest, false),
                    };
                    let tie = tie.then(|| Span {
                        start: (i - 1) as u32,
                        end: i as u32,
                    });
                    match note(&format!("C{rest}"), span(i)) {
                        Ok(n) => Tok::Repeat(RepeatSyntax {
                            length: n.length,
                            tie,
                            ornament: None,
                            marks: Vec::new(),
                            span: span(i),
                        }),
                        Err(e) => Tok::Other(Box::new(word_error(
                            source,
                            &format!("C{rest}"),
                            span(i),
                            e,
                        ))),
                    }
                } else if is_name(word)
                    || is_staff_ref(word)
                    || (word.len() > 1
                        && word.starts_with('#')
                        && word[1..].bytes().all(|b| b.is_ascii_digit()))
                {
                    // `#11`, `#9`, `#5`: alterations of a named chord (contract 0.6, D4).
                    Tok::Name(word.to_string())
                } else if word == "_" {
                    Tok::Rest(RestSyntax {
                        hidden: true,
                        length: None,
                        marks: Vec::new(),
                        span: span(i),
                    })
                } else if word == "R" || word.starts_with("R/") {
                    if word != "R" {
                        // `R/1`: the length is a mistake, but the bar is still read as one bar of silence.
                        diags.push(err(
                            source,
                            "E0108",
                            span(i),
                            "`R` rests a whole bar and takes no length",
                            Some("write `R`, or `r/1` for a rest of one whole note"),
                        ));
                    }
                    Tok::BarRest(Vec::new())
                } else if let Some(length) = rest_length(word) {
                    match length {
                        Ok(length) => Tok::Rest(RestSyntax {
                            hidden: word.starts_with('_'),
                            length: Some(length),
                            marks: Vec::new(),
                            span: span(i),
                        }),
                        Err(e) => Tok::Other(Box::new(word_error(source, word, span(i), e))),
                    }
                } else {
                    match note(word, span(i)) {
                        Ok(n) => Tok::Note(n),
                        Err(e) => Tok::Other(Box::new(word_error(source, word, span(i), e))),
                    }
                };
                let tok = marks.put_back(source, tok, lets, span(i), &mut diags[found..]);
                let tok = match tok {
                    // E0216, E0217: a rest is not played, so it takes no mark.
                    Err(d) => {
                        if !marks_wrong && diags.len() == found {
                            diags.push(*d);
                        }
                        Tok::Rest(RestSyntax {
                            hidden: word.starts_with('_'),
                            length: rest_length(word).and_then(Result::ok),
                            marks: Vec::new(),
                            span: span(i),
                        })
                    }
                    Ok(tok) => tok,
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
    let first = word.chars().next().unwrap_or(' ');
    match e {
        NoteError::Length { at, help } => crate::error(
            source,
            "E0103",
            sub_span(span, at, word.len()),
            format!("`{}` is not a note length", &word[at..]),
            Some(help.into()),
        ),
        NoteError::NotANote if first == 'R' => crate::error(
            source,
            "E0102",
            span,
            format!("`{word}` is not a rest"),
            Some("write `R` for a whole-bar rest, or `r/4` for a quarter rest".into()),
        ),
        NoteError::NotANote if first.is_ascii_uppercase() => crate::error(
            source,
            "E0102",
            sub_span(span, 0, 1),
            format!("`{first}` is not a note letter"),
            Some(if first == 'H' {
                "in German notation H means B; zhiyin uses A to G".into()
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

/// A word with a `~` in it: a note or rest tied to what follows (`C4/2~`), or a `~` in the wrong
/// place (E0109), read as the tie the writer meant so no second error follows. The tokens come
/// with their own spans. `None` when the word has no `~`, or is something else the other
/// branches read.
fn tilde_word(
    source: &str,
    word: &str,
    start: usize,
    diags: &mut Vec<Diagnostic>,
) -> Option<Vec<(Tok, Span)>> {
    let at = |from: usize, to: usize| Span {
        start: (start + from) as u32,
        end: (start + to) as u32,
    };
    let first = word.find('~')?;
    // `~` or `~~` standing alone: it belongs on the note before.
    if word.chars().all(|c| c == '~') {
        return Some(vec![(Tok::StrayTie, at(0, word.len()))]);
    }
    // `~C/2`: the `~` leads the next note instead of ending the one before.
    if first == 0 {
        let rest = word.trim_start_matches('~');
        let skipped = word.len() - rest.len();
        let n = note(rest, at(skipped, word.len())).ok()?;
        return Some(vec![
            (Tok::StrayTie, at(0, skipped)),
            (Tok::Note(n), at(skipped, word.len())),
        ]);
    }
    let stem = word.trim_end_matches('~');
    let tildes = word.len() - stem.len();
    if !stem.contains('~') {
        let tilde = |k: usize| at(stem.len() + k, stem.len() + k + 1);
        let hidden = stem.starts_with('_');
        if matches!(stem, "r" | "R" | "_") || matches!(rest_length(stem), Some(Ok(_))) {
            // E0109: a rest cannot be tied. It is read as the rest.
            let help = if stem == "R" {
                "remove the `~`"
            } else if hidden {
                "remove the `~`, or write one longer rest, such as `_/2`"
            } else {
                "remove the `~`, or write one longer rest, such as `r/2`"
            };
            diags.push(err(
                source,
                "E0109",
                tilde(0),
                "a rest cannot be tied",
                Some(help),
            ));
            let tok = if stem == "R" {
                Tok::BarRest(Vec::new())
            } else {
                Tok::Rest(RestSyntax {
                    hidden,
                    length: rest_length(stem).and_then(Result::ok),
                    marks: Vec::new(),
                    span: at(0, word.len()),
                })
            };
            return Some(vec![(tok, at(0, word.len()))]);
        }
        let n = note(stem, at(0, word.len())).ok()?;
        if tildes > 1 {
            diags.push(err(
                source,
                "E0109",
                tilde(1),
                "a note can be tied only once",
                Some("remove the extra `~`"),
            ));
        }
        let tok = Tok::Note(NoteSyntax {
            tie: Some(tilde(0)),
            ..n
        });
        return Some(vec![(tok, at(0, word.len()))]);
    }
    // A `~` inside the word. Either two notes run together (`C4/2~C/2`), or the `~` is before
    // the end of its own note (`C4~/4`, `C4/2~.`).
    let (left, right) = (&word[..first], &word[first + 1..]);
    let tilde = at(first, first + 1);
    let right_stem = right.trim_end_matches('~');
    if let (Ok(a), Ok(b)) = (
        note(left, at(0, first)),
        note(right_stem, at(first + 1, first + 1 + right_stem.len())),
    ) && !right_stem.contains('~')
    {
        diags.push(err(
            source,
            "E0109",
            tilde,
            &format!("`{word}` runs two notes together"),
            Some(&format!(
                "put a space after the `~`, such as `{left}~ {right}`"
            )),
        ));
        let b_tie =
            (right.len() > right_stem.len()).then(|| at(first + 1 + right_stem.len(), word.len()));
        return Some(vec![
            (
                Tok::Note(NoteSyntax {
                    tie: Some(tilde),
                    ..a
                }),
                at(0, first),
            ),
            (
                Tok::Note(NoteSyntax { tie: b_tie, ..b }),
                at(first + 1, word.len()),
            ),
        ]);
    }
    let fixed = format!("{left}{right}");
    if !right.contains('~')
        && let Ok(n) = note(&fixed, at(0, word.len()))
    {
        diags.push(err(
            source,
            "E0109",
            tilde,
            "a tie goes at the end of its note",
            Some(&format!("write `{fixed}~`")),
        ));
        return Some(vec![(
            Tok::Note(NoteSyntax {
                tie: Some(tilde),
                ..n
            }),
            at(0, word.len()),
        )]);
    }
    None
}

/// What follows the octave digit of a rest written with one (`r4/4` gives `/4`, `r4` gives
/// nothing), or `None` if the word is not a rest with an octave.
fn rest_octave_suffix(word: &str) -> Option<&str> {
    let after = word.strip_prefix(['r', '_'])?;
    let rest = after.strip_prefix(|c: char| c.is_ascii_digit())?;
    (rest.is_empty() || rest.starts_with('/')).then_some(rest)
}

/// The length of a rest word `r/4`, `r/8.` or `_/4`: `None` if the word is not a rest. The
/// length part reads exactly as a note's does, so the word is read as a C with that length.
fn rest_length(word: &str) -> Option<Result<(u8, u8), NoteError>> {
    let after = word.strip_prefix(['r', '_'])?.strip_prefix('/')?;
    let as_note = format!("C/{after}");
    Some(note(&as_note, Span { start: 0, end: 0 }).map(|n| n.length.expect("a length was written")))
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
                        help: "lengths are 1, 2, 4, 8, 16, 32 or 64; three in the time of two is `triplet { C5/8 D E }`",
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
        tie: None,
        ornament: None,
        marks: Vec::new(),
        finger: None,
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
        assert_eq!(file.tempo.map(|t| t.speed), Some(TempoSpeed::Quarters(100)));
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

    #[test]
    fn a_part_may_be_named_like_a_rest_with_an_octave() {
        // `r4` is a valid name; only inside a bar is it a rest written with an octave (E0107).
        let (file, diags) = parse("part r4 violin\nr4: C4/1\n");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(file.lines[0].staff, "r4");
        let (_, diags) = parse("melody: C4/4 r4 D E\n");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "E0107");
    }
}
