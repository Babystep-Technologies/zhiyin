//! zhiyin Core IR.
//!
//! The Core IR is the piece with every shorthand resolved: no carried octaves,
//! no key-relative letters, no blocks. Both readings (score and sound) are
//! produced from it alone. Values are immutable once built; `validate` checks
//! the invariants the types cannot express.
//!
//! Time is exact: every position and length is a fraction of a whole note.

mod repeats;

use num_rational::Ratio;
pub use repeats::{Played, back_from, is_a_join, joins, later_endings, play_order};
use serde::{Deserialize, Serialize};

/// An exact fraction of a whole note.
pub type Time = Ratio<i64>;

/// Serialises a `Time` as `"n/d"` (or `"n"` when whole), so IR files stay readable.
pub mod time_serde {
    use super::Time;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(t: &Time, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&super::fmt_time(*t))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Time, D::Error> {
        let text = String::deserialize(d)?;
        super::parse_time(&text).ok_or_else(|| D::Error::custom(format!("not a fraction: {text}")))
    }
}

/// The same for a `Time` that may be missing.
pub mod optional_time_serde {
    use super::Time;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(t: &Option<Time>, s: S) -> Result<S::Ok, S::Error> {
        match t {
            Some(t) => super::time_serde::serialize(t, s),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Time>, D::Error> {
        let read = |text: String| {
            super::parse_time(&text)
                .ok_or_else(|| D::Error::custom(format!("not a fraction: {text}")))
        };
        Option::<String>::deserialize(d)?.map(read).transpose()
    }
}

/// Serialises a tempo as a number when it is whole, as it always was, else as `"n/d"`.
pub mod tempo_serde {
    use super::{Time, fmt_time, parse_time};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(t: &Time, s: S) -> Result<S::Ok, S::Error> {
        if t.is_integer() {
            s.serialize_i64(t.to_integer())
        } else {
            s.serialize_str(&fmt_time(*t))
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Time, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            Whole(i64),
            Text(String),
        }
        match Either::deserialize(d)? {
            Either::Whole(n) => Ok(Time::from_integer(n)),
            Either::Text(text) => {
                parse_time(&text).ok_or_else(|| D::Error::custom(format!("not a tempo: {text}")))
            }
        }
    }
}

/// Formats a time as `n/d`, or `n` when the denominator is 1.
pub fn fmt_time(t: Time) -> String {
    if *t.denom() == 1 {
        t.numer().to_string()
    } else {
        format!("{}/{}", t.numer(), t.denom())
    }
}

/// Parses `n/d` or `n`.
pub fn parse_time(text: &str) -> Option<Time> {
    match text.split_once('/') {
        Some((n, d)) => {
            let d: i64 = d.trim().parse().ok()?;
            if d == 0 {
                return None;
            }
            Some(Ratio::new(n.trim().parse().ok()?, d))
        }
        None => Some(Ratio::from_integer(text.trim().parse().ok()?)),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub title: Option<String>,
    /// Quarter notes per minute at the start; exact, as `tempo 8=75` is 37½ of them.
    #[serde(with = "tempo_serde")]
    pub tempo: Time,
    /// What the score prints for that tempo, when it prints anything (contract 0.9, D9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tempo_mark: Option<TempoMark>,
    /// Every change of the tempo, in order, for all staves (contract 0.9, D10, D11).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tempo_changes: Vec<TempoChange>,
    /// When short grace notes sound (contract 0.7, D9); left out of the JSON when `baroque`.
    #[serde(default, skip_serializing_if = "OrnamentStyle::is_baroque")]
    pub ornaments: OrnamentStyle,
    /// `final-rit on`: the performance slows down at the end of the piece (contract 0.10, D16); left out
    /// of the JSON when off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub final_rit: bool,
    /// `style romantic`: how the performance is shaped (contract 0.12, D14); left out of the JSON
    /// when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    pub parts: Vec<Part>,
}

/// A tempo as printed: a word, a metronome mark, or both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TempoMark {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metronome: Option<Metronome>,
}

/// `4.=60`: sixty dotted quarters a minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Metronome {
    pub beat: Duration,
    pub per_minute: u32,
}

impl Metronome {
    /// The same speed in quarter notes a minute.
    pub fn quarters(self) -> Time {
        self.beat.value() * 4 * i64::from(self.per_minute)
    }
}

/// Where the tempo changes, on every staff at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TempoChange {
    #[serde(with = "time_serde")]
    pub at: Time,
    pub kind: TempoKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TempoKind {
    /// `tempo 60` in a bar: a new tempo from here on.
    Tempo {
        /// Quarter notes per minute.
        #[serde(with = "tempo_serde")]
        tempo: Time,
        mark: TempoMark,
    },
    /// `rit { }`: slower and slower until `to` (contract 0.9, D11).
    Rit {
        #[serde(with = "time_serde")]
        to: Time,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        words: Option<BendWords>,
    },
    /// `accel { }`: faster and faster until `to`.
    Accel {
        #[serde(with = "time_serde")]
        to: Time,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        words: Option<BendWords>,
    },
    /// `a-tempo`: back to the last tempo written with `tempo`.
    ATempo,
    /// Only in a piece written out by `Piece::unfold`: the music has gone back to a place that had
    /// this tempo, and an `a-tempo` after it goes to `main` (contract 0.13, D6).
    #[serde(skip)]
    Again { tempo: Time, main: Time },
}

/// `rit "poco rit." { }`: what the score prints in place of *rit.* or *accel.*, and how much slower or
/// faster it gets (contract 0.13, D8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BendWords {
    pub text: String,
    pub amount: Amount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Amount {
    /// *poco*: half as much as usual.
    Poco,
    Usual,
    /// *molto*: half as much again.
    Molto,
}

impl Amount {
    /// How much of its tempo a *rit.* loses or an *accel.* gains: a third, without a word that says more.
    fn change(self) -> Time {
        match self {
            Amount::Poco => Time::new(1, 6),
            Amount::Usual => Time::new(1, 3),
            Amount::Molto => Time::new(1, 2),
        }
    }
}

/// How fast the music goes from one place on, worked out from what is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stretch {
    pub from: Time,
    /// Quarter notes per minute at `from`.
    pub tempo: Time,
    /// Where a `rit` or `accel` ends, and the tempo it arrives at.
    pub bend: Option<(Time, Time)>,
}

/// The slowest and fastest a piece can go, in quarter notes a minute. MIDI stores 60,000,000 / tempo
/// in 24 bits, so 4 is the slowest it can hold.
pub const SLOWEST: i64 = 4;
pub const FASTEST: i64 = 999;

/// To a hundredth of a quarter note a minute, as the score writes a tempo.
fn hundredths(tempo: Time) -> Time {
    (tempo * 100).round() / 100
}

fn to_f64(t: Time) -> f64 {
    *t.numer() as f64 / *t.denom() as f64
}

/// The cube root of a positive number, by Newton's method. Only the four basic operations are used,
/// so that every machine, and WebAssembly, gives the same bits.
fn cube_root(v: f64) -> f64 {
    let mut y = v.max(1.0);
    for _ in 0..100 {
        y -= (y - v / (y * y)) / 3.0;
    }
    y
}

impl Stretch {
    /// How far `time` is through the bend, from 0 to 1, and the bend's `end³ - 1` where `end` is
    /// the last tempo as a part of the first. The tempo there is the cube root of `1 + a·x`: the
    /// curve that Friberg and Sundberg measured in final ritardandi, with q = 3 (contract 0.9, D11).
    fn curve(&self, time: Time) -> Option<(f64, f64)> {
        let (to, arrives) = self.bend.filter(|(_, arrives)| *arrives != self.tempo)?;
        let end = to_f64(arrives / self.tempo);
        let x = to_f64((time - self.from) / (to - self.from));
        Some((end * end * end - 1.0, x))
    }

    /// The tempo at `time`, in quarter notes a minute, to a hundredth.
    pub fn tempo_at(&self, time: Time) -> Time {
        match (self.bend, self.curve(time)) {
            (Some((to, arrives)), _) if time >= to => arrives,
            (_, Some((a, x))) if time > self.from => {
                let tempo = to_f64(self.tempo) * cube_root(1.0 + a * x);
                Time::new((tempo * 100.0).round() as i64, 100)
            }
            _ => self.tempo,
        }
    }

    /// Seconds from the start of the stretch to `time`.
    pub fn seconds(&self, time: Time) -> f64 {
        let quarter = 60.0 / to_f64(self.tempo);
        match (self.bend, self.curve(time)) {
            // The length of the bend times the integral of 1 / tempo.
            (Some((to, _)), Some((a, x))) => {
                let root = cube_root(1.0 + a * x);
                to_f64((to - self.from) * 4) * quarter * 1.5 * (root * root - 1.0) / a
            }
            _ => to_f64((time - self.from) * 4) * quarter,
        }
    }
}

/// `ornaments baroque` or `ornaments modern`: where an acciaccatura's time comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OrnamentStyle {
    /// On the beat: from the start of the note it belongs to.
    #[default]
    Baroque,
    /// Before the beat: from the end of the event before it.
    Modern,
}

/// How a player of one time shapes what is written (contract 0.12, D14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Grows into a much louder dynamic, and plays a cadenza as one gesture.
    Romantic,
}

impl OrnamentStyle {
    fn is_baroque(&self) -> bool {
        *self == OrnamentStyle::Baroque
    }
}

/// The music of one player on one instrument: one or more staves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// The name used in the source, such as `melody` or `vc`.
    pub id: String,
    pub instrument: Instrument,
    pub staves: Vec<Staff>,
    /// Each time the pedal of a piano is down, in order (contract 0.12, D5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pedals: Vec<Pedal>,
}

/// The pedal goes down at one place and comes up at another (contract 0.12, D5). Where the next one
/// goes down just as this one comes up, the pedal is changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pedal {
    #[serde(with = "time_serde")]
    pub down: Time,
    /// None when nothing is written: it comes up where the piece ends.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "optional_time_serde"
    )]
    pub up: Option<Time>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instrument {
    /// Display name, printed as the part name ("Cello").
    pub name: String,
    /// General MIDI program, 1 to 128 (1 = acoustic grand piano).
    pub midi_program: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Clef {
    Treble,
    Bass,
    /// The guitar's: a treble clef with a small 8 below. Pitches are the ones heard, which it prints
    /// an octave higher (contract 0.10, D1, D13).
    #[serde(rename = "treble_octave_down")]
    TrebleOctaveDown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Staff {
    /// `melody`, or `pno.rh` once two-staff instruments arrive.
    pub id: String,
    pub clef: Clef,
    /// Bars are laid over the events; they do not contain them.
    pub bars: Vec<Bar>,
    /// The key-signature timeline, used for printing. Empty means no signature.
    #[serde(default)]
    pub keys: Vec<KeySpan>,
    /// The dynamics written on this staff, in order (contract 0.9, D13).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dynamics: Vec<Dynamic>,
    /// The hairpins written on this staff, in order (contract 0.9, D13).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hairpins: Vec<Hairpin>,
    /// The words written on this staff, such as *dolce*, in order (contract 0.13, D7). They only print.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<Words>,
    /// The slurs written on this staff, in order (contract 0.9, D13).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slurs: Vec<Slur>,
    /// Every new clef after `clef`, in order (contract 0.12, D9). One may say what is there already.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clefs: Vec<ClefChange>,
    /// What is printed an octave away, in order (contract 0.12, D8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub octaves: Vec<OctaveLine>,
    /// One voice, or two: the upper one first (contract 0.12, D3).
    pub voices: Vec<Voice>,
}

/// `"dolce"`: words for the player, printed at the note, chord or rest that starts at `at`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Words {
    #[serde(with = "time_serde")]
    pub at: Time,
    pub text: String,
    /// Written before the dynamic at its place, and so printed left of it: *sempre pp*, not *pp sempre*.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub before_dynamic: bool,
}

/// A clef from one place on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClefChange {
    #[serde(with = "time_serde")]
    pub at: Time,
    pub clef: Clef,
}

/// The notes from one place to another under an `8va` or over an `8vb`. The pitches are the ones that
/// sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OctaveLine {
    #[serde(with = "time_serde")]
    pub from: Time,
    #[serde(with = "time_serde")]
    pub to: Time,
    pub sounds: Octave,
}

/// Where the notes sound, seen from where they are printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Octave {
    /// `8va`.
    Up,
    /// `8vb`.
    Down,
}

impl Octave {
    pub fn word(self) -> &'static str {
        match self {
            Octave::Up => "8va",
            Octave::Down => "8vb",
        }
    }
}

/// How loud the music is from one place on (contract 0.9, D4, D5). On a piano it is
/// for the hand that writes it (contract 0.11, Q10), and `one_hand` says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dynamic {
    /// Where an event of its staff's first voice starts, or a hairpin of its staff ends (Q14).
    #[serde(with = "time_serde")]
    pub at: Time,
    pub level: Level,
    /// For its own staff alone, on a part with two: every dynamic that a `.zy` file writes there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub one_hand: bool,
}

/// The eight dynamic words, from softest to loudest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ppp,
    Pp,
    P,
    Mp,
    Mf,
    F,
    Ff,
    Fff,
}

impl Level {
    pub const ALL: [Level; 8] = [
        Level::Ppp,
        Level::Pp,
        Level::P,
        Level::Mp,
        Level::Mf,
        Level::F,
        Level::Ff,
        Level::Fff,
    ];

    /// The word, as it is written and printed.
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Ppp => "ppp",
            Level::Pp => "pp",
            Level::P => "p",
            Level::Mp => "mp",
            Level::Mf => "mf",
            Level::F => "f",
            Level::Ff => "ff",
            Level::Fff => "fff",
        }
    }
}

/// `cresc { }` or `dim { }` (contract 0.9, D6): the music grows or fades from one place to another.
/// On a piano it is for the hand that writes it (contract 0.11, Q10), and `one_hand` says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hairpin {
    #[serde(with = "time_serde")]
    pub from: Time,
    #[serde(with = "time_serde")]
    pub to: Time,
    pub kind: HairpinKind,
    /// For its own staff alone, on a part with two: every hairpin that a `.zy` file writes there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub one_hand: bool,
    /// `cresc { … } ff | p`: the dynamic it arrives at, when another one starts right where it ends
    /// (contract 0.10, D3). Otherwise that dynamic of the staff says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrives: Option<Level>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HairpinKind {
    Cresc,
    Dim,
}

impl Hairpin {
    /// True when the two share some time; one may start where the other ends.
    pub fn overlaps(&self, other: &Hairpin) -> bool {
        self.from < other.to && other.from < self.to
    }

    /// Whether it can go from `start` to `end`: up for a `cresc`, down for a `dim`.
    pub fn goes(&self, start: Level, end: Level) -> bool {
        match self.kind {
            HairpinKind::Cresc => end > start,
            HairpinKind::Dim => end < start,
        }
    }

    /// The dynamic it arrives at from `start` when none says where: one word further.
    fn next_level(&self, start: Level) -> Level {
        let at = start as usize;
        match self.kind {
            HairpinKind::Cresc => Level::ALL[(at + 1).min(Level::ALL.len() - 1)],
            HairpinKind::Dim => Level::ALL[at.saturating_sub(1)],
        }
    }
}

/// `( )` (contract 0.9, D7): the notes from one event to another are played in one breath.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slur {
    /// The id of the note or chord it starts on.
    pub first: u32,
    /// The id of the note or chord it ends on.
    pub last: u32,
}

impl Staff {
    /// The clef the piece starts with, and every place where another one comes.
    pub fn printed_clefs(&self) -> (Clef, Vec<ClefChange>) {
        let mut now = self.clef;
        let mut changes = Vec::new();
        for c in &self.clefs {
            if c.clef != now {
                now = c.clef;
                changes.push(*c);
            }
        }
        match changes.first() {
            Some(c) if c.at == Ratio::from_integer(0) => {
                let first = c.clef;
                changes.remove(0);
                (first, changes)
            }
            _ => (self.clef, changes),
        }
    }

    /// The lines as they print: two of a kind with nothing between them are one.
    pub fn joined_octaves(&self) -> Vec<OctaveLine> {
        let mut out: Vec<OctaveLine> = Vec::new();
        for line in &self.octaves {
            match out.last_mut() {
                Some(last) if last.to == line.from && last.sounds == line.sounds => {
                    last.to = line.to;
                }
                _ => out.push(*line),
            }
        }
        out
    }

    /// Where event `i` of a voice of this staff stops sounding. The last note of a voice that ends before
    /// its free bar does sounds until the barline, unless it is marked short (contract 0.12, D6).
    pub fn sounds_until(&self, voice: &Voice, i: usize) -> Time {
        let event = &voice.events[i];
        let end = event.at.time + event.kind.length();
        let short = |m: &Mark| m.is_touch() && *m != Mark::Tenuto;
        let is_last = voice.events.get(i + 1).is_none_or(|e| e.at.time > end);
        let silent = event.kind.as_rest().is_some() || event.kind.as_grace().is_some();
        let marks = event.kind.marks();
        if silent || !is_last || marks.iter().any(short) || is_cut_by_marcato(&voice.events, i) {
            return end;
        }
        let mut free = self.bars.iter().filter(|b| b.free);
        free.find(|b| b.start < end && end < b.end())
            .map_or(end, Bar::end)
    }
}

/// Whether event `i` is short because it, or the note its tie comes from, is marcato: any mark that says
/// itself how long the note is comes first (contract 0.13, D10).
fn is_cut_by_marcato(events: &[Event], i: usize) -> bool {
    let first = (0..=i).rev().find(|&n| is_struck(events, n)).unwrap_or(i);
    let sound = || events[first..=i].iter().flat_map(|e| e.kind.marks());
    let ends = events[i].kind.marks();
    sound().any(|m| *m == Mark::Marcato)
        && !sound().any(|m| *m == Mark::Tenuto)
        && !ends.iter().any(|m| m.at_end())
}

/// Whether event `i` is a note or chord with something struck: not a rest, a grace note, or one that
/// ties from the event before hold whole.
pub fn is_struck(events: &[Event], i: usize) -> bool {
    is_struck_after(events, i, i.checked_sub(1), events[i].at.time)
}

/// The same, where another event is played before it than in the list, up to the end of its bar at `over`: the
/// start of a later ending, or of the coda (0.13).
pub fn is_struck_after(events: &[Event], i: usize, before: Option<usize>, over: Time) -> bool {
    let sounds = |e: &Event| -> Vec<(Pitch, bool)> {
        match &e.kind {
            EventKind::Note {
                pitch, tie_next, ..
            } => vec![(*pitch, *tie_next)],
            EventKind::Chord { notes, .. } => notes.iter().map(|n| (n.pitch, n.tie_next)).collect(),
            _ => Vec::new(),
        }
    };
    let held = before.map_or(Vec::new(), |before| {
        let before = &events[before];
        // A note tied over a barline is one event.
        let goes_on = before.at.time + before.kind.length() > over;
        let all = sounds(before).into_iter();
        let tied = all.filter(|(_, tie)| *tie || goes_on);
        tied.map(|(pitch, _)| pitch).collect()
    });
    sounds(&events[i])
        .iter()
        .any(|(pitch, _)| !held.contains(pitch))
}

/// How loud the music is at one place: on a dynamic, or on its way from one to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Loudness {
    pub from: Level,
    pub to: Level,
    /// How much of the way is done: 0 at `from`, 1 at `to`.
    pub done: Time,
}

impl Part {
    /// Whether the dynamic `d` of staff `i` is for its own staff alone: written so (`p:rh`), or
    /// inside a hairpin of the other staff, which goes on by itself (contract 0.9, D6).
    pub fn is_one_hand(&self, i: usize, d: &Dynamic) -> bool {
        d.one_hand
            || self.others(i).any(|s| {
                let mut hairpins = s.hairpins.iter();
                hairpins.any(|h| h.from < d.at && d.at < h.to)
            })
    }

    /// Whether the hairpin `h` of staff `i` is for its own staff alone: written so, or because the
    /// other staff has one at the same moment.
    pub fn is_one_hand_hairpin(&self, i: usize, h: &Hairpin) -> bool {
        h.one_hand
            || self
                .others(i)
                .any(|s| s.hairpins.iter().any(|o| o.overlaps(h)))
    }

    fn others(&self, staff: usize) -> impl Iterator<Item = &Staff> {
        let staves = self.staves.iter().enumerate();
        staves.filter(move |(i, _)| *i != staff).map(|(_, s)| s)
    }

    /// How loud one staff is at `time` (contract 0.9, D4 to D6): `mf` before the first dynamic. What
    /// was written last holds; at one moment, a staff's own dynamic goes before the other staff's.
    pub fn loudness_at(&self, staff: usize, time: Time) -> Loudness {
        let steady = |level| Loudness {
            from: level,
            to: level,
            done: Time::from_integer(0),
        };
        let staves = || self.staves.iter().enumerate();
        let (dynamic, hairpin) = self.in_force_at(staff, time);
        let Some(h) = hairpin else {
            return steady(dynamic.map_or(Level::Mf, |d| d.level));
        };
        let start = self.starts_at(staff, h);
        // The dynamic it arrives at, or the one right where it ends, says where it goes, when that
        // is the right way.
        let written = staves()
            .flat_map(|(i, s)| s.dynamics.iter().map(move |d| (i, d)))
            .filter(|(i, d)| d.at == h.to && (*i == staff || !self.is_one_hand(*i, d)))
            .max_by_key(|(i, _)| *i == staff)
            .map(|(_, d)| d.level);
        let written = h.arrives.or(written).filter(|&end| h.goes(start, end));
        let end = written.unwrap_or_else(|| h.next_level(start));
        if time >= h.to {
            return steady(end);
        }
        Loudness {
            from: start,
            to: end,
            done: (time - h.from) / (h.to - h.from),
        }
    }

    /// The last dynamic one staff has at `time`, and the hairpin that began after it, which may have
    /// ended since.
    fn in_force_at(&self, staff: usize, time: Time) -> (Option<&Dynamic>, Option<&Hairpin>) {
        let staves = || self.staves.iter().enumerate();
        let dynamic = staves()
            .flat_map(|(i, s)| s.dynamics.iter().map(move |d| (i, d)))
            .filter(|(i, d)| d.at <= time && (*i == staff || !self.is_one_hand(*i, d)))
            .max_by_key(|(i, d)| (d.at, *i == staff))
            .map(|(_, d)| d);
        let hairpin = staves()
            .flat_map(|(i, s)| s.hairpins.iter().map(move |h| (i, h)))
            .filter(|(i, h)| h.from <= time && (*i == staff || !self.is_one_hand_hairpin(*i, h)))
            .map(|(_, h)| h)
            .max_by_key(|h| h.from)
            .filter(|h| dynamic.is_none_or(|d| d.at <= h.from));
        (dynamic, hairpin)
    }

    /// Whether two staves have the same dynamic at `time`, or are inside the same hairpin (contract
    /// 0.10, D8).
    pub fn agree_at(&self, staves: [usize; 2], time: Time) -> bool {
        let [one, other] = staves.map(|staff| {
            let (_, hairpin) = self.in_force_at(staff, time);
            let inside = hairpin.filter(|h| time < h.to).map(|h| (h.from, h.to));
            (self.loudness_at(staff, time), inside)
        });
        one == other
    }

    /// The dynamic a hairpin starts from on one staff: the one written where it starts, or the one
    /// reached by then.
    pub fn starts_at(&self, staff: usize, h: &Hairpin) -> Level {
        self.written_at(staff, h.from)
            .unwrap_or_else(|| self.level_before(staff, h.from))
    }

    /// The dynamic written for one staff right at `time`, on it or for both.
    pub fn written_at(&self, staff: usize, time: Time) -> Option<Level> {
        self.dynamics_of(staff)
            .filter(|(_, d)| d.at == time)
            .max_by_key(|(i, _)| *i == staff)
            .map(|(_, d)| d.level)
    }

    /// Every dynamic that holds for one staff, with the staff it is written on.
    pub fn dynamics_of(&self, staff: usize) -> impl Iterator<Item = (usize, &Dynamic)> {
        let staves = self.staves.iter().enumerate();
        staves
            .flat_map(|(i, s)| s.dynamics.iter().map(move |d| (i, d)))
            .filter(move |(i, d)| *i == staff || !self.is_one_hand(*i, d))
    }

    /// Every hairpin that holds for one staff.
    pub fn hairpins_of(&self, staff: usize) -> impl Iterator<Item = &Hairpin> {
        let staves = self.staves.iter().enumerate();
        staves
            .flat_map(|(i, s)| s.hairpins.iter().map(move |h| (i, h)))
            .filter(move |(i, h)| *i == staff || !self.is_one_hand_hairpin(*i, h))
            .map(|(_, h)| h)
    }

    /// The dynamic a staff has reached just before `time`.
    pub fn level_before(&self, staff: usize, time: Time) -> Level {
        let dynamics = self.staves.iter().flat_map(|s| &s.dynamics).map(|d| d.at);
        let hairpins = self.staves.iter().flat_map(|s| &s.hairpins);
        // Nothing changes between the last place something was written and `time`.
        let last = dynamics
            .chain(hairpins.flat_map(|h| [h.from, h.to]))
            .filter(|at| *at < time)
            .max();
        match last {
            // A hairpin that ends at `time` has reached its end.
            Some(last) => self.loudness_at(staff, last.max(Time::from_integer(0))).to,
            None => Level::Mf,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    pub number: u32,
    #[serde(with = "time_serde")]
    pub start: Time,
    #[serde(with = "time_serde")]
    pub length: Time,
    pub time: TimeSig,
    /// How far into its time signature it starts: 0, but for an upbeat, which is short by it, and for the rest
    /// of a bar that a repeat sign cuts, which has the number of the part before the sign (contract 0.13, D3).
    #[serde(default = "zero", skip_serializing_if = "is_zero", with = "time_serde")]
    pub offset: Time,
    /// In free time (contract 0.12, D6): as long as the longest voice in it, whatever `time` says. A
    /// voice may end before the bar does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub free: bool,
    /// `|:` stands before it: a repeated section starts here (contract 0.13, D1).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat_start: bool,
    /// The ending it belongs to, from 1, under a bracket with that number (contract 0.13, D2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ending: Option<u32>,
    /// `:|` stands after it: the music goes back to the last `|:`, or to the beginning.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat_end: bool,
    /// How often the section it closes is played, when that is not twice (contract 0.14, D6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub times: Option<u32>,
    /// The name of the section that begins with it, in a box over it (contract 0.14, D4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// The segno stands over its beginning, where a *D.S.* goes back to (contract 0.13, D4).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub segno: bool,
    /// The coda starts with it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub coda: bool,
    /// What the words at its end tell the player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump: Option<Jump>,
}

/// The words at the end of a bar (contract 0.13, D4). `Fine` and `ToCoda` do nothing until the music has gone
/// back; the others go back, to the beginning (`Dc…`) or to the segno (`Ds…`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Jump {
    Fine,
    ToCoda,
    Dc,
    Ds,
    DcAlFine,
    DcAlCoda,
    DsAlFine,
    DsAlCoda,
}

impl Jump {
    pub const ALL: [Jump; 8] = [
        Jump::Fine,
        Jump::ToCoda,
        Jump::Dc,
        Jump::Ds,
        Jump::DcAlFine,
        Jump::DcAlCoda,
        Jump::DsAlFine,
        Jump::DsAlCoda,
    ];

    /// How zhiyin spells it.
    pub fn as_str(self) -> &'static str {
        match self {
            Jump::Fine => "fine",
            Jump::ToCoda => "to-coda",
            Jump::Dc => "dc",
            Jump::Ds => "ds",
            Jump::DcAlFine => "dc-al-fine",
            Jump::DcAlCoda => "dc-al-coda",
            Jump::DsAlFine => "ds-al-fine",
            Jump::DsAlCoda => "ds-al-coda",
        }
    }

    pub fn goes_back(self) -> bool {
        !matches!(self, Jump::Fine | Jump::ToCoda)
    }

    /// Whether it goes back to the segno, not to the beginning.
    pub fn to_segno(self) -> bool {
        matches!(self, Jump::Ds | Jump::DsAlFine | Jump::DsAlCoda)
    }
}

fn zero() -> Time {
    Time::from_integer(0)
}

fn is_zero(time: &Time) -> bool {
    *time == zero()
}

impl Bar {
    pub fn end(&self) -> Time {
        self.start + self.length
    }

    /// How much of the time signature is over where it ends. Less than all of it when what comes next in the
    /// order played goes on from there. A bar in free time is always whole.
    pub fn filled(&self) -> Time {
        if self.free {
            return self.time.bar_length();
        }
        self.offset + self.length
    }
}

/// A time signature is a pair, not a fraction: 3/4 and 6/8 are different meters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeSig {
    pub beats: u8,
    pub unit: u8,
}

impl TimeSig {
    /// The length of one full bar.
    pub fn bar_length(self) -> Time {
        Ratio::new(self.beats as i64, self.unit as i64)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeySpan {
    /// The place of a bar among those of the staff, from 1. That is its number, but behind an upbeat or a
    /// bar that a repeat sign cuts.
    pub from_bar: u32,
    pub key: Option<Key>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key {
    pub tonic: Letter,
    pub tonic_alter: i8,
    pub mode: Mode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Major,
    Minor,
}

impl Key {
    /// Sharps (positive) or flats (negative) in the key signature, on the circle of
    /// fifths: C major is 0, G major 1, F major -1. Natural minor sits three steps
    /// below its major (A minor 0, E minor 1). A tonic with a sharp or flat moves
    /// seven more, so a value outside -7..=7 is not a signature (E0502).
    pub fn fifths(self) -> i32 {
        let major = match self.tonic {
            Letter::F => -1,
            Letter::C => 0,
            Letter::G => 1,
            Letter::D => 2,
            Letter::A => 3,
            Letter::E => 4,
            Letter::B => 5,
        };
        let minor_shift = if self.mode == Mode::Minor { -3 } else { 0 };
        major + minor_shift + 7 * i32::from(self.tonic_alter)
    }

    /// What the signature does to a plain letter (rule A1): +1, -1, or 0.
    pub fn alter_for(self, letter: Letter) -> i8 {
        const SHARPS: [Letter; 7] = [
            Letter::F,
            Letter::C,
            Letter::G,
            Letter::D,
            Letter::A,
            Letter::E,
            Letter::B,
        ];
        let fifths = self.fifths();
        let position = |l: Letter| SHARPS.iter().position(|&x| x == l).expect("a letter") as i32;
        if fifths > 0 && position(letter) < fifths {
            1
        } else if fifths < 0 && 6 - position(letter) < -fifths {
            -1
        } else {
            0
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    pub events: Vec<Event>,
    /// The groups of notes with a number of their own, in order (contract 0.12, D1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tuplets: Vec<Tuplet>,
    /// What is printed at the size of grace notes, in order (contract 0.12, D7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub small: Vec<Passage>,
    /// The small notes that end its trills, in order (contract 0.12, D10).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trill_ends: Vec<TrillEnd>,
}

impl Voice {
    /// Whether the small notes that end a trill stand right before `at`.
    pub fn trill_ends_at(&self, at: Time) -> bool {
        let mut ending = self.trill_ends.iter().filter_map(|t| {
            let event = self.events.iter().find(|e| e.id == t.after)?;
            Some(event.at.time + event.kind.length())
        });
        ending.any(|end| end == at)
    }

    /// The small notes that end the trill on the event `id`.
    pub fn trill_end(&self, id: u32) -> &[EndNote] {
        let end = self.trill_ends.iter().find(|t| t.after == id);
        end.map_or(&[], |t| &t.notes)
    }

    /// Where each written note and rest starts and ends, each piece of a tied note too.
    fn written_edges(&self) -> Vec<(Time, Time)> {
        let mut edges = Vec::new();
        for event in &self.events {
            let mut at = event.at.time;
            match event.kind.as_rest() {
                Some((length, _, _)) => edges.push((at, at + length)),
                None if event.kind.as_grace().is_some() => {}
                None => edges.extend(event.kind.pieces().iter().map(|piece| {
                    let from = at;
                    at += piece.value();
                    (from, at)
                })),
            }
        }
        edges
    }

    /// Whether a tie goes on over a place.
    pub fn is_tied_at(&self, place: Time) -> bool {
        self.events.iter().any(|event| {
            let end = event.at.time + event.kind.length();
            let ties_on = match &event.kind {
                EventKind::Note { tie_next, .. } => *tie_next,
                EventKind::Chord { notes, .. } => notes.iter().any(|n| n.tie_next),
                _ => false,
            };
            let mut at = event.at.time;
            let mut inner = event.kind.pieces().into_iter().map(|piece| {
                at += piece.value();
                at
            });
            end == place && ties_on || end > place && inner.any(|at| at == place)
        })
    }
}

/// The small notes that end a trill (contract 0.12, D10): one to four, as fast as the trill, inside the time
/// of its note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrillEnd {
    /// The id of the event the trill ends on: the last one of its tie.
    pub after: u32,
    pub notes: Vec<EndNote>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndNote {
    /// One of the ids of the events.
    pub id: u32,
    pub pitch: Pitch,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finger: Option<Finger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<Span>,
}

/// From one place of a voice to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    #[serde(with = "time_serde")]
    pub from: Time,
    #[serde(with = "time_serde")]
    pub to: Time,
}

impl Passage {
    pub fn contains(self, at: Time) -> bool {
        self.from <= at && at < self.to
    }
}

/// One group of a `triplet { }` or `tuplet 5:4 { }`, or a `run 3/8 { }`: the written pieces from one place to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tuplet {
    #[serde(with = "time_serde")]
    pub from: Time,
    #[serde(with = "time_serde")]
    pub to: Time,
    pub ratio: TupletRatio,
    /// The number to print where it is not `ratio.notes`: three quarters in 5/8 have the ratio 6:5
    /// and a 3 (contract 0.12, D2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Opaque; positional in 0.x.
    pub id: u32,
    pub at: Position,
    pub kind: EventKind,
    /// Where in the source the event came from, as byte offsets. Absent for hand-built IR.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<Span>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

/// A position: exact time, then an order number. Order below zero is reserved for grace notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Position {
    #[serde(with = "time_serde")]
    pub time: Time,
    #[serde(default)]
    pub order: i16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
#[non_exhaustive]
pub enum EventKind {
    /// A sounding note. `written` is its first written piece; `tied` holds the pieces tied
    /// on after it, in order (empty for an untied note). The sound is one note as long as
    /// all the pieces together. Chords extend this enum in a later version.
    Note {
        pitch: Pitch,
        written: Duration,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tied: Vec<Duration>,
        /// Its last piece is tied to the same pitch of the next event, a chord or a note
        /// (invariant 10).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tie_next: bool,
        /// The ornament sign printed on its first written piece (contract 0.8, D9).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ornament: Option<Ornament>,
        /// The finger number printed on its first written piece (contract 0.8, D9).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        finger: Option<Finger>,
        /// How it is played (contract 0.9, D13): see [`Mark`].
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<Mark>,
    },
    /// Notes struck together, with one written length (contract 0.5, D9). The notes are in
    /// strictly rising pitch (invariant 9). A chord lies in one bar, so it has one written piece.
    Chord {
        notes: Vec<ChordNote>,
        written: Duration,
        /// The name the chord was written with (`[C4 maj7]`), kept so the score can print it
        /// (contract 0.6, D10). A chord written as notes, and a `q`, have none. Left out of
        /// the JSON unless it is to be printed.
        #[serde(default, skip_serializing_if = "name_is_unprinted")]
        name: Option<ChordName>,
        /// An ornament on the chord's highest note (contract 0.8, D3).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ornament: Option<Ornament>,
        /// How it is played (contract 0.9, D13): see [`Mark`].
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<Mark>,
    },
    /// A grace note (contract 0.7, D7): a small note with no time of its own in the bar. It sits
    /// at its main note's time with `order` below zero, one event per grace note in written order.
    /// `long` is an appoggiatura; otherwise an acciaccatura. When it sounds is the sound
    /// reading's choice; whether it prints a slash is the score's.
    Grace {
        pitch: Pitch,
        written: Duration,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        long: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        finger: Option<Finger>,
    },
    /// Silence. A normal rest has a written length (so its dots print); a full-bar
    /// rest has none and is exactly as long as its bar.
    Rest {
        #[serde(with = "time_serde")]
        length: Time,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        written: Option<Duration>,
        style: RestStyle,
        /// Only a fermata (contract 0.9, D13).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<Mark>,
    },
}

/// A mark on one note or chord that says how it is played (contract 0.9, D1). On tied notes the
/// marks that belong to the start of the sound print on the first written piece, and those that
/// belong to its end on the last (D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Mark {
    /// Short: a dot.
    Staccato,
    /// Held and a little louder: a line.
    Tenuto,
    /// Dot and line together.
    Portato,
    Accent,
    /// `sfz`.
    Sforzando,
    /// A stronger accent, and a little short: a wedge (contract 0.13, D10).
    Marcato,
    /// Shorter than staccato: a small stroke (contract 0.13, D10).
    Staccatissimo,
    /// Held, while everyone waits (D12). The only one a rest may have.
    Fermata,
    /// A chord whose notes enter one after another, from the lowest: a wavy line before it (contract
    /// 0.14, D1).
    Arpeggio,
}

impl Mark {
    /// True for a mark about the end of the sound; the others are about its start.
    pub fn at_end(self) -> bool {
        matches!(
            self,
            Mark::Staccato | Mark::Staccatissimo | Mark::Portato | Mark::Fermata
        )
    }

    /// True for staccato, staccatissimo, tenuto and portato, of which a note has at most one.
    pub fn is_touch(self) -> bool {
        matches!(
            self,
            Mark::Staccato | Mark::Staccatissimo | Mark::Tenuto | Mark::Portato
        )
    }

    /// True for the accent and the marcato, of which a note has at most one.
    pub fn is_accent(self) -> bool {
        matches!(self, Mark::Accent | Mark::Marcato)
    }
}

/// The four ornament signs (contract 0.8, D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sign {
    /// Rapid alternation with the note above.
    Trill,
    /// The note, the one below, the note.
    Mordent,
    /// The note, the one above, the note.
    Prall,
    /// The one above, the note, the one below, the note.
    Turn,
}

impl Finger {
    /// 1 to 5, and a change is to another.
    fn is_of_a_hand(self) -> bool {
        let known = |f: u8| (1..=5).contains(&f);
        known(self.first) && self.change.is_none_or(|c| known(c) && c != self.first)
    }
}

impl Sign {
    /// The neighbour notes it plays: (above, below).
    pub fn neighbours(self) -> (bool, bool) {
        match self {
            Sign::Trill | Sign::Prall => (true, false),
            Sign::Mordent => (false, true),
            Sign::Turn => (true, true),
        }
    }
}

/// An ornament: one printed sign that stands for several played notes (contract 0.8, D9). The
/// event stays one note; only the sound reading plays the others. The neighbour notes are worked
/// out already, from the key and the signs in force where the note is written (invariant 13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ornament {
    pub sign: Sign,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub above: Option<Pitch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<Pitch>,
    /// Whether the text names the note above with an accidental, `!tr[Eb]`: it prints then, even where
    /// the page says it already (contract 0.12, D11).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub above_signed: bool,
    /// The same for the note below.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub below_signed: bool,
}

/// Which finger plays a note (contract 0.8, D8): only the score uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finger {
    /// 1, the thumb, to 5.
    pub first: u8,
    /// The finger it changes to while the note is held, or a trill's second finger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<u8>,
    /// The side it was asked to print on; None is the staff's usual side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Above,
    Below,
}

/// A note letter and its alteration, without an octave: the root or the bass of a chord name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PitchClass {
    pub letter: Letter,
    pub alter: i8,
}

/// The name a chord was written with (contract 0.6, D10): `[G3 7 b9 bass B]` is root G, quality
/// `7`, text `7b9`, bass B.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChordName {
    pub root: PitchClass,
    /// The quality as written: `maj7`.
    pub quality: String,
    /// The quality and the alterations as written, which is what the score prints: `7b9`.
    pub text: String,
    /// The `bass` note, if there is one. The chord's lowest note has this letter and alteration
    /// (invariant 11).
    pub bass: Option<PitchClass>,
    /// True when the score prints the name above the staff.
    pub print: bool,
}

/// The nineteen qualities a chord name can have (contract 0.6, D2).
pub const CHORD_QUALITIES: [&str; 19] = [
    "maj", "m", "dim", "aug", "sus2", "sus4", "6", "m6", "7", "maj7", "m7", "m7b5", "dim7", "9",
    "maj9", "m9", "11", "13", "add9",
];

fn name_is_unprinted(name: &Option<ChordName>) -> bool {
    name.as_ref().is_none_or(|n| !n.print)
}

/// One note of a chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChordNote {
    pub pitch: Pitch,
    /// Tied to the same pitch of the next event.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tie_next: bool,
    /// The finger number printed with this note of the chord (contract 0.8, D9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finger: Option<Finger>,
}

/// How a rest is drawn. All sound the same: silence is the absence of notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RestStyle {
    /// A rest of its written length.
    Normal,
    /// One bar of silence, drawn centred whatever the time signature.
    FullBar,
    /// `_` (contract 0.12, D4): nothing is drawn, because the other voice of the staff plays. Without
    /// a written length it is a whole bar in which this voice is not written.
    Hidden,
}

impl EventKind {
    /// The pitch and written length, when the event is a note.
    pub fn as_note(&self) -> Option<(Pitch, Duration)> {
        match self {
            EventKind::Note { pitch, written, .. } => Some((*pitch, *written)),
            EventKind::Rest { .. } | EventKind::Chord { .. } | EventKind::Grace { .. } => None,
        }
    }

    /// The notes and written length, when the event is a chord.
    pub fn as_chord(&self) -> Option<(&[ChordNote], Duration)> {
        match self {
            EventKind::Chord { notes, written, .. } => Some((notes, *written)),
            _ => None,
        }
    }

    /// The pitch and every written piece, first to last, when the event is a note.
    pub fn as_note_pieces(&self) -> Option<(Pitch, Vec<Duration>)> {
        match self {
            EventKind::Note {
                pitch,
                written,
                tied,
                ..
            } => Some((
                *pitch,
                std::iter::once(*written)
                    .chain(tied.iter().copied())
                    .collect(),
            )),
            EventKind::Rest { .. } | EventKind::Chord { .. } | EventKind::Grace { .. } => None,
        }
    }

    /// Every written piece that takes time in the bar, first to last: none for a grace note or a
    /// full-bar rest.
    pub fn pieces(&self) -> Vec<Duration> {
        match self {
            EventKind::Note { written, tied, .. } => std::iter::once(*written)
                .chain(tied.iter().copied())
                .collect(),
            EventKind::Chord { written, .. } => vec![*written],
            EventKind::Rest { written, .. } => written.iter().copied().collect(),
            EventKind::Grace { .. } => Vec::new(),
        }
    }

    /// The length, the style and the written length (for a normal rest), when the event is a rest.
    pub fn as_rest(&self) -> Option<(Time, RestStyle, Option<Duration>)> {
        match self {
            EventKind::Rest {
                length,
                written,
                style,
                ..
            } => Some((*length, *style, *written)),
            EventKind::Note { .. } | EventKind::Chord { .. } | EventKind::Grace { .. } => None,
        }
    }

    /// The pitch, written length and kind (`long` for an appoggiatura), when the event is a grace note.
    pub fn as_grace(&self) -> Option<(Pitch, Duration, bool)> {
        match self {
            EventKind::Grace {
                pitch,
                written,
                long,
                ..
            } => Some((*pitch, *written, *long)),
            _ => None,
        }
    }

    /// The finger number on a note or grace note. A chord's are on its notes.
    pub fn as_finger(&self) -> Option<Finger> {
        match self {
            EventKind::Note { finger, .. } | EventKind::Grace { finger, .. } => *finger,
            _ => None,
        }
    }

    /// Every finger number on the event.
    fn fingers(&self) -> impl Iterator<Item = Finger> + '_ {
        let chord = self.as_chord().map_or(&[][..], |(notes, _)| notes);
        chord
            .iter()
            .filter_map(|n| n.finger)
            .chain(self.as_finger())
    }

    /// The marks on a note, chord or rest that say how it is played.
    pub fn marks(&self) -> &[Mark] {
        match self {
            EventKind::Note { marks, .. }
            | EventKind::Chord { marks, .. }
            | EventKind::Rest { marks, .. } => marks,
            _ => &[],
        }
    }

    /// The ornament on the event, and the note it decorates: a chord's highest.
    pub fn as_ornament(&self) -> Option<(Ornament, Pitch)> {
        match self {
            EventKind::Note {
                pitch, ornament, ..
            } => ornament.map(|o| (o, *pitch)),
            EventKind::Chord {
                notes, ornament, ..
            } => ornament.zip(notes.last().map(|n| n.pitch)),
            _ => None,
        }
    }

    /// How long the event lasts in the bar, whatever it is. A grace note takes no time (D7).
    pub fn length(&self) -> Time {
        match self {
            EventKind::Note { written, tied, .. } => {
                written.value() + tied.iter().map(|d| d.value()).sum::<Time>()
            }
            EventKind::Chord { written, .. } => written.value(),
            EventKind::Rest { length, .. } => *length,
            EventKind::Grace { .. } => Ratio::from_integer(0),
        }
    }
}

/// A fully spelled pitch. Spelling is meaning: F-sharp and G-flat print differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pitch {
    pub letter: Letter,
    /// -2 (double flat) to 2 (double sharp).
    pub alter: i8,
    /// Scientific pitch notation: C4 is middle C.
    pub octave: i8,
}

impl Pitch {
    /// The MIDI key number. The octave belongs to the letter, so Cb4 is 59 and B#3 is 60.
    pub fn midi(self) -> i32 {
        12 * (self.octave as i32 + 1) + self.letter.semitone() + self.alter as i32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Letter {
    C,
    D,
    E,
    F,
    G,
    A,
    B,
}

impl Letter {
    /// Semitones above C.
    pub fn semitone(self) -> i32 {
        match self {
            Letter::C => 0,
            Letter::D => 2,
            Letter::E => 4,
            Letter::F => 5,
            Letter::G => 7,
            Letter::A => 9,
            Letter::B => 11,
        }
    }

    /// The next letter up, and whether it is in the next octave (B to C).
    pub fn up(self) -> (Letter, bool) {
        match self {
            Letter::C => (Letter::D, false),
            Letter::D => (Letter::E, false),
            Letter::E => (Letter::F, false),
            Letter::F => (Letter::G, false),
            Letter::G => (Letter::A, false),
            Letter::A => (Letter::B, false),
            Letter::B => (Letter::C, true),
        }
    }

    /// The next letter down, and whether it is in the octave below (C to B).
    pub fn down(self) -> (Letter, bool) {
        match self {
            Letter::C => (Letter::B, true),
            Letter::D => (Letter::C, false),
            Letter::E => (Letter::D, false),
            Letter::F => (Letter::E, false),
            Letter::G => (Letter::F, false),
            Letter::A => (Letter::G, false),
            Letter::B => (Letter::A, false),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Letter::C => "C",
            Letter::D => "D",
            Letter::E => "E",
            Letter::F => "F",
            Letter::G => "G",
            Letter::A => "A",
            Letter::B => "B",
        }
    }
}

/// A written note value: base 1, 2, 4 … 64 and up to two dots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Duration {
    pub base: u8,
    #[serde(default)]
    pub dots: u8,
    /// Of the tuplet it is written in (contract 0.12, D1). A grace note has that of its main note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuplet: Option<TupletRatio>,
}

/// `notes` in the time of `time`: 3 and 2 for a triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TupletRatio {
    pub notes: u8,
    pub time: u8,
}

impl TupletRatio {
    /// What a printed length is multiplied by.
    pub fn factor(self) -> Time {
        Ratio::new(self.time.into(), self.notes.into())
    }

    /// Two different numbers from 2 to 64.
    pub fn is_valid(self) -> bool {
        let fits = |n| (2..=64).contains(&n);
        fits(self.notes) && fits(self.time) && self.notes != self.time
    }
}

impl Duration {
    /// A length outside any tuplet.
    pub fn new(base: u8, dots: u8) -> Duration {
        Duration {
            base,
            dots,
            tuplet: None,
        }
    }

    /// How long it sounds, as a fraction of a whole note.
    pub fn value(self) -> Time {
        let factor = self.tuplet.map_or(Ratio::from_integer(1), |t| t.factor());
        self.printed() * factor
    }

    /// The length it is printed with: a dot adds half the previous value.
    pub fn printed(self) -> Time {
        let base = Ratio::new(1, self.base as i64);
        let mut total = base;
        let mut add = base;
        for _ in 0..self.dots {
            add /= 2;
            total += add;
        }
        total
    }
}

/// MIDI channel (0-based) for the n-th part, skipping channel 10, which General MIDI reserves for drums.
/// Shared by both readings so the score's `<midi-channel>` and the MIDI file always agree.
pub fn midi_channel(part_index: usize) -> u8 {
    let c = (part_index % 15) as u8;
    if c >= 9 { c + 1 } else { c }
}

/// A broken invariant: the IR is not a valid piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(pub String);

impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid Core IR: {}", self.0)
    }
}

impl std::error::Error for Invalid {}

impl Piece {
    pub fn from_json(text: &str) -> Result<Piece, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("Core IR always serialises")
    }

    /// Where the last bar ends.
    pub fn length(&self) -> Time {
        let staves = self.parts.iter().flat_map(|p| &p.staves);
        let ends = staves.flat_map(|s| &s.bars).map(|b| b.start + b.length);
        ends.max().unwrap_or(Ratio::from_integer(0))
    }

    /// How fast the piece goes, from its start on. Two stretches may start in one place, `tempo 60
    /// rit { … }`: the later one counts.
    ///
    /// A `rit` slows to two thirds of the tempo it starts at and an `accel` rises to four thirds,
    /// or as much as its words say, unless a `tempo` stands where it ends and lies that way: then it
    /// arrives there.
    pub fn stretches(&self) -> Vec<Stretch> {
        let steady = |from, tempo| Stretch {
            from,
            tempo,
            bend: None,
        };
        let mut out = vec![steady(Time::from_integer(0), self.tempo)];
        let (mut main, mut now) = (self.tempo, self.tempo);
        for (i, change) in self.tempo_changes.iter().enumerate() {
            let (to, words, slower) = match &change.kind {
                TempoKind::Tempo { tempo, .. } => {
                    (main, now) = (*tempo, *tempo);
                    out.push(steady(change.at, now));
                    continue;
                }
                TempoKind::Again { tempo, main: back } => {
                    (main, now) = (*back, *tempo);
                    out.push(steady(change.at, now));
                    continue;
                }
                TempoKind::ATempo => {
                    now = main;
                    out.push(steady(change.at, now));
                    continue;
                }
                TempoKind::Rit { to, words } => (*to, words, true),
                TempoKind::Accel { to, words } => (*to, words, false),
            };
            let mut next = self.tempo_changes[i + 1..].iter().filter(|c| c.at == to);
            let written = match (next.next().map(|c| &c.kind), next.next().map(|c| &c.kind)) {
                // Back to a bar that starts with `a-tempo`.
                (Some(TempoKind::Again { .. }), Some(TempoKind::ATempo)) => None,
                (Some(TempoKind::Tempo { tempo, .. } | TempoKind::Again { tempo, .. }), _) => {
                    Some(*tempo)
                }
                _ => None,
            };
            let by = (words.as_ref().map_or(Amount::Usual, |w| w.amount)).change();
            let one = Time::from_integer(1);
            let usual = now * if slower { one - by } else { one + by };
            let arrives = written
                .filter(|t| if slower { *t < now } else { *t > now })
                .unwrap_or(hundredths(usual).clamp(SLOWEST.into(), FASTEST.into()));
            out.push(Stretch {
                from: change.at,
                tempo: now,
                bend: Some((to, arrives)),
            });
            now = arrives;
            out.push(steady(to, now));
        }
        out
    }

    /// The tempo of what starts at `time`, in quarter notes a minute.
    pub fn tempo_at(&self, time: Time) -> Time {
        self.tempo_where(time, |at| at <= time)
    }

    /// The tempo of what ends at `time`: a new one that starts there does not count yet.
    pub fn tempo_before(&self, time: Time) -> Time {
        self.tempo_where(time, |at| at < time)
    }

    fn tempo_where(&self, time: Time, holds: impl Fn(Time) -> bool) -> Time {
        let stretches = self.stretches();
        let last = stretches.iter().rfind(|s| holds(s.from));
        last.map_or(self.tempo, |s| s.tempo_at(time))
    }

    /// Invariant 19 (contract 0.9, D13): tempo changes are in order, do not overlap, and lie inside
    /// the piece. A `rit` or `accel` is longer than nothing, and may start where the piece or
    /// another change does; no other change is at the start. Every tempo is 4 to 999 quarter notes a
    /// minute.
    fn validate_tempo(&self) -> Result<(), Invalid> {
        let (zero, end) = (Ratio::from_integer(0), self.length());
        // Where the change before ends, and whether a tempo already stands there.
        let (mut before, mut taken) = (zero, true);
        for change in &self.tempo_changes {
            let (to, bends) = match change.kind {
                TempoKind::Rit { to, .. } | TempoKind::Accel { to, .. } => (to, true),
                TempoKind::Tempo { .. } | TempoKind::ATempo | TempoKind::Again { .. } => {
                    (change.at, false)
                }
            };
            let clear = change.at > before || (change.at == before && (bends || !taken));
            let long = !bends || to > change.at;
            if !(clear && long && change.at < end && to <= end) {
                return Err(Invalid(format!(
                    "the tempo change at {} is out of order or outside the piece",
                    fmt_time(change.at)
                )));
            }
            (before, taken) = (to, !bends);
        }
        let later = self.tempo_changes.iter().filter_map(|c| match c.kind {
            TempoKind::Tempo { tempo, .. } => Some(tempo),
            _ => None,
        });
        let in_range = |t: &Time| (SLOWEST.into()..=FASTEST.into()).contains(t);
        match std::iter::once(self.tempo)
            .chain(later)
            .find(|t| !in_range(t))
        {
            Some(t) => Err(Invalid(format!(
                "the tempo {} is out of range",
                fmt_time(t)
            ))),
            None => Ok(()),
        }
    }

    /// Invariant 4, for free bars (contract 0.12, D6): each is as long as the longest voice in it. Where every
    /// staff rests all bar, its length is the time signature's.
    fn validate_free_bars(&self) -> Result<(), Invalid> {
        let staves = || self.parts.iter().flat_map(|p| &p.staves);
        let bars = staves().next().map_or(&[][..], |s| &s.bars);
        for bar in bars.iter().filter(|b| b.free) {
            let mut events = staves().flat_map(|s| &s.voices).flat_map(|v| &v.events);
            let fills = |e: &Event| {
                let whole_rest = matches!(e.kind, EventKind::Rest { written: None, .. });
                !whole_rest && e.at.time < bar.end() && e.at.time + e.kind.length() >= bar.end()
            };
            if bar.length != bar.time.bar_length() && !events.any(fills) {
                return Err(Invalid(format!(
                    "free bar {} is longer than everything in it",
                    bar.number
                )));
            }
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), Invalid> {
        self.validate_tempo()?;
        self.validate_free_bars()?;
        self.validate_repeats()?;
        self.validate_jumps()?;
        self.validate_sections()?;
        self.validate_times()?;
        self.validate_joins()?;
        let mut ids = std::collections::HashSet::new();
        for (p, part) in self.parts.iter().enumerate() {
            if part.staves.is_empty() {
                return Err(Invalid(format!("part {} has no staves", part.id)));
            }
            for staff in &part.staves {
                validate_staff(staff, &mut ids)?;
                let one_hand = staff.dynamics.iter().any(|d| d.one_hand)
                    || staff.hairpins.iter().any(|h| h.one_hand);
                if part.staves.len() == 1 && one_hand {
                    return Err(Invalid(format!(
                        "staff {}: a dynamic or hairpin for one hand is on a part with one staff",
                        staff.id
                    )));
                }
            }
            validate_pedals(part).map_err(|msg| Invalid(format!("part {}: {msg}", part.id)))?;
            // Invariant 17 (contract 0.10, D13): where a hairpin `arrives` is the way it goes, and
            // another dynamic of the staff starts there, or it closes an ending that goes back.
            for (i, staff) in part.staves.iter().enumerate() {
                let wrong = staff.hairpins.iter().any(|h| {
                    h.arrives.is_some_and(|end| {
                        let goes_back = || later_endings(&staff.bars).iter().any(|l| l.0 == h.to);
                        !h.goes(self.heard_from(p, i, h), end)
                            || !staff.dynamics.iter().any(|d| d.at == h.to) && !goes_back()
                    })
                });
                if wrong {
                    return Err(Invalid(format!(
                        "staff {}: a hairpin arrives the wrong way, or with no other dynamic after it",
                        staff.id
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Invariant 22 (contract 0.12, D5): pedals are for a part with two staves, in order, inside the piece,
/// each longer than nothing, and do not overlap. Only the last may have no end.
fn validate_pedals(part: &Part) -> Result<(), String> {
    if part.pedals.is_empty() {
        return Ok(());
    }
    if part.staves.len() < 2 {
        return Err("it has a pedal, but only one staff".into());
    }
    let last = part.staves[0].bars.last();
    let end = last.map_or(Ratio::from_integer(0), |b| b.start + b.length);
    let mut free = Ratio::from_integer(0);
    for (i, pedal) in part.pedals.iter().enumerate() {
        let is_last = i + 1 == part.pedals.len();
        let up = pedal.up.unwrap_or(end);
        if pedal.down < free || up <= pedal.down || up > end || pedal.up.is_none() && !is_last {
            return Err(format!(
                "the pedal pressed at {} is empty, outside the piece, or overlaps another",
                fmt_time(pedal.down)
            ));
        }
        free = up;
    }
    Ok(())
}

fn validate_staff(staff: &Staff, ids: &mut std::collections::HashSet<u32>) -> Result<(), Invalid> {
    let err = |msg: String| Err(Invalid(format!("staff {}: {msg}", staff.id)));
    // Invariant 4: bars are contiguous, numbered from 1, and each bar has its signature's length,
    // unless it is free (contract 0.12, D6). An upbeat is bar 0, and the rest of a bar that a sign cuts has
    // the number of its first part (contract 0.13, D3); `validate_joins` says which may be short.
    let mut expected_start = Ratio::from_integer(0);
    for (i, bar) in staff.bars.iter().enumerate() {
        let before = i.checked_sub(1).map_or(0, |b| staff.bars[b].number);
        let number = before + u32::from(is_zero(&bar.offset));
        if bar.number != number {
            return err(format!("bar {} should be numbered {number}", bar.number));
        }
        if bar.start != expected_start {
            return err(format!(
                "bar {} starts at {}, expected {}",
                bar.number,
                fmt_time(bar.start),
                fmt_time(expected_start)
            ));
        }
        if bar.free && bar.length <= Ratio::from_integer(0) {
            return err(format!("free bar {} is empty", bar.number));
        }
        let whole = bar.time.bar_length();
        let fits = bar.length > zero() && bar.offset >= zero() && bar.filled() <= whole;
        if !bar.free && !fits || bar.free && !is_zero(&bar.offset) {
            return err(format!(
                "bar {} is {} long but its time signature needs {}",
                bar.number,
                fmt_time(bar.length),
                fmt_time(bar.time.bar_length())
            ));
        }
        expected_start += bar.length;
    }
    // Invariant 6: key spans are in bar order, inside the staff, and need at most 7 accidentals.
    let mut previous = 0;
    for span in &staff.keys {
        if span.from_bar <= previous {
            return err(format!(
                "the key from bar {} is out of order; key changes go in increasing bar order",
                span.from_bar
            ));
        }
        if span.from_bar > staff.bars.len() as u32 {
            return err(format!(
                "the key from bar {} starts after the last bar ({})",
                span.from_bar,
                staff.bars.len()
            ));
        }
        previous = span.from_bar;
        if let Some(key) = span.key {
            if !(-1..=1).contains(&key.tonic_alter) {
                return err(format!(
                    "the key from bar {} has tonic alteration {}; it must be -1, 0 or 1",
                    span.from_bar, key.tonic_alter
                ));
            }
            let fifths = key.fifths();
            if fifths.abs() > 7 {
                let (n, sign) = (fifths.abs(), if fifths > 0 { "sharps" } else { "flats" });
                return err(format!(
                    "the key from bar {} needs {n} {sign}; a key signature has at most 7",
                    span.from_bar
                ));
            }
        }
    }
    // Invariant 16 (contract 0.9, D13): dynamics are in order, one at a time, each where an event
    // starts or a hairpin ends.
    if staff.dynamics.windows(2).any(|w| w[0].at >= w[1].at) {
        return err("its dynamics are not in order, one at a time".into());
    }
    for d in &staff.dynamics {
        let mut events = staff.voices.first().into_iter().flat_map(|v| &v.events);
        if !events.any(|e| e.at.time == d.at) && !staff.hairpins.iter().any(|h| h.to == d.at) {
            return err(format!(
                "the dynamic at {} is not where an event starts or a hairpin ends",
                fmt_time(d.at)
            ));
        }
    }
    // Invariant 17 (contract 0.9, D13): hairpins are not empty, inside the staff, in order, and do
    // not overlap.
    let zero = Ratio::from_integer(0);
    let ends = staff.hairpins.iter().map(|h| h.to);
    let mut before = std::iter::once(zero).chain(ends);
    if staff.hairpins.iter().any(|h| {
        let free_from = before.next().unwrap_or(zero);
        h.from < free_from || h.to <= h.from || h.to > expected_start
    }) {
        return err("a hairpin is empty, outside the staff, or overlaps the one before it".into());
    }
    if !(1..=2).contains(&staff.voices.len()) {
        return err(format!(
            "has {} voices; a staff has one or two",
            staff.voices.len()
        ));
    }
    let free_bar_at = |at: Time| {
        let here = |b: &&Bar| b.free && b.start <= at && at < b.end();
        staff.bars.iter().find(here)
    };
    for (n, voice) in staff.voices.iter().enumerate() {
        let mut cursor = Ratio::from_integer(0);
        let mut tied = false;
        for event in &voice.events {
            // Invariant 5: unique ids.
            if !ids.insert(event.id) {
                return err(format!("event id {} is used twice", event.id));
            }
            let supported = |d: Duration| {
                matches!(d.base, 1 | 2 | 4 | 8 | 16 | 32 | 64)
                    && d.dots <= 2
                    && d.tuplet.is_none_or(TupletRatio::is_valid)
            };
            match &event.kind {
                EventKind::Note {
                    pitch,
                    written,
                    tied,
                    ..
                } => {
                    if !(-2..=2).contains(&pitch.alter) {
                        return err(format!("event {} has alteration {}", event.id, pitch.alter));
                    }
                    if !supported(*written) || !tied.iter().all(|d| supported(*d)) {
                        return err(format!("event {} has an unsupported length", event.id));
                    }
                }
                EventKind::Chord {
                    notes,
                    written,
                    name,
                    ..
                } => {
                    // Invariant 9: at least one note, strictly rising by key, one per letter and octave.
                    if notes.is_empty() {
                        return err(format!("chord {} has no notes", event.id));
                    }
                    if !notes
                        .windows(2)
                        .all(|w| w[0].pitch.midi() < w[1].pitch.midi())
                    {
                        return err(format!(
                            "chord {} is not in strictly rising pitch",
                            event.id
                        ));
                    }
                    for (i, a) in notes.iter().enumerate() {
                        if !(-2..=2).contains(&a.pitch.alter) {
                            return err(format!(
                                "event {} has alteration {}",
                                event.id, a.pitch.alter
                            ));
                        }
                        if notes[i + 1..].iter().any(|b| {
                            b.pitch.letter == a.pitch.letter && b.pitch.octave == a.pitch.octave
                        }) {
                            return err(format!(
                                "chord {} has two notes on the same letter and octave",
                                event.id
                            ));
                        }
                    }
                    if !supported(*written) {
                        return err(format!("event {} has an unsupported length", event.id));
                    }
                    // Invariant 11: a name the score can print, on the chord it names.
                    if let Some(n) = name {
                        if !CHORD_QUALITIES.contains(&n.quality.as_str()) {
                            return err(format!(
                                "chord {} is named with the unknown quality `{}`",
                                event.id, n.quality
                            ));
                        }
                        if !n.text.starts_with(&n.quality) {
                            return err(format!(
                                "chord {} prints `{}`, which does not start with its quality `{}`",
                                event.id, n.text, n.quality
                            ));
                        }
                        if let Some(p) = std::iter::once(&n.root)
                            .chain(&n.bass)
                            .find(|p| !(-2..=2).contains(&p.alter))
                        {
                            return err(format!(
                                "chord {} has alteration {} in its name",
                                event.id, p.alter
                            ));
                        }
                    }
                    // A name with a bass says which note is lowest.
                    if let Some(bass) = name.as_ref().and_then(|n| n.bass) {
                        let low = notes[0].pitch;
                        if low.letter != bass.letter || low.alter != bass.alter {
                            return err(format!(
                                "chord {} is named with a bass that is not its lowest note",
                                event.id
                            ));
                        }
                    }
                }
                EventKind::Grace { pitch, written, .. } => {
                    if !(-2..=2).contains(&pitch.alter) {
                        return err(format!("event {} has alteration {}", event.id, pitch.alter));
                    }
                    if !supported(*written) {
                        return err(format!("event {} has an unsupported length", event.id));
                    }
                }
                EventKind::Rest {
                    length,
                    written,
                    style,
                    ..
                } => match (style, *written) {
                    (RestStyle::Normal, Some(w)) if supported(w) && w.value() == *length => {}
                    (RestStyle::Normal, _) => {
                        return err(format!(
                            "rest {} needs a supported written length that equals its length",
                            event.id
                        ));
                    }
                    // Invariant 21: nothing is hidden on a staff with one voice, but in a free bar.
                    (RestStyle::Hidden, _)
                        if staff.voices.len() < 2 && free_bar_at(event.at.time).is_none() =>
                    {
                        return err(format!(
                            "rest {} is hidden, but its staff has no other voice",
                            event.id
                        ));
                    }
                    (RestStyle::Hidden, Some(w)) if supported(w) && w.value() == *length => {}
                    (RestStyle::Hidden, Some(_)) => {
                        return err(format!(
                            "hidden rest {} has a written length that is not its length",
                            event.id
                        ));
                    }
                    (RestStyle::FullBar | RestStyle::Hidden, None)
                        if *length > Ratio::from_integer(0) => {}
                    (RestStyle::FullBar | RestStyle::Hidden, _) => {
                        return err(format!(
                            "full-bar rest {} must have no written length and a length above zero",
                            event.id
                        ));
                    }
                },
            }
            // Invariants 1 and 3: sorted, no overlap, no gaps within a single voice, but at the end of a
            // free bar, over which no tie goes.
            let early =
                free_bar_at(cursor).filter(|b| cursor > b.start && event.at.time == b.end());
            if let Some(bar) = early {
                if tied {
                    return err(format!(
                        "a tie goes on from bar {}, before its end",
                        bar.number
                    ));
                }
                cursor = bar.end();
            }
            tied = match &event.kind {
                EventKind::Note { tie_next, .. } => *tie_next,
                EventKind::Chord { notes, .. } => notes.iter().any(|n| n.tie_next),
                _ => false,
            };
            if event.at.time != cursor {
                return err(format!(
                    "event {} starts at {}, expected {}",
                    event.id,
                    fmt_time(event.at.time),
                    fmt_time(cursor)
                ));
            }
            let end = event.at.time + event.kind.length();
            // Invariants 2 and 8: every written piece lies inside one bar. A rest is one piece;
            // a note's pieces follow each other, so it reaches a later bar only through a tie.
            let mut pieces: Vec<Time> = match &event.kind {
                EventKind::Note { written, tied, .. } => std::iter::once(written.value())
                    .chain(tied.iter().map(|d| d.value()))
                    .collect(),
                EventKind::Chord { written, .. } => vec![written.value()],
                EventKind::Rest { length, .. } => vec![*length],
                // Invariant 12 places a grace note at its main note, which lies in a bar.
                EventKind::Grace { .. } => Vec::new(),
            };
            let mut at = event.at.time;
            for (n, piece) in pieces.drain(..).enumerate() {
                let bar = staff
                    .bars
                    .iter()
                    .find(|b| b.start <= at && at < b.start + b.length);
                match bar {
                    Some(b) if at + piece <= b.start + b.length => {
                        // Invariant 7: a full-bar rest is its bar's only event, and as long as the bar.
                        if let EventKind::Rest {
                            style: RestStyle::FullBar | RestStyle::Hidden,
                            written: None,
                            length,
                            ..
                        } = &event.kind
                            && (at != b.start || *length != b.length)
                        {
                            return err(format!(
                                "full-bar rest {} must fill bar {} exactly",
                                event.id, b.number
                            ));
                        }
                    }
                    _ => {
                        return err(format!(
                            "piece {} of event {} does not fit inside one bar",
                            n + 1,
                            event.id
                        ));
                    }
                }
                at += piece;
            }
            cursor = end;
        }
        // Invariant 10: a tie from a note or chord note goes to the same pitch of the very next
        // event, and no tie is left open at the end.
        let mut wanted: Vec<Pitch> = Vec::new();
        // A trill that ties carry on, and its upper note: no chord on the way may hold that.
        let mut trill: Option<(Pitch, Pitch)> = None;
        // The first event of a later ending comes behind the bar before the first one.
        let mut later = later_endings(&staff.bars).into_iter().peekable();
        let mut trills: Vec<(Time, Option<(Pitch, Pitch)>)> = Vec::new();
        let mut ends = 0;
        for event in &voice.events {
            if let Some((_, body)) = later.next_if(|(start, _)| event.at.time == *start) {
                wanted = voice.tied_over(body);
                let there = trills.iter().rfind(|(from, _)| *from < body);
                trill = there.and_then(|(_, trill)| *trill);
            }
            // Invariant 14 (contract 0.8, D9): fingers are 1 to 5, and a change is to another.
            if event.kind.fingers().any(|f| !f.is_of_a_hand()) {
                return err(format!("event {} has a finger no hand has", event.id));
            }
            validate_ornament(&event.kind, &wanted)
                .map_err(|msg| Invalid(format!("staff {}: event {} {msg}", staff.id, event.id)))?;
            validate_marks(&event.kind, &wanted)
                .map_err(|msg| Invalid(format!("staff {}: event {} {msg}", staff.id, event.id)))?;
            let here: Vec<Pitch> = match &event.kind {
                EventKind::Note { pitch, .. } => vec![*pitch],
                EventKind::Chord { notes, .. } => notes.iter().map(|n| n.pitch).collect(),
                // A tie cannot pass over grace notes (E0321), nor end on one.
                EventKind::Rest { .. } | EventKind::Grace { .. } => Vec::new(),
            };
            trill = match event.kind.as_ornament() {
                Some((
                    Ornament {
                        sign: Sign::Trill,
                        above: Some(above),
                        ..
                    },
                    main,
                )) => Some((main, above)),
                _ => trill.filter(|(main, _)| wanted.contains(main)),
            };
            trills.push((event.at.time, trill));
            if trill.is_some_and(|(_, above)| here.iter().any(|p| p.midi() == above.midi())) {
                return err(format!(
                    "event {} holds the upper note of a trill tied into it",
                    event.id
                ));
            }
            if let Some(missing) = wanted.iter().find(|w| !here.contains(w)) {
                return err(format!(
                    "event {} does not have {}{}{}, which is tied to it",
                    event.id,
                    missing.letter.as_str(),
                    missing.alter,
                    missing.octave
                ));
            }
            let before = std::mem::take(&mut wanted);
            wanted = match &event.kind {
                EventKind::Note {
                    pitch,
                    tie_next: true,
                    ..
                } => vec![*pitch],
                EventKind::Chord { notes, .. } => notes
                    .iter()
                    .filter(|n| n.tie_next)
                    .map(|n| n.pitch)
                    .collect(),
                _ => Vec::new(),
            };
            // Invariant 26 (contract 0.12, D10): the end of a trill comes after an event on which that sounds
            // and which does not tie it on.
            if let Some(end) = voice.trill_ends.get(ends).filter(|t| t.after == event.id) {
                ends += 1;
                let own = event.kind.as_ornament().is_some();
                let here_too = trill.filter(|(main, _)| own || before.contains(main));
                let Some((main, _)) = here_too.filter(|(main, _)| !wanted.contains(main)) else {
                    return err(format!("no trill ends on event {}", event.id));
                };
                let held: Vec<Pitch> = here.iter().copied().filter(|p| *p != main).collect();
                validate_trill_end(end, &held)
                    .map_err(|msg| Invalid(format!("staff {}: {msg}", staff.id)))?;
                if let Some(twice) = end.notes.iter().find(|n| !ids.insert(n.id)) {
                    return err(format!("event id {} is used twice", twice.id));
                }
            }
        }
        if !wanted.is_empty() {
            return err("the last event is tied to nothing".to_string());
        }
        if ends != voice.trill_ends.len() {
            return err("a trill's end is out of order, or after no event".to_string());
        }
        validate_slurs(&slurs_of(staff, n), &voice.events)
            .map_err(|msg| Invalid(format!("staff {}: {msg}", staff.id)))?;
        validate_graces(&voice.events)
            .map_err(|msg| Invalid(format!("staff {}: {msg}", staff.id)))?;
        validate_tuplets(voice, &staff.bars)
            .map_err(|msg| Invalid(format!("staff {}: {msg}", staff.id)))?;
        validate_small(voice).map_err(|msg| Invalid(format!("staff {}: {msg}", staff.id)))?;
        if n == 0 {
            validate_clefs(staff, voice)?;
            validate_words(staff, voice)?;
        }
        validate_octaves(staff, voice, n == 0)?;
        // Invariant 3: the bars are filled exactly, by each voice.
        if let Some(last) = free_bar_at(cursor).filter(|b| cursor > b.start) {
            cursor = last.end();
        }
        if cursor != expected_start {
            return err(format!(
                "events end at {}, bars end at {}",
                fmt_time(cursor),
                fmt_time(expected_start)
            ));
        }
    }
    Ok(())
}

/// The slurs of voice `n` of a staff, in order: each belongs to the voice it starts in. One that starts
/// nowhere is left to the first voice, where it is reported.
fn slurs_of(staff: &Staff, n: usize) -> Vec<Slur> {
    let starts_in = |s: &Slur, v: &Voice| v.events.iter().any(|e| e.id == s.first);
    let owner = |s: &Slur| {
        staff
            .voices
            .iter()
            .position(|v| starts_in(s, v))
            .unwrap_or(0)
    };
    staff
        .slurs
        .iter()
        .filter(|s| owner(s) == n)
        .copied()
        .collect()
}

/// Invariant 20 (contract 0.12, D1): tuplets are in order, do not overlap, and each lies in one bar.
/// The written pieces inside one fill it and have its ratio; every other piece has none.
fn validate_tuplets(voice: &Voice, bars: &[Bar]) -> Result<(), String> {
    let mut free_from = Ratio::from_integer(0);
    for t in &voice.tuplets {
        let in_a_bar = bars
            .iter()
            .any(|b| b.start <= t.from && t.to <= b.start + b.length);
        if t.from < free_from || t.to <= t.from || !in_a_bar {
            return Err(format!(
                "the tuplet at {} is empty, out of order or not inside one bar",
                fmt_time(t.from)
            ));
        }
        free_from = t.to;
    }
    let zero = Ratio::from_integer(0);
    let mut filled = vec![zero; voice.tuplets.len()];
    for event in &voice.events {
        let mut at = event.at.time;
        for piece in event.kind.pieces() {
            let end = at + piece.value();
            let group = voice.tuplets.iter().position(|t| t.from <= at && at < t.to);
            let ratio = group.map(|g| voice.tuplets[g].ratio);
            if piece.tuplet != ratio || group.is_some_and(|g| end > voice.tuplets[g].to) {
                return Err(format!("event {} does not fit its tuplet", event.id));
            }
            if let Some(g) = group {
                filled[g] += end - at;
            }
            at = end;
        }
    }
    let mut both = voice.tuplets.iter().zip(filled);
    match both.find(|(t, filled)| t.to - t.from != *filled) {
        Some((t, _)) => Err(format!("the tuplet at {} is not filled", fmt_time(t.from))),
        None => Ok(()),
    }
}

/// Invariant 25 (contract 0.12, D9): clefs are in order, one at a place, each where a note or rest of the
/// staff's first voice starts. Only a treble or a bass clef may come, and none for the guitar.
fn validate_clefs(staff: &Staff, voice: &Voice) -> Result<(), Invalid> {
    let edges = voice.written_edges();
    let mut last = None;
    for c in &staff.clefs {
        let guitar = [c.clef, staff.clef].contains(&Clef::TrebleOctaveDown);
        if guitar || last >= Some(c.at) || !edges.iter().any(|e| e.0 == c.at) {
            return Err(Invalid(format!(
                "staff {}: the clef at {} is out of order, not at a note, or for a guitar",
                staff.id,
                fmt_time(c.at)
            )));
        }
        last = Some(c.at);
    }
    Ok(())
}

/// Invariant 31 (contract 0.13, D7): words for the player are in order, one text at a place, each where a
/// written note or rest of the staff's first voice starts, and say something.
fn validate_words(staff: &Staff, voice: &Voice) -> Result<(), Invalid> {
    let edges = voice.written_edges();
    let mut last = None;
    for w in &staff.words {
        let stands = edges.iter().any(|e| e.0 == w.at);
        if last >= Some(w.at) || !stands || w.text.trim().is_empty() {
            return Err(Invalid(format!(
                "staff {}: the words at {} are out of order, empty or not at a note",
                staff.id,
                fmt_time(w.at)
            )));
        }
        last = Some(w.at);
    }
    Ok(())
}

/// Invariant 24 (contract 0.12, D8): lines for an octave are in order, not empty and do not overlap. Each
/// starts where a written note or rest of the first voice starts, ends where one ends, and cuts no tie.
/// Meanwhile the other voice is hidden.
fn validate_octaves(staff: &Staff, voice: &Voice, first: bool) -> Result<(), Invalid> {
    let err = |at: Time, what: &str| {
        let at = fmt_time(at);
        Err(Invalid(format!(
            "staff {}: the 8va at {at} {what}",
            staff.id
        )))
    };
    let edges = voice.written_edges();
    let mut free_from = Ratio::from_integer(0);
    for l in staff.octaves.iter().filter(|_| first) {
        let fits = edges.iter().any(|e| e.0 == l.from) && edges.iter().any(|e| e.1 == l.to);
        if l.from < free_from || l.to <= l.from || !fits {
            return err(l.from, "is empty, out of order or cuts a note");
        }
        free_from = l.to;
    }
    for l in staff.joined_octaves() {
        if first && (voice.is_tied_at(l.from) || voice.is_tied_at(l.to)) {
            return err(l.from, "starts or ends inside a tie");
        }
        let meets = |e: &Event| {
            let hidden = matches!(
                e.kind,
                EventKind::Rest {
                    style: RestStyle::Hidden,
                    ..
                }
            );
            !hidden && e.at.time < l.to && e.at.time + e.kind.length() > l.from
        };
        if !first && voice.events.iter().any(meets) {
            return err(l.from, "is over two voices");
        }
    }
    Ok(())
}

/// Invariant 23 (contract 0.12, D7): small passages are in order, not empty and do not overlap. Each starts
/// where a written note or rest starts and ends where one ends.
fn validate_small(voice: &Voice) -> Result<(), String> {
    let edges = voice.written_edges();
    let mut free_from = Ratio::from_integer(0);
    for p in &voice.small {
        let fits = edges.iter().any(|e| e.0 == p.from) && edges.iter().any(|e| e.1 == p.to);
        if p.from < free_from || p.to <= p.from || !fits {
            return Err(format!(
                "the small passage at {} is empty, out of order or cuts a note",
                fmt_time(p.from)
            ));
        }
        free_from = p.to;
    }
    Ok(())
}

/// Invariant 18 (contract 0.9, D13): a slur's events are two different notes or chords in order on
/// its staff, and slurs do not overlap.
fn validate_slurs(slurs: &[Slur], events: &[Event]) -> Result<(), String> {
    let place = |id: u32| {
        let played = |e: &Event| matches!(e.kind, EventKind::Note { .. } | EventKind::Chord { .. });
        events
            .iter()
            .position(|e| e.id == id && played(e))
            .ok_or(format!("a slur names {id}, which is not a note or chord"))
    };
    let mut free_from = 0;
    for slur in slurs {
        let (first, last) = (place(slur.first)?, place(slur.last)?);
        if first >= last || first < free_from {
            return Err(format!(
                "the slur from event {} to {} is backwards, on one note, or overlaps the one before it",
                slur.first, slur.last
            ));
        }
        free_from = last + 1;
    }
    Ok(())
}

/// Invariant 15 (contract 0.9, D13): each mark is at most once on an event, with at most one of
/// staccato, staccatissimo, tenuto and portato, and one of accent and marcato (0.13); a mark of the start is on a note that is struck, not one held by
/// a tie from before (`tied_in`), and a mark of the end on one that no tie goes on from. A rest has
/// only a fermata.
fn validate_marks(kind: &EventKind, tied_in: &[Pitch]) -> Result<(), String> {
    let marks = kind.marks();
    if marks
        .iter()
        .enumerate()
        .any(|(i, m)| marks[..i].contains(m))
    {
        return Err("has the same mark twice".into());
    }
    if marks.iter().filter(|m| m.is_touch()).count() > 1 {
        return Err("has two of staccato, staccatissimo, tenuto and portato".into());
    }
    if marks.iter().filter(|m| m.is_accent()).count() > 1 {
        return Err("has both an accent and a marcato".into());
    }
    // Invariant 15 (contract 0.14, D1): what is rolled is a chord, and has no ornament.
    if marks.contains(&Mark::Arpeggio)
        && (kind.as_ornament().is_some()
            || kind.as_chord().is_none_or(|(notes, _)| notes.len() < 2))
    {
        return Err("is rolled but is no chord, or has an ornament as well".into());
    }
    let (held, tied_on) = match kind {
        EventKind::Note {
            pitch, tie_next, ..
        } => (tied_in.contains(pitch), *tie_next),
        EventKind::Chord { notes, .. } => (
            notes.iter().all(|n| tied_in.contains(&n.pitch)),
            notes.iter().any(|n| n.tie_next),
        ),
        EventKind::Rest { .. } if marks.iter().any(|m| *m != Mark::Fermata) => {
            return Err("is a rest with a mark other than a fermata".into());
        }
        _ => return Ok(()),
    };
    if held && marks.iter().any(|m| !m.at_end()) {
        return Err("has a mark of the start on a note held by a tie".into());
    }
    if tied_on && marks.iter().any(|m| m.at_end()) {
        return Err("has a mark of the end on a note that is tied on".into());
    }
    Ok(())
}

/// Invariant 13 (contract 0.8, D9): an ornament has exactly the neighbours its sign needs, each on
/// the next letter and at least a semitone away on the right side; none is a note of its own
/// chord; and the note it decorates is struck, not held by a tie from before (`tied_in`). That no
/// chord a trill is tied into holds its upper note is checked where the ties are followed.
fn validate_ornament(kind: &EventKind, tied_in: &[Pitch]) -> Result<(), String> {
    let Some((ornament, main)) = kind.as_ornament() else {
        return Ok(());
    };
    if tied_in.contains(&main) {
        return Err("has an ornament on a note held by a tie".into());
    }
    let step = |up: bool| {
        let (letter, wraps) = if up {
            main.letter.up()
        } else {
            main.letter.down()
        };
        let octave = main.octave
            + if !wraps {
                0
            } else if up {
                1
            } else {
                -1
            };
        (letter, octave)
    };
    let (above, below) = ornament.sign.neighbours();
    for (needed, neighbour, up) in [
        (above, ornament.above, true),
        (below, ornament.below, false),
    ] {
        if needed != neighbour.is_some() {
            return Err("has an ornament with the wrong neighbour notes".into());
        }
        let signed = if up {
            ornament.above_signed
        } else {
            ornament.below_signed
        };
        if signed && !needed {
            return Err("has an accidental for a note its ornament does not play".into());
        }
        let Some(n) = neighbour else { continue };
        let right_side = if up {
            n.midi() > main.midi()
        } else {
            n.midi() < main.midi()
        };
        if (n.letter, n.octave) != step(up)
            || !right_side
            || !(-2..=2).contains(&n.alter)
            || !(0..=127).contains(&n.midi())
        {
            return Err("has an ornament whose neighbour is not the next note".into());
        }
        if let Some((notes, _)) = kind.as_chord()
            && notes.iter().any(|c| c.pitch.midi() == n.midi())
        {
            return Err("has an ornament whose neighbour is already in the chord".into());
        }
    }
    Ok(())
}

/// The notes of invariant 26: one to four, each a note that exists, has a finger a hand has, and is not `held`
/// in the chord of the trill.
fn validate_trill_end(end: &TrillEnd, held: &[Pitch]) -> Result<(), String> {
    if !(1..=4).contains(&end.notes.len()) {
        return Err(format!(
            "the trill on event {} ends with {} notes",
            end.after,
            end.notes.len()
        ));
    }
    for n in &end.notes {
        if !(-2..=2).contains(&n.pitch.alter) || !(0..=127).contains(&n.pitch.midi()) {
            return Err(format!("note {} is no note", n.id));
        }
        if n.finger.is_some_and(|f| !f.is_of_a_hand()) {
            return Err(format!("event {} has a finger no hand has", n.id));
        }
        if held.iter().any(|p| p.midi() == n.pitch.midi()) {
            return Err(format!("note {} is held in the chord of its trill", n.id));
        }
    }
    Ok(())
}

/// Invariant 12 (contract 0.7, D7): every grace note is followed directly by the grace notes of
/// the same time with orders up to -1, then by one note or chord of order 0 at that time; every
/// other event has order 0; an appoggiatura stands alone (order -1, no grace note before it).
fn validate_graces(events: &[Event]) -> Result<(), String> {
    for (i, event) in events.iter().enumerate() {
        let order = event.at.order;
        match &event.kind {
            EventKind::Grace { long, .. } => {
                if order >= 0 {
                    return Err(format!(
                        "grace note {} has order {order}; it must be below zero",
                        event.id
                    ));
                }
                let next = events.get(i + 1).ok_or_else(|| {
                    format!(
                        "grace note {} is the last event; a note must follow it",
                        event.id
                    )
                })?;
                let follows = next.at.time == event.at.time && next.at.order == order + 1;
                let main_ok = order + 1 < 0
                    || matches!(next.kind, EventKind::Note { .. } | EventKind::Chord { .. });
                if !follows || !main_ok {
                    return Err(format!(
                        "grace note {} is not followed by the next grace note or by its note",
                        event.id
                    ));
                }
                if *long && order != -1 {
                    return Err(format!(
                        "appoggiatura {} must stand alone at order -1",
                        event.id
                    ));
                }
            }
            _ if order != 0 => {
                return Err(format!(
                    "event {} has order {order}; only grace notes go below zero",
                    event.id
                ));
            }
            _ => {}
        }
        // A grace note's group starts where the event before it is not of the same time and order.
        if let (EventKind::Grace { long: true, .. }, Some(before)) =
            (&event.kind, i.checked_sub(1).map(|j| &events[j]))
            && matches!(before.kind, EventKind::Grace { .. })
            && before.at.time == event.at.time
        {
            return Err(format!("appoggiatura {} must stand alone", event.id));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_values() {
        assert_eq!(Duration::new(4, 0).value(), Ratio::new(1, 4));
        assert_eq!(Duration::new(4, 1).value(), Ratio::new(3, 8));
        assert_eq!(Duration::new(4, 2).value(), Ratio::new(7, 16));
        assert_eq!(Duration::new(64, 2).value(), Ratio::new(7, 256));
    }

    #[test]
    fn midi_numbers() {
        let p = |letter, alter, octave| {
            Pitch {
                letter,
                alter,
                octave,
            }
            .midi()
        };
        assert_eq!(p(Letter::C, 0, 4), 60);
        assert_eq!(p(Letter::F, 1, 4), 66);
        assert_eq!(p(Letter::B, -1, 3), 58);
        assert_eq!(p(Letter::C, -1, 4), 59);
        assert_eq!(p(Letter::B, 1, 3), 60);
        assert_eq!(p(Letter::G, 0, 9), 127);
    }

    /// A piece with a whole note in each bar, C D E …, and the repeat signs given for each bar.
    fn whole_notes(signs: &[(bool, bool)]) -> Piece {
        let note = |n: usize| EventKind::Note {
            pitch: Pitch {
                letter: [Letter::C, Letter::D, Letter::E, Letter::F][n % 4],
                alter: 0,
                octave: 4,
            },
            tied: Vec::new(),
            written: Duration::new(1, 0),
            tie_next: false,
            finger: None,
            ornament: None,
            marks: Vec::new(),
        };
        let mut piece = one_bar((0..signs.len()).map(note).collect());
        let staff = &mut piece.parts[0].staves[0];
        staff.bars = (signs.iter().enumerate())
            .map(|(n, &(repeat_start, repeat_end))| Bar {
                number: n as u32 + 1,
                start: Ratio::from_integer(n as i64),
                repeat_start,
                repeat_end,
                times: None,
                ..staff.bars[0].clone()
            })
            .collect();
        piece
    }

    #[test]
    fn repeats_are_played_twice() {
        let order = |signs: &[(bool, bool)]| -> Vec<(usize, u32)> {
            let played = whole_notes(signs).play_order();
            played.iter().map(|p| (p.bar + 1, p.pass)).collect()
        };
        let (none, start, end, both) = ((false, false), (true, false), (false, true), (true, true));
        assert_eq!(order(&[none, none]), [(1, 1), (2, 1)]);
        assert_eq!(order(&[both, none]), [(1, 1), (1, 2), (2, 1)]);
        // With no `|:`, from the beginning.
        assert_eq!(order(&[none, end]), [(1, 1), (2, 1), (1, 2), (2, 2)]);
        let two = [(1, 1), (2, 1), (1, 2), (2, 2), (3, 1), (3, 2)];
        assert_eq!(order(&[start, end, both]), two);
    }

    /// The same with the ending each bar is in, 0 for none; every ending is one bar.
    fn with_endings(signs: &[(bool, bool)], endings: &[u32]) -> Piece {
        let mut piece = whole_notes(signs);
        let bars = &mut piece.parts[0].staves[0].bars;
        for (bar, ending) in bars.iter_mut().zip(endings) {
            bar.ending = Some(*ending).filter(|k| *k > 0);
        }
        piece
    }

    #[test]
    fn a_section_is_played_once_for_each_ending() {
        let order = |signs: &[(bool, bool)], endings: &[u32]| -> Vec<(usize, u32)> {
            let piece = with_endings(signs, endings);
            assert_eq!(piece.validate(), Ok(()));
            let written_out = piece.unfold().into_owned();
            assert_eq!(written_out.validate(), Ok(()));
            let bars = &written_out.parts[0].staves[0].bars;
            assert!(bars.iter().all(|b| b.ending.is_none() && !b.repeat_end));
            let played = piece.play_order();
            assert_eq!(bars.len(), played.len());
            played.iter().map(|p| (p.bar + 1, p.pass)).collect()
        };
        let (none, start, end) = ((false, false), (true, false), (false, true));
        let two = [(1, 1), (2, 1), (1, 2), (3, 1)];
        assert_eq!(order(&[start, end, none], &[0, 1, 2]), two);
        // With no `|:`, from the beginning.
        assert_eq!(order(&[none, end, none], &[0, 1, 2]), two);
        let three = [(1, 1), (2, 1), (1, 2), (3, 1), (1, 3), (4, 1)];
        assert_eq!(order(&[start, end, end, none], &[0, 1, 2, 3]), three);
    }

    /// Invariant 28.
    #[test]
    fn endings_that_do_not_fit_are_refused() {
        let why = |signs: &[(bool, bool)], endings: &[u32]| {
            let piece = with_endings(signs, endings);
            piece.validate().unwrap_err().0
        };
        let (none, start, end, both) = ((false, false), (true, false), (false, true), (true, true));
        let at = |bar: u32| format!("the ending at bar {bar} does not fit");
        // No bar before it, no other one, one that does not go back, the last that does, and a gap.
        assert_eq!(why(&[end, none], &[1, 2]), at(1));
        assert_eq!(why(&[start, end, none], &[0, 1, 0]), at(2));
        assert_eq!(why(&[start, none, end], &[0, 1, 2]), at(2));
        assert_eq!(why(&[start, end, end], &[0, 1, 2]), at(3));
        assert_eq!(why(&[start, end, none], &[0, 1, 3]), at(2));
        assert_eq!(why(&[start, end, none], &[0, 2, 3]), at(2));
        assert_eq!(why(&[none, both, none], &[0, 1, 2]), at(2));
    }

    #[test]
    fn a_piece_written_out_has_no_repeats() {
        let piece = whole_notes(&[(true, true), (false, false)]);
        let written_out = piece.unfold().into_owned();
        assert_eq!(written_out.validate(), Ok(()));
        let staff = &written_out.parts[0].staves[0];
        assert_eq!(staff.bars.len(), 3);
        let events = staff.voices[0].events.iter();
        let letters: Vec<Letter> = events
            .filter_map(|e| e.kind.as_note().map(|(p, _)| p.letter))
            .collect();
        assert_eq!(letters, [Letter::C, Letter::C, Letter::D]);
        assert!(!written_out.play_order().iter().any(|p| p.pass > 1));
    }

    /// Whole notes with a word at the end of some bars, and what starts at others, by their places from 1.
    fn with_jumps(
        signs: &[(bool, bool)],
        jumps: &[(usize, Jump)],
        places: &[(usize, char)],
    ) -> Piece {
        let mut piece = whole_notes(signs);
        let bars = &mut piece.parts[0].staves[0].bars;
        for (n, jump) in jumps {
            bars[n - 1].jump = Some(*jump);
        }
        for (n, what) in places {
            match what {
                's' => bars[n - 1].segno = true,
                _ => bars[n - 1].coda = true,
            }
        }
        piece
    }

    #[test]
    fn jumps_are_played_after_the_repeats() {
        let order = |piece: Piece| -> Vec<(usize, u32)> {
            assert_eq!(piece.validate(), Ok(()));
            let written_out = piece.unfold().into_owned();
            assert_eq!(written_out.validate(), Ok(()));
            let played = piece.play_order();
            let bars = &written_out.parts[0].staves[0].bars;
            assert_eq!(bars.len(), played.len());
            assert!(bars.iter().all(|b| b.jump.is_none() && !b.segno && !b.coda));
            played.iter().map(|p| (p.bar + 1, p.pass)).collect()
        };
        let (none, both) = ((false, false), (true, true));
        let fine = with_jumps(&[none; 3], &[(1, Jump::Fine), (3, Jump::DcAlFine)], &[]);
        assert_eq!(order(fine), [(1, 1), (2, 1), (3, 1), (1, 2)]);
        let segno = with_jumps(&[none; 3], &[(3, Jump::Ds)], &[(2, 's')]);
        assert_eq!(order(segno), [(1, 1), (2, 1), (3, 1), (2, 2), (3, 2)]);
        let coda = [(1, Jump::ToCoda), (2, Jump::DcAlCoda)];
        let coda = with_jumps(&[none, none, both], &coda, &[(3, 'c')]);
        // The coda was not played before, so its repeat is taken.
        assert_eq!(order(coda), [(1, 1), (2, 1), (1, 2), (3, 1), (3, 2)]);
        // The jump waits for the second time; then no repeat is taken.
        let all = with_jumps(&[both; 2], &[(1, Jump::Fine), (2, Jump::DcAlFine)], &[]);
        assert_eq!(order(all), [(1, 1), (1, 2), (2, 1), (2, 2), (1, 3)]);
        // A plain *D.C.* goes on behind itself.
        let plain = with_jumps(&[none; 2], &[(1, Jump::Dc)], &[]);
        assert_eq!(order(plain), [(1, 1), (1, 2), (2, 1)]);
    }

    /// Invariant 30.
    #[test]
    fn jumps_that_do_not_fit_are_refused() {
        use Jump::*;
        let (none, start, end) = ((false, false), (true, false), (false, true));
        let why = |signs: &[(bool, bool)], jumps: &[(usize, Jump)], places: &[(usize, char)]| {
            with_jumps(signs, jumps, places).validate().unwrap_err().0
        };
        let three = [none; 3];
        assert_eq!(
            why(&three, &[(1, Dc), (2, Dc)], &[]),
            "a jump is there twice"
        );
        let nothing = "nothing goes back to a segno, a coda or a Fine";
        assert_eq!(why(&three, &[(1, Fine)], &[]), nothing);
        let missing = "a jump does not have what it goes to";
        assert_eq!(why(&three, &[(3, DcAlFine)], &[]), missing);
        assert_eq!(why(&three, &[(3, Ds)], &[]), missing);
        assert_eq!(why(&three, &[(2, Ds)], &[(3, 's')]), missing);
        assert_eq!(why(&three, &[(2, DcAlCoda)], &[(3, 'c')]), missing);
        let inside = "a jump goes back from inside a section";
        assert_eq!(why(&[start, none, end], &[(2, Dc)], &[]), inside);
        let lost = "the music does not come to its Fine or To Coda";
        assert_eq!(why(&three, &[(1, Fine), (3, DsAlFine)], &[(2, 's')]), lost);
        let behind = "the coda is not right behind the jump";
        let coda = [(1, ToCoda), (2, DcAlCoda)];
        assert_eq!(why(&[none; 4], &coda, &[(4, 'c')]), behind);
        assert_eq!(
            why(&three, &[(1, Fine), (2, DcAlFine)], &[]),
            "a bar is never played"
        );
    }

    /// Invariant 27.
    #[test]
    fn repeats_that_do_not_fit_are_refused() {
        let why = |signs: &[(bool, bool)]| whole_notes(signs).validate().unwrap_err().0;
        let (none, start, end) = ((false, false), (true, false), (false, true));
        assert_eq!(why(&[start, none]), "the last repeat has no end");
        assert_eq!(
            why(&[start, start, end]),
            "the repeat at bar 2 is inside another"
        );
        assert_eq!(why(&[end, end]), "the repeat that ends bar 2 has no start");
        let mut piece = whole_notes(&[none, end, none]);
        piece.parts[0].staves[0].hairpins.push(Hairpin {
            from: Ratio::from_integer(1),
            to: Ratio::from_integer(3),
            kind: HairpinKind::Cresc,
            one_hand: false,
            arrives: None,
        });
        assert_eq!(
            piece.validate().unwrap_err().0,
            "something goes over the repeat at 2"
        );
    }

    /// Bars of whole notes in 4/4, cut to the given quarters: how far in each starts, and how long it is.
    fn cut(signs: &[(bool, bool)], quarters: &[(i64, i64)]) -> Piece {
        let mut piece = whole_notes(signs);
        let staff = &mut piece.parts[0].staves[0];
        let (mut now, mut number) = (Ratio::from_integer(0), 0);
        let events = staff.voices[0].events.iter_mut();
        for ((bar, event), &(offset, length)) in staff.bars.iter_mut().zip(events).zip(quarters) {
            number += u32::from(offset == 0);
            (bar.number, bar.start, event.at.time) = (number, now, now);
            (bar.offset, bar.length) = (Ratio::new(offset, 4), Ratio::new(length, 4));
            if let EventKind::Note { written, .. } = &mut event.kind {
                *written = match length {
                    3 => Duration::new(2, 1),
                    _ => Duration::new(4 / length as u8, 0),
                };
            }
            now += bar.length;
        }
        piece
    }

    /// Invariant 29.
    #[test]
    fn bars_that_meet_fill_their_time_signature() {
        let (none, start, end) = ((false, false), (true, false), (false, true));
        let sound = |signs: &[(bool, bool)], quarters: &[(i64, i64)]| -> Vec<(u32, i64)> {
            let piece = cut(signs, quarters);
            assert_eq!(piece.validate(), Ok(()));
            let written_out = piece.unfold().into_owned();
            assert_eq!(written_out.validate(), Ok(()));
            let bars = written_out.parts[0].staves[0].bars.iter();
            let quarters = |b: &Bar| (b.length * Ratio::from_integer(4)).to_integer();
            bars.map(|b| (b.number, quarters(b))).collect()
        };
        // An upbeat, and a last bar that is short by it or full.
        let upbeat = [(3, 1), (0, 4), (0, 3)];
        assert_eq!(sound(&[none; 3], &upbeat), [(0, 1), (1, 4), (2, 3)]);
        let full = [(3, 1), (0, 4), (0, 4)];
        assert_eq!(sound(&[none; 3], &full), [(0, 1), (1, 4), (2, 4)]);
        // The end and the upbeat it goes back to are one bar.
        let twice = [(0, 1), (1, 4), (2, 4), (3, 4), (4, 3)];
        assert_eq!(sound(&[none, none, end], &upbeat), twice);
        // A sign inside bar 2.
        let inside = [(3, 1), (0, 4), (0, 3), (3, 1), (0, 3)];
        let heard = [(0, 1), (1, 4), (2, 4), (3, 4), (4, 4), (5, 4), (6, 3)];
        assert_eq!(sound(&[none, none, end, start, end], &inside), heard);

        let why = |signs: &[(bool, bool)], quarters: &[(i64, i64)]| {
            cut(signs, quarters).validate().unwrap_err().0
        };
        let of =
            |a: &str, b: &str| format!("{a} and {b} do not fill their time signature together");
        assert_eq!(
            why(&[none; 3], &[(3, 1), (0, 4), (0, 2)]),
            of("bar 2", "the end")
        );
        assert_eq!(why(&[none; 2], &[(0, 3), (0, 4)]), of("bar 1", "bar 2"));
        assert_eq!(why(&[none, none, end], &full), of("bar 2", "bar 0"));
        let short = [(3, 1), (0, 4), (0, 2), (3, 1), (0, 3)];
        assert_eq!(
            why(&[none, none, end, start, end], &short),
            of("bar 2", "bar 0")
        );
    }

    #[test]
    fn a_whole_bar_has_no_offset_in_json() {
        let json = serde_json::to_string(&cut(&[(false, false); 2], &[(3, 1), (0, 4)])).unwrap();
        assert_eq!(json.matches("\"offset\"").count(), 1);
    }

    #[test]
    fn time_round_trip() {
        for text in ["0", "1", "3/4", "15/16"] {
            assert_eq!(fmt_time(parse_time(text).unwrap()), text);
        }
        assert_eq!(parse_time("1/0"), None);
    }

    /// A one-staff, one-bar piece in 4/4 holding the given events.
    fn one_bar(events: Vec<EventKind>) -> Piece {
        let time = TimeSig { beats: 4, unit: 4 };
        let mut at = Ratio::from_integer(0);
        let events = events
            .into_iter()
            .enumerate()
            .map(|(i, kind)| {
                let event = Event {
                    id: i as u32 + 1,
                    at: Position { time: at, order: 0 },
                    kind: kind.clone(),
                    src: None,
                };
                at += kind.length();
                event
            })
            .collect();
        Piece {
            title: None,
            tempo: Ratio::from_integer(120),
            tempo_mark: None,
            tempo_changes: Vec::new(),
            ornaments: OrnamentStyle::Baroque,
            final_rit: false,
            style: None,
            parts: vec![Part {
                pedals: Vec::new(),
                id: "melody".into(),
                instrument: Instrument {
                    name: "Melody".into(),
                    midi_program: 1,
                },
                staves: vec![Staff {
                    id: "melody".into(),
                    clef: Clef::Treble,
                    bars: vec![Bar {
                        number: 1,
                        start: Ratio::from_integer(0),
                        length: time.bar_length(),
                        time,
                        offset: zero(),
                        free: false,
                        repeat_start: false,
                        ending: None,
                        repeat_end: false,
                        times: None,
                        section: None,
                        segno: false,
                        coda: false,
                        jump: None,
                    }],
                    keys: Vec::new(),
                    dynamics: Vec::new(),
                    hairpins: Vec::new(),
                    words: Vec::new(),
                    slurs: Vec::new(),
                    clefs: Vec::new(),
                    octaves: Vec::new(),
                    voices: vec![Voice {
                        events,
                        tuplets: Vec::new(),
                        small: Vec::new(),
                        trill_ends: Vec::new(),
                    }],
                }],
            }],
        }
    }

    fn quarter_rest() -> EventKind {
        EventKind::Rest {
            length: Ratio::new(1, 4),
            written: Some(Duration::new(4, 0)),
            style: RestStyle::Normal,
            marks: Vec::new(),
        }
    }

    fn full_bar(length: Ratio<i64>) -> EventKind {
        EventKind::Rest {
            length,
            written: None,
            style: RestStyle::FullBar,
            marks: Vec::new(),
        }
    }

    #[test]
    fn rests_count_toward_the_bar() {
        let note = EventKind::Note {
            pitch: Pitch {
                letter: Letter::C,
                alter: 0,
                octave: 4,
            },
            written: Duration::new(4, 0),
            tied: Vec::new(),
            tie_next: false,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        };
        let notes = vec![note.clone(), quarter_rest(), note.clone(), note.clone()];
        assert!(one_bar(notes).validate().is_ok());
        // A rest where a quarter is missing leaves the bar short.
        let short = vec![note.clone(), quarter_rest(), note];
        assert!(one_bar(short).validate().is_err());
    }

    #[test]
    fn a_full_bar_rest_fills_its_bar() {
        assert!(
            one_bar(vec![full_bar(Ratio::from_integer(1))])
                .validate()
                .is_ok()
        );
        // Too short (and so the bar is not filled), and not alone in its bar.
        assert!(
            one_bar(vec![full_bar(Ratio::new(3, 4))])
                .validate()
                .is_err()
        );
        let with_company = vec![quarter_rest(), full_bar(Ratio::from_integer(1))];
        assert!(one_bar(with_company).validate().is_err());
    }

    #[test]
    fn a_rest_needs_a_matching_written_length() {
        let wrong = EventKind::Rest {
            length: Ratio::new(1, 2),
            written: Some(Duration::new(4, 0)),
            style: RestStyle::Normal,
            marks: Vec::new(),
        };
        assert!(
            one_bar(vec![wrong, quarter_rest(), quarter_rest()])
                .validate()
                .is_err()
        );
        let none = EventKind::Rest {
            length: Ratio::from_integer(1),
            written: None,
            style: RestStyle::Normal,
            marks: Vec::new(),
        };
        assert!(one_bar(vec![none]).validate().is_err());
    }

    #[test]
    fn a_rest_survives_json() {
        let piece = one_bar(vec![full_bar(Ratio::from_integer(1))]);
        let again = Piece::from_json(&piece.to_json()).unwrap();
        assert_eq!(piece, again);
    }

    #[test]
    fn a_tied_note_counts_all_its_pieces() {
        let c4 = Pitch {
            letter: Letter::C,
            alter: 0,
            octave: 4,
        };
        let quarter = Duration::new(4, 0);
        // One note of a half and a quarter, then a quarter: a full 4/4 bar.
        let tied = EventKind::Note {
            pitch: c4,
            written: Duration::new(2, 0),
            tied: vec![quarter],
            tie_next: false,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        };
        assert_eq!(tied.length(), Ratio::new(3, 4));
        let single = EventKind::Note {
            pitch: c4,
            written: quarter,
            tied: Vec::new(),
            tie_next: false,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        };
        assert!(one_bar(vec![tied, single]).validate().is_ok());
    }

    #[test]
    fn a_tied_note_may_reach_the_next_bar_but_not_a_piece() {
        let c4 = Pitch {
            letter: Letter::C,
            alter: 0,
            octave: 4,
        };
        let half = Duration::new(2, 0);
        let whole = Duration::new(1, 0);
        // Two bars of 4/4: a note of a whole and a whole, tied. Each piece fits its bar.
        let two = |note: EventKind| {
            let mut p = one_bar(vec![note]);
            let staff = &mut p.parts[0].staves[0];
            let bar = staff.bars[0].clone();
            staff.bars.push(Bar {
                number: 2,
                start: bar.length,
                ..bar
            });
            p
        };
        let ok = EventKind::Note {
            pitch: c4,
            written: whole,
            tied: vec![whole],
            tie_next: false,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        };
        assert!(two(ok).validate().is_ok());
        // A piece of a whole starting half-way through a bar crosses the barline: invalid.
        let bad = EventKind::Note {
            pitch: c4,
            written: half,
            tied: vec![whole, half],
            tie_next: false,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        };
        assert!(two(bad).validate().is_err());
    }

    fn named(bass: Option<PitchClass>, print: bool) -> EventKind {
        let EventKind::Chord { notes, written, .. } =
            chord(&[(Letter::E, 0, 3), (Letter::G, 0, 3), (Letter::C, 0, 4)])
        else {
            unreachable!()
        };
        EventKind::Chord {
            notes,
            written,
            name: Some(ChordName {
                root: PitchClass {
                    letter: Letter::C,
                    alter: 0,
                },
                quality: "maj".into(),
                text: "maj".into(),
                bass,
                print,
            }),
            ornament: None,
            marks: Vec::new(),
        }
    }

    #[test]
    fn a_name_is_in_the_json_only_when_it_prints() {
        let json = |print| serde_json::to_string(&named(None, print)).unwrap();
        assert!(json(true).contains("\"name\""), "{}", json(true));
        assert!(!json(false).contains("name"), "{}", json(false));
    }

    #[test]
    fn invariant_11_the_bass_is_the_lowest_note() {
        let pc = |letter| PitchClass { letter, alter: 0 };
        assert!(
            one_bar(vec![named(Some(pc(Letter::E)), true)])
                .validate()
                .is_ok()
        );
        assert!(
            one_bar(vec![named(Some(pc(Letter::G)), true)])
                .validate()
                .is_err()
        );
    }

    #[test]
    fn invariant_11_the_name_is_one_the_score_can_print() {
        let with = |change: &dyn Fn(&mut ChordName)| {
            let mut kind = named(None, true);
            let EventKind::Chord {
                name: Some(name), ..
            } = &mut kind
            else {
                unreachable!()
            };
            change(name);
            one_bar(vec![kind]).validate()
        };
        assert!(with(&|_| ()).is_ok());
        assert!(with(&|n| n.text = "maj#11".into()).is_ok());
        // Both fields, so only the unknown word can be what fails.
        assert!(
            with(&|n| {
                n.quality = "nonsense".into();
                n.text = "nonsense".into();
            })
            .is_err()
        );
        assert!(with(&|n| n.root.alter = 9).is_err());
        assert!(with(&|n| n.text = "7".into()).is_err());
    }

    #[test]
    fn an_untied_note_has_no_tied_field_in_json() {
        let json = serde_json::to_string(&EventKind::Note {
            pitch: Pitch {
                letter: Letter::C,
                alter: 0,
                octave: 4,
            },
            written: Duration::new(4, 0),
            tied: Vec::new(),
            tie_next: false,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        })
        .unwrap();
        assert!(!json.contains("tied"), "{json}");
    }

    fn chord(pitches: &[(Letter, i8, i8)]) -> EventKind {
        EventKind::Chord {
            notes: pitches
                .iter()
                .map(|&(letter, alter, octave)| ChordNote {
                    pitch: Pitch {
                        letter,
                        alter,
                        octave,
                    },
                    tie_next: false,
                    finger: None,
                })
                .collect(),
            written: Duration::new(1, 0),
            name: None,
            ornament: None,
            marks: Vec::new(),
        }
    }

    #[test]
    fn a_chord_has_notes_in_strictly_rising_pitch() {
        // Invariant 9.
        let c = |p: &[(Letter, i8, i8)]| one_bar(vec![chord(p)]).validate();
        assert!(c(&[(Letter::C, 0, 4), (Letter::E, 0, 4), (Letter::G, 0, 4)]).is_ok());
        assert!(c(&[(Letter::C, 0, 4)]).is_ok());
        assert!(c(&[]).is_err());
        assert!(c(&[(Letter::E, 0, 4), (Letter::C, 0, 4)]).is_err());
        assert!(c(&[(Letter::C, 0, 4), (Letter::C, 0, 4)]).is_err());
        // The same letter and octave twice, even in rising pitch (F-sharp, then F natural reads lower).
        assert!(c(&[(Letter::F, 0, 4), (Letter::F, 1, 4)]).is_err());
        assert!(c(&[(Letter::C, 1, 4), (Letter::D, -1, 4)]).is_err());
    }

    #[test]
    fn an_untied_chord_note_has_no_tie_field_in_json() {
        let json = serde_json::to_string(&chord(&[(Letter::C, 0, 4)])).unwrap();
        assert!(!json.contains("tie_next"), "{json}");
    }

    #[test]
    fn a_tie_goes_to_the_same_pitch_of_the_next_event() {
        // Invariant 10.
        let c4 = Pitch {
            letter: Letter::C,
            alter: 0,
            octave: 4,
        };
        let e4 = Pitch {
            letter: Letter::E,
            alter: 0,
            octave: 4,
        };
        let half = Duration::new(2, 0);
        let note = |pitch, tie_next| EventKind::Note {
            pitch,
            written: half,
            tied: Vec::new(),
            tie_next,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        };
        let chord = |pitches: &[(Pitch, bool)]| EventKind::Chord {
            notes: pitches
                .iter()
                .map(|&(pitch, tie_next)| ChordNote {
                    pitch,
                    tie_next,
                    finger: None,
                })
                .collect(),
            written: half,
            name: None,
            ornament: None,
            marks: Vec::new(),
        };
        // A note tied to a chord that has its pitch, and a chord pitch tied to a note.
        assert!(
            one_bar(vec![note(c4, true), chord(&[(c4, false), (e4, false)])])
                .validate()
                .is_ok()
        );
        assert!(
            one_bar(vec![chord(&[(c4, true), (e4, false)]), note(c4, false)])
                .validate()
                .is_ok()
        );
        // The next event lacks the pitch, or there is no next event.
        assert!(
            one_bar(vec![note(c4, true), chord(&[(e4, false)])])
                .validate()
                .is_err()
        );
        assert!(
            one_bar(vec![chord(&[(c4, true)]), note(e4, false)])
                .validate()
                .is_err()
        );
        assert!(
            one_bar(vec![note(c4, false), note(c4, true)])
                .validate()
                .is_err()
        );
    }

    #[test]
    fn invariant_13_an_ornament_has_the_right_neighbours() {
        let p = |letter, alter, octave| Pitch {
            letter,
            alter,
            octave,
        };
        let on = |sign, above, below| EventKind::Note {
            pitch: p(Letter::B, 0, 4),
            written: Duration::new(1, 0),
            tied: Vec::new(),
            tie_next: false,
            ornament: Some(Ornament {
                sign,
                above,
                below,
                above_signed: false,
                below_signed: false,
            }),
            finger: None,
            marks: Vec::new(),
        };
        let ok = |kind| one_bar(vec![kind]).validate().is_ok();
        let c5 = Some(p(Letter::C, 0, 5));
        let a4 = Some(p(Letter::A, 0, 4));
        assert!(ok(on(Sign::Prall, c5, None)));
        assert!(ok(on(Sign::Mordent, None, a4)));
        assert!(ok(on(Sign::Turn, c5, a4)));
        // A neighbour missing, or one too many.
        assert!(!ok(on(Sign::Turn, c5, None)));
        assert!(!ok(on(Sign::Prall, c5, a4)));
        // The wrong letter, the wrong octave, and the same key as the note itself.
        assert!(!ok(on(Sign::Prall, Some(p(Letter::D, 0, 5)), None)));
        assert!(!ok(on(Sign::Prall, Some(p(Letter::C, 0, 6)), None)));
        assert!(!ok(on(Sign::Prall, Some(p(Letter::C, -1, 5)), None)));

        // In a chord the highest note is decorated, and its neighbour is not a chord note.
        let decorated = |pitches: &[(Letter, i8, i8)], below| {
            let EventKind::Chord { notes, written, .. } = chord(pitches) else {
                unreachable!()
            };
            EventKind::Chord {
                notes,
                written,
                name: None,
                ornament: Some(Ornament {
                    sign: Sign::Mordent,
                    above: None,
                    below,
                    above_signed: false,
                    below_signed: false,
                }),
                marks: Vec::new(),
            }
        };
        assert!(ok(decorated(&[(Letter::E, 0, 4), (Letter::B, 0, 4)], a4)));
        assert!(!ok(decorated(&[(Letter::A, 0, 4), (Letter::B, 0, 4)], a4)));
    }

    #[test]
    fn invariant_13_a_printed_accidental_needs_its_neighbour() {
        let d = Pitch {
            letter: Letter::D,
            alter: -1,
            octave: 5,
        };
        let prall = |above_signed, below_signed| {
            let mut kind = chord(&[(Letter::C, 0, 5)]);
            if let EventKind::Chord { ornament, .. } = &mut kind {
                *ornament = Some(Ornament {
                    sign: Sign::Prall,
                    above: Some(d),
                    below: None,
                    above_signed,
                    below_signed,
                });
            }
            one_bar(vec![kind]).validate().is_ok()
        };
        assert!(prall(false, false) && prall(true, false));
        assert!(!prall(false, true));
    }

    #[test]
    fn invariant_13_a_held_note_has_no_ornament() {
        let half = |tie_next, ornament| EventKind::Chord {
            notes: vec![ChordNote {
                pitch: Pitch {
                    letter: Letter::C,
                    alter: 0,
                    octave: 5,
                },
                tie_next,
                finger: None,
            }],
            written: Duration::new(2, 0),
            name: None,
            ornament,
            marks: Vec::new(),
        };
        let prall = Some(Ornament {
            sign: Sign::Prall,
            above: Some(Pitch {
                letter: Letter::D,
                alter: 0,
                octave: 5,
            }),
            below: None,
            above_signed: false,
            below_signed: false,
        });
        let ok = |events| one_bar(events).validate().is_ok();
        assert!(ok(vec![half(true, prall), half(false, None)]));
        assert!(ok(vec![half(false, None), half(false, prall)]));
        assert!(!ok(vec![half(true, None), half(false, prall)]));
    }

    #[test]
    fn a_plain_note_has_no_ornament_field_in_json() {
        let json = serde_json::to_string(&chord(&[(Letter::C, 0, 4)])).unwrap();
        assert!(!json.contains("ornament"), "{json}");
    }

    #[test]
    fn invariant_14_a_finger_is_one_of_five() {
        let with = |first, change| {
            let finger = Some(Finger {
                first,
                change,
                place: None,
            });
            let note = EventKind::Note {
                pitch: Pitch {
                    letter: Letter::C,
                    alter: 0,
                    octave: 4,
                },
                written: Duration::new(1, 0),
                tied: Vec::new(),
                tie_next: false,
                ornament: None,
                finger,
                marks: Vec::new(),
            };
            one_bar(vec![note]).validate().is_ok()
        };
        assert!(with(1, None) && with(5, None) && with(4, Some(5)));
        assert!(!with(0, None) && !with(6, None));
        assert!(!with(4, Some(6)) && !with(3, Some(3)));
        // Each note of a chord too.
        let chord = |first| {
            let note = |letter, finger| ChordNote {
                pitch: Pitch {
                    letter,
                    alter: 0,
                    octave: 4,
                },
                tie_next: false,
                finger,
            };
            let second = Finger {
                first,
                change: None,
                place: None,
            };
            let chord = EventKind::Chord {
                notes: vec![note(Letter::C, None), note(Letter::E, Some(second))],
                written: Duration::new(1, 0),
                name: None,
                ornament: None,
                marks: Vec::new(),
            };
            one_bar(vec![chord]).validate().is_ok()
        };
        assert!(chord(3) && !chord(6));
    }

    #[test]
    fn invariant_13_a_trill_is_not_tied_into_its_upper_note() {
        let pitch = |letter| Pitch {
            letter,
            alter: 0,
            octave: 4,
        };
        let half = |letters: &[Letter], tie_next, ornament| EventKind::Chord {
            notes: letters
                .iter()
                .map(|&l| ChordNote {
                    pitch: pitch(l),
                    tie_next: tie_next && l == Letter::G,
                    finger: None,
                })
                .collect(),
            written: Duration::new(2, 0),
            name: None,
            ornament,
            marks: Vec::new(),
        };
        let tied_into = |sign: Sign, second: &[Letter]| {
            let (above, below) = sign.neighbours();
            let ornament = Ornament {
                sign,
                above: above.then(|| pitch(Letter::A)),
                below: below.then(|| pitch(Letter::F)),
                above_signed: false,
                below_signed: false,
            };
            let first = half(&[Letter::C, Letter::G], true, Some(ornament));
            one_bar(vec![first, half(second, false, None)])
                .validate()
                .is_ok()
        };
        assert!(tied_into(Sign::Trill, &[Letter::G, Letter::B]));
        assert!(!tied_into(Sign::Trill, &[Letter::G, Letter::A]));
        assert!(tied_into(Sign::Prall, &[Letter::G, Letter::A]));
    }

    #[test]
    fn invariant_15_marks_agree_with_each_other_and_with_ties() {
        let c4 = Pitch {
            letter: Letter::C,
            alter: 0,
            octave: 4,
        };
        let half = |tie_next, marks: &[Mark]| EventKind::Chord {
            notes: vec![ChordNote {
                pitch: c4,
                tie_next,
                finger: None,
            }],
            written: Duration::new(2, 0),
            name: None,
            ornament: None,
            marks: marks.to_vec(),
        };
        let ok = |a, b| one_bar(vec![a, b]).validate().is_ok();
        let alone = |marks: &[Mark]| ok(half(false, marks), half(false, &[]));
        assert!(alone(&[Mark::Staccato, Mark::Accent, Mark::Sforzando]));
        assert!(!alone(&[Mark::Accent, Mark::Accent]));
        assert!(!alone(&[Mark::Staccato, Mark::Tenuto]));
        assert!(!alone(&[Mark::Portato, Mark::Tenuto]));
        // 0.13: staccatissimo is one of the touches, and marcato one of the accents.
        assert!(alone(&[
            Mark::Staccatissimo,
            Mark::Marcato,
            Mark::Sforzando
        ]));
        assert!(!alone(&[Mark::Staccatissimo, Mark::Staccato]));
        assert!(!alone(&[Mark::Accent, Mark::Marcato]));
        assert!(ok(half(true, &[Mark::Marcato]), half(false, &[])));
        // 0.14: what is rolled is a chord of two notes or more, struck there, with no ornament.
        let rolled = |tie_next, on: bool| {
            let note = |octave| ChordNote {
                pitch: Pitch { octave, ..c4 },
                tie_next,
                finger: None,
            };
            EventKind::Chord {
                notes: vec![note(4), note(5)],
                written: Duration::new(2, 0),
                name: None,
                ornament: None,
                marks: if on { vec![Mark::Arpeggio] } else { Vec::new() },
            }
        };
        assert!(!alone(&[Mark::Arpeggio]));
        assert!(ok(rolled(false, true), half(false, &[])));
        assert!(ok(rolled(true, true), rolled(false, false)));
        assert!(!ok(rolled(true, false), rolled(false, true)));
        assert!(!ok(half(true, &[]), half(false, &[Mark::Marcato])));
        assert!(!ok(half(true, &[Mark::Staccatissimo]), half(false, &[])));
        // The start of a tied sound takes the marks of the start, its end those of the end.
        for mark in [Mark::Accent, Mark::Sforzando, Mark::Tenuto] {
            assert!(ok(half(true, &[mark]), half(false, &[])));
            assert!(!ok(half(true, &[]), half(false, &[mark])));
        }
        for mark in [Mark::Staccato, Mark::Portato, Mark::Fermata] {
            assert!(!ok(half(true, &[mark]), half(false, &[])));
            assert!(ok(half(true, &[]), half(false, &[mark])));
        }
    }

    #[test]
    fn invariant_31_words_are_in_order_at_notes() {
        let words = |places: &[(i64, &str)]| {
            let mut piece = one_bar(vec![full_bar(Ratio::from_integer(1))]);
            let words = places.iter().map(|&(n, text)| Words {
                at: Ratio::new(n, 4),
                text: text.into(),
                before_dynamic: false,
            });
            piece.parts[0].staves[0].words = words.collect();
            piece.validate().is_ok()
        };
        assert!(words(&[(0, "dolce")]));
        assert!(!words(&[(0, " ")]));
        assert!(!words(&[(1, "dolce")]));
        assert!(!words(&[(0, "dolce"), (0, "espress.")]));
    }

    #[test]
    fn invariant_16_dynamics_are_in_order_where_events_start() {
        let c4 = EventKind::Rest {
            length: Ratio::new(1, 2),
            written: Some(Duration::new(2, 0)),
            style: RestStyle::Normal,
            marks: Vec::new(),
        };
        let ok = |places: &[(i64, i64)], one_hand| {
            let mut piece = one_bar(vec![c4.clone(), c4.clone()]);
            piece.parts[0].staves[0].dynamics = places
                .iter()
                .map(|&(n, d)| Dynamic {
                    at: Ratio::new(n, d),
                    level: Level::P,
                    one_hand,
                })
                .collect();
            piece.validate().is_ok()
        };
        assert!(ok(&[(0, 1), (1, 2)], false));
        // Out of order, twice in one place, where nothing starts, after the end.
        assert!(!ok(&[(1, 2), (0, 1)], false));
        assert!(!ok(&[(0, 1), (0, 1)], false));
        assert!(!ok(&[(1, 4)], false));
        assert!(!ok(&[(1, 1)], false));
        // One hand's own needs a part with two staves.
        assert!(!ok(&[(0, 1)], true));
    }

    #[test]
    fn a_dynamic_holds_for_both_staves_unless_it_is_for_one() {
        let mut part = one_bar(Vec::new()).parts.remove(0);
        part.staves.push(part.staves[0].clone());
        let d = |n, level, one_hand| Dynamic {
            at: Ratio::new(n, 4),
            level,
            one_hand,
        };
        part.staves[0].dynamics = vec![d(0, Level::P, true), d(2, Level::F, false)];
        part.staves[1].dynamics = vec![d(1, Level::Pp, false), d(2, Level::Mp, false)];
        let at = |staff, n| part.loudness_at(staff, Ratio::new(n, 4)).to;
        assert_eq!([at(0, 0), at(1, 0)], [Level::P, Level::Mf]);
        assert_eq!([at(0, 1), at(1, 1)], [Level::Pp, Level::Pp]);
        assert_eq!([at(0, 2), at(1, 3)], [Level::F, Level::Mp]);
    }

    #[test]
    fn invariant_17_hairpins_are_not_empty_and_do_not_overlap() {
        let ok = |places: &[(i64, i64)], one_hand| {
            let mut piece = one_bar(vec![EventKind::Rest {
                length: Ratio::from_integer(1),
                written: Some(Duration::new(1, 0)),
                style: RestStyle::Normal,
                marks: Vec::new(),
            }]);
            piece.parts[0].staves[0].hairpins = places
                .iter()
                .map(|&(from, to)| Hairpin {
                    from: Ratio::new(from, 4),
                    to: Ratio::new(to, 4),
                    kind: HairpinKind::Dim,
                    one_hand,
                    arrives: None,
                })
                .collect();
            piece.validate().is_ok()
        };
        assert!(ok(&[(0, 2), (2, 4)], false));
        // Empty, backwards, overlapping, past the end, for one hand of an instrument with one staff.
        assert!(!ok(&[(1, 1)], false));
        assert!(!ok(&[(2, 1)], false));
        assert!(!ok(&[(0, 2), (1, 3)], false));
        assert!(!ok(&[(2, 5)], false));
        assert!(!ok(&[(0, 2)], true));
    }

    #[test]
    fn invariant_16_a_dynamic_may_stand_where_a_hairpin_ends() {
        let mut piece = one_bar(vec![full_bar(Ratio::from_integer(1))]);
        let staff = &mut piece.parts[0].staves[0];
        staff.dynamics = vec![Dynamic {
            at: Ratio::from_integer(1),
            level: Level::Pp,
            one_hand: false,
        }];
        assert!(piece.validate().is_err());
        piece.parts[0].staves[0].hairpins = vec![Hairpin {
            from: Ratio::from_integer(0),
            to: Ratio::from_integer(1),
            kind: HairpinKind::Dim,
            one_hand: false,
            arrives: None,
        }];
        assert!(piece.validate().is_ok());
    }

    #[test]
    fn invariant_17_a_hairpin_arrives_the_way_it_goes_and_before_another_dynamic() {
        let ok = |kind, arrives, after: Option<Level>| {
            let mut piece = one_bar(vec![full_bar(Ratio::from_integer(1))]);
            let staff = &mut piece.parts[0].staves[0];
            staff.hairpins = vec![Hairpin {
                from: Ratio::from_integer(0),
                to: Ratio::from_integer(1),
                kind,
                one_hand: false,
                arrives: Some(arrives),
            }];
            staff.dynamics = after
                .map(|level| Dynamic {
                    at: Ratio::from_integer(1),
                    level,
                    one_hand: false,
                })
                .into_iter()
                .collect();
            piece.validate().is_ok()
        };
        // It starts at `mf`.
        assert!(ok(HairpinKind::Cresc, Level::Ff, Some(Level::P)));
        assert!(ok(HairpinKind::Dim, Level::P, Some(Level::Ff)));
        assert!(!ok(HairpinKind::Cresc, Level::Ff, None));
        assert!(!ok(HairpinKind::Cresc, Level::Mf, Some(Level::P)));
        assert!(!ok(HairpinKind::Dim, Level::F, Some(Level::P)));
    }

    #[test]
    fn invariant_19_tempo_changes_are_in_order_inside_the_piece() {
        let change = |n, d, tempo| TempoChange {
            at: Ratio::new(n, d),
            kind: TempoKind::Tempo {
                tempo,
                mark: TempoMark {
                    word: Some("Adagio".into()),
                    metronome: None,
                },
            },
        };
        let with = |changes: Vec<TempoChange>| {
            let mut piece = one_bar(vec![full_bar(Ratio::from_integer(1))]);
            piece.tempo_changes = changes;
            piece
        };
        let ok = |changes| with(changes).validate().is_ok();
        let slow = Ratio::from_integer(60);
        assert!(ok(vec![change(1, 4, slow), change(1, 2, slow)]));
        // At the start (that is `tempo`), at the end, out of order, twice in one place, too slow.
        assert!(!ok(vec![change(0, 1, slow)]));
        assert!(!ok(vec![change(1, 1, slow)]));
        assert!(!ok(vec![change(1, 2, slow), change(1, 4, slow)]));
        assert!(!ok(vec![change(1, 4, slow), change(1, 4, slow)]));
        assert!(!ok(vec![change(1, 4, Ratio::from_integer(3))]));
        // What starts at the change has the new tempo; what ends there has the old one.
        let piece = with(vec![change(1, 2, Ratio::new(75, 2))]);
        let half = Ratio::new(1, 2);
        assert_eq!(piece.tempo_at(half), Ratio::new(75, 2));
        assert_eq!(piece.tempo_before(half), Ratio::from_integer(120));
        // A whole number is written as it always was, and both forms can be read back.
        let json = piece.to_json();
        assert!(json.contains("\"tempo\": 120") && json.contains("\"tempo\": \"75/2\""));
        assert_eq!(Piece::from_json(&json).unwrap(), piece);
        assert!(!with(Vec::new()).to_json().contains("tempo_"));
    }

    #[test]
    fn invariant_19_a_bend_is_not_empty_and_overlaps_nothing() {
        let t = |n| Ratio::new(n, 8);
        let at = |n, kind| TempoChange { at: t(n), kind };
        let rit = |from, to| {
            at(
                from,
                TempoKind::Rit {
                    to: t(to),
                    words: None,
                },
            )
        };
        let tempo = |n, tempo| {
            let mark = TempoMark {
                word: None,
                metronome: None,
            };
            let tempo = Ratio::from_integer(tempo);
            at(n, TempoKind::Tempo { tempo, mark })
        };
        let back = |n| at(n, TempoKind::ATempo);
        let with = |changes: Vec<TempoChange>| {
            let mut piece = one_bar(vec![full_bar(Ratio::from_integer(1))]);
            piece.tempo_changes = changes;
            piece
        };
        let ok = |changes| with(changes).validate().is_ok();
        assert!(ok(vec![rit(0, 4), back(4), rit(4, 6), rit(6, 8)]));
        assert!(!ok(vec![back(0)]));
        assert!(!ok(vec![rit(2, 2)]));
        assert!(!ok(vec![rit(2, 9)]));
        assert!(!ok(vec![rit(2, 4), back(3)]));
        assert!(!ok(vec![rit(2, 4), rit(3, 5)]));
        assert!(!ok(vec![rit(2, 4), back(4), tempo(4, 60)]));

        // Two thirds, or four thirds, of the tempo it starts at; then what was written with `tempo`.
        let end = |changes: Vec<TempoChange>, n| with(changes).tempo_before(t(n));
        assert_eq!(end(vec![rit(0, 4)], 4), Ratio::from_integer(80));
        assert_eq!(end(vec![rit(0, 4), back(4)], 6), Ratio::from_integer(120));
        // A `tempo` where it ends is where it arrives, if it is slower.
        assert_eq!(
            end(vec![rit(0, 4), tempo(4, 60)], 4),
            Ratio::from_integer(60)
        );
        assert_eq!(
            end(vec![rit(0, 4), tempo(4, 180)], 4),
            Ratio::from_integer(80)
        );
        // Half way, by the curve: 120 · ∛((1 + 8/27) / 2).
        assert_eq!(end(vec![rit(0, 4)], 2), Ratio::new(10385, 100));
        // However many follow each other, the tempo stays one that MIDI can hold.
        let many = (0..64).map(|n| TempoChange {
            at: Ratio::new(n, 64),
            kind: TempoKind::Rit {
                to: Ratio::new(n + 1, 64),
                words: None,
            },
        });
        assert_eq!(end(many.collect(), 8), Ratio::from_integer(4));
        let piece = with(vec![rit(0, 4), back(4)]);
        assert!(piece.to_json().contains("\"kind\": \"a-tempo\""));
        assert_eq!(Piece::from_json(&piece.to_json()).unwrap(), piece);
    }

    #[test]
    fn invariant_20_a_tuplet_is_filled_by_notes_of_its_ratio() {
        let triplet = TupletRatio { notes: 3, time: 2 };
        let piece = |ratio: Option<TupletRatio>, tuplets: Vec<Tuplet>| {
            let rest = |tuplet| {
                let written = Duration {
                    tuplet,
                    ..Duration::new(4, 0)
                };
                EventKind::Rest {
                    length: written.value(),
                    written: Some(written),
                    style: RestStyle::Normal,
                    marks: Vec::new(),
                }
            };
            let mut piece = one_bar(vec![
                rest(ratio),
                rest(ratio),
                rest(ratio),
                rest(None),
                rest(None),
            ]);
            piece.parts[0].staves[0].voices[0].tuplets = tuplets;
            piece
        };
        let group = |from: Time, to: Time| Tuplet {
            from,
            to,
            ratio: triplet,
            number: None,
        };
        let (start, half) = (Ratio::from_integer(0), Ratio::new(1, 2));
        let right = piece(Some(triplet), vec![group(start, half)]);
        assert_eq!(right.validate(), Ok(()));
        assert_eq!(Piece::from_json(&right.to_json()).unwrap(), right);
        // The ratio and the group go together, the group is filled, and lies in the bar.
        let wrong = [
            vec![],
            vec![group(start, Ratio::new(1, 3))],
            vec![group(start, Ratio::new(3, 4))],
            vec![group(start, Ratio::new(5, 12))],
            vec![group(start, start), group(start, half)],
            vec![group(start, half), group(Ratio::new(1, 3), half)],
        ];
        for tuplets in wrong {
            assert!(
                piece(Some(triplet), tuplets.clone()).validate().is_err(),
                "{tuplets:?}"
            );
        }
        let same = TupletRatio { notes: 2, time: 2 };
        assert!(!same.is_valid());
    }

    #[test]
    fn invariant_18_slurs_join_two_notes_and_do_not_overlap() {
        let quarter = |pitch: Option<Pitch>| match pitch {
            Some(pitch) => EventKind::Note {
                pitch,
                written: Duration::new(4, 0),
                tied: Vec::new(),
                tie_next: false,
                ornament: None,
                finger: None,
                marks: Vec::new(),
            },
            None => quarter_rest(),
        };
        let c4 = Pitch {
            letter: Letter::C,
            alter: 0,
            octave: 4,
        };
        // Note, rest, note, note.
        let piece = one_bar(vec![
            quarter(Some(c4)),
            quarter(None),
            quarter(Some(c4)),
            quarter(Some(c4)),
        ]);
        let id = |i: usize| piece.parts[0].staves[0].voices[0].events[i].id;
        let ok = |slurs: &[(u32, u32)]| {
            let mut piece = piece.clone();
            piece.parts[0].staves[0].slurs = slurs
                .iter()
                .map(|&(first, last)| Slur { first, last })
                .collect();
            piece.validate().is_ok()
        };
        assert!(!piece.to_json().contains("slurs"));
        assert!(ok(&[(id(0), id(2))]));
        assert!(ok(&[(id(2), id(3))]));
        // On one note, backwards, on a rest, on nothing, and two that share a note.
        assert!(!ok(&[(id(0), id(0))]));
        assert!(!ok(&[(id(2), id(0))]));
        assert!(!ok(&[(id(1), id(2))]));
        assert!(!ok(&[(id(0), 999)]));
        assert!(!ok(&[(id(0), id(2)), (id(2), id(3))]));
    }

    /// One bar of 4/4 with a second voice of these events.
    fn two_voices(upper: Vec<EventKind>, lower: Vec<EventKind>) -> Piece {
        let mut piece = one_bar(upper);
        let mut voice = one_bar(lower)
            .parts
            .remove(0)
            .staves
            .remove(0)
            .voices
            .remove(0);
        for e in &mut voice.events {
            e.id += 100;
        }
        piece.parts[0].staves[0].voices.push(voice);
        piece
    }

    fn hidden(length: Ratio<i64>, written: Option<Duration>) -> EventKind {
        EventKind::Rest {
            length,
            written,
            style: RestStyle::Hidden,
            marks: Vec::new(),
        }
    }

    #[test]
    fn invariants_1_and_3_a_staff_has_one_or_two_voices_and_each_fills_its_bars() {
        let four = || (0..4).map(|_| quarter_rest()).collect::<Vec<_>>();
        assert!(two_voices(four(), four()).validate().is_ok());
        assert!(two_voices(four(), four()[..3].to_vec()).validate().is_err());
        let mut third = two_voices(four(), four());
        third.parts[0].staves[0].voices.push(Voice {
            events: Vec::new(),
            tuplets: Vec::new(),
            small: Vec::new(),
            trill_ends: Vec::new(),
        });
        assert!(third.validate().is_err());
        third.parts[0].staves[0].voices.clear();
        assert!(third.validate().is_err());
    }

    /// Two voices of quarter rests in one bar of `length` quarters, free or not.
    fn in_time(free: bool, length: i64, upper: usize, lower: usize) -> Piece {
        let rests = |n: usize| (0..n).map(|_| quarter_rest()).collect::<Vec<_>>();
        let mut piece = two_voices(rests(upper), rests(lower));
        let bar = &mut piece.parts[0].staves[0].bars[0];
        (bar.free, bar.length) = (free, Ratio::new(length, 4));
        piece
    }

    #[test]
    fn invariants_1_3_and_4_a_free_bar_is_as_long_as_its_longest_voice() {
        assert!(in_time(true, 6, 6, 2).validate().is_ok());
        assert!(in_time(true, 3, 1, 3).validate().is_ok());
        assert!(in_time(false, 6, 6, 6).validate().is_err());
        // Longer than both voices, shorter than one, and with an empty voice.
        assert!(in_time(true, 7, 6, 2).validate().is_err());
        assert!(in_time(true, 5, 6, 2).validate().is_err());
        assert!(in_time(true, 6, 6, 0).validate().is_err());
        // Only a free bar says that it is.
        let json = in_time(true, 6, 6, 2).to_json();
        assert_eq!(Piece::from_json(&json).ok(), Some(in_time(true, 6, 6, 2)));
        assert!(json.contains("\"free\": true"));
        assert!(!in_time(false, 4, 4, 4).to_json().contains("free"));
    }

    #[test]
    fn invariant_21_a_hidden_rest_needs_another_voice() {
        let whole = Ratio::from_integer(1);
        let bar = || vec![full_bar(whole)];
        assert!(
            two_voices(vec![hidden(whole, None)], bar())
                .validate()
                .is_ok()
        );
        let written = |length| vec![hidden(length, Some(Duration::new(1, 0)))];
        assert!(two_voices(written(whole), bar()).validate().is_ok());
        assert!(
            two_voices(written(Ratio::new(1, 2)), bar())
                .validate()
                .is_err()
        );
        assert!(one_bar(vec![hidden(whole, None)]).validate().is_err());
        assert!(one_bar(written(whole)).validate().is_err());
        // Without a written length it is a whole bar, not a part of one.
        let halves = vec![
            hidden(Ratio::new(1, 2), None),
            hidden(Ratio::new(1, 2), None),
        ];
        assert!(two_voices(halves, bar()).validate().is_err());
    }

    #[test]
    fn invariant_24_an_octave_line_holds_whole_notes_of_one_voice() {
        let quarters = || (0..4).map(|_| quarter_rest()).collect::<Vec<_>>();
        let lines = |mut piece: Piece, places: &[(i64, i64)]| {
            piece.parts[0].staves[0].octaves = places
                .iter()
                .map(|&(from, to)| OctaveLine {
                    from: Ratio::new(from, 8),
                    to: Ratio::new(to, 8),
                    sounds: Octave::Up,
                })
                .collect();
            let json = piece.to_json();
            assert_eq!(Piece::from_json(&json).ok(), Some(piece.clone()));
            piece.validate().is_ok()
        };
        let one = |places: &[(i64, i64)]| lines(one_bar(quarters()), places);
        assert!(one(&[(0, 8)]) && one(&[(0, 2), (2, 8)]) && one(&[(2, 4)]));
        for wrong in [
            &[(0, 0)][..],
            &[(1, 4)],
            &[(0, 3)],
            &[(4, 8), (0, 2)],
            &[(0, 4), (2, 6)],
        ] {
            assert!(!one(wrong), "{wrong:?}");
        }
        // Over a lower voice only while that is hidden.
        let half = Duration::new(2, 0);
        let lower = vec![
            hidden(half.value(), Some(half)),
            quarter_rest(),
            quarter_rest(),
        ];
        assert!(lines(two_voices(quarters(), lower.clone()), &[(0, 4)]));
        assert!(!lines(two_voices(quarters(), lower), &[(0, 6)]));
        // The two halves of a tie stand in one place, so both are under one line or none is.
        let tied = || {
            let written = Duration::new(2, 0);
            one_bar(vec![EventKind::Note {
                pitch: Pitch {
                    letter: Letter::C,
                    alter: 0,
                    octave: 7,
                },
                written,
                tied: vec![written],
                tie_next: false,
                ornament: None,
                finger: None,
                marks: Vec::new(),
            }])
        };
        assert!(lines(tied(), &[(0, 8)]) && lines(tied(), &[(0, 4), (4, 8)]));
        assert!(!lines(tied(), &[(0, 4)]) && !lines(tied(), &[(4, 8)]));
        assert!(!one_bar(quarters()).to_json().contains("octaves"));
    }

    #[test]
    fn invariant_25_clefs_come_with_a_note_and_not_on_a_guitar() {
        let staff_with = |first: Clef, places: &[(i64, Clef)]| {
            let mut piece = one_bar((0..4).map(|_| quarter_rest()).collect());
            let staff = &mut piece.parts[0].staves[0];
            staff.clef = first;
            let change = |&(at, clef): &(i64, Clef)| ClefChange {
                at: Ratio::new(at, 8),
                clef,
            };
            staff.clefs = places.iter().map(change).collect();
            let json = piece.to_json();
            assert_eq!(Piece::from_json(&json).ok(), Some(piece.clone()));
            piece
        };
        let ok = |first, places: &[(i64, Clef)]| staff_with(first, places).validate().is_ok();
        let (treble, bass, guitar) = (Clef::Treble, Clef::Bass, Clef::TrebleOctaveDown);
        assert!(ok(treble, &[]) && ok(treble, &[(0, bass), (2, treble), (6, treble)]));
        assert!(!ok(treble, &[(1, bass)]) && !ok(treble, &[(8, bass)]));
        assert!(!ok(treble, &[(2, bass), (2, treble)]) && !ok(treble, &[(4, bass), (2, treble)]));
        assert!(!ok(treble, &[(2, guitar)]) && !ok(guitar, &[(2, bass)]) && ok(guitar, &[]));
        // Only what changes something prints.
        let piece = staff_with(treble, &[(0, bass), (2, bass), (4, treble), (6, treble)]);
        let (first, changes) = piece.parts[0].staves[0].printed_clefs();
        assert_eq!(
            (first, changes.len(), changes[0].at),
            (bass, 1, Ratio::new(1, 2))
        );
        assert!(!staff_with(treble, &[]).to_json().contains("clefs"));
    }

    #[test]
    fn invariant_26_a_trill_ends_where_it_sounds() {
        let at = |letter, octave| Pitch {
            letter,
            alter: 0,
            octave,
        };
        let trill = Ornament {
            sign: Sign::Trill,
            above: Some(at(Letter::F, 5)),
            below: None,
            above_signed: false,
            below_signed: false,
        };
        // C5 and E5, a half each, the E with a trill at first and tied on or not.
        let half = |tie_next, ornament| {
            let note = |letter, tie_next| ChordNote {
                pitch: at(letter, 5),
                tie_next,
                finger: None,
            };
            EventKind::Chord {
                notes: vec![note(Letter::C, false), note(Letter::E, tie_next)],
                written: Duration::new(2, 0),
                name: None,
                ornament,
                marks: Vec::new(),
            }
        };
        let ends = |tied: bool, after: &[usize], pitches: &[Pitch]| {
            let mut piece = one_bar(vec![half(tied, Some(trill)), half(false, None)]);
            let voice = &mut piece.parts[0].staves[0].voices[0];
            let note = |id: usize, pitch| EndNote {
                id: id as u32,
                pitch,
                finger: None,
                src: None,
            };
            let ends = after.iter().map(|&n| TrillEnd {
                after: voice.events[n].id,
                notes: (100 * (n + 1)..)
                    .zip(pitches)
                    .map(|(id, p)| note(id, *p))
                    .collect(),
            });
            voice.trill_ends = ends.collect();
            let json = piece.to_json();
            assert_eq!(Piece::from_json(&json).ok(), Some(piece.clone()));
            piece
        };
        let two = [at(Letter::D, 5), at(Letter::E, 5)];
        let ok = |tied, after: &[usize], pitches: &[Pitch]| {
            ends(tied, after, pitches).validate().is_ok()
        };
        assert!(ok(false, &[], &[]) && ok(false, &[0], &two));
        // It ends where the tie does, and nowhere without a trill.
        assert!(ok(true, &[1], &two) && !ok(true, &[0], &two));
        assert!(!ok(false, &[1], &two) && !ok(false, &[0, 0], &two));
        // One to four notes, none of them the C that the chord holds.
        assert!(!ok(false, &[0], &[]) && !ok(false, &[0], &[two[0]; 5]));
        assert!(!ok(false, &[0], &[at(Letter::C, 5)]));
        // An id of an event is taken.
        let mut piece = ends(false, &[0], &two);
        let voice = &mut piece.parts[0].staves[0].voices[0];
        voice.trill_ends[0].notes[1].id = voice.events[1].id;
        assert!(piece.validate().is_err());
    }

    #[test]
    fn invariant_23_small_passages_hold_whole_notes() {
        let half = || EventKind::Rest {
            length: Ratio::new(1, 2),
            written: Some(Duration::new(2, 0)),
            style: RestStyle::Normal,
            marks: Vec::new(),
        };
        let ok = |small: &[(i64, i64)]| {
            let mut piece = one_bar(vec![half(), half()]);
            piece.parts[0].staves[0].voices[0].small = small
                .iter()
                .map(|&(from, to)| Passage {
                    from: Ratio::new(from, 4),
                    to: Ratio::new(to, 4),
                })
                .collect();
            let json = piece.to_json();
            assert_eq!(Piece::from_json(&json).ok(), Some(piece.clone()));
            piece.validate().is_ok()
        };
        assert!(ok(&[(0, 4)]) && ok(&[(2, 4)]) && ok(&[(0, 2), (2, 4)]));
        for wrong in [
            &[(0, 0)][..],
            &[(2, 0)],
            &[(1, 2)],
            &[(0, 3)],
            &[(2, 6)],
            &[(2, 4), (0, 2)],
            &[(0, 4), (2, 4)],
        ] {
            assert!(!ok(wrong), "{wrong:?}");
        }
        assert!(!one_bar(vec![half(), half()]).to_json().contains("small"));
    }

    #[test]
    fn invariant_22_pedals_are_in_order_on_a_piano() {
        let mut piece = one_bar(vec![full_bar(Ratio::from_integer(1))]);
        let mut lower = piece.parts[0].staves[0].clone();
        lower.voices[0].events[0].id += 100;
        piece.parts[0].staves.push(lower);
        let ok = |staves: usize, pedals: &[(i64, Option<i64>)]| {
            let mut piece = piece.clone();
            piece.parts[0].staves.truncate(staves);
            piece.parts[0].pedals = pedals
                .iter()
                .map(|&(down, up)| Pedal {
                    down: Ratio::new(down, 4),
                    up: up.map(|up| Ratio::new(up, 4)),
                })
                .collect();
            let json = piece.to_json();
            assert_eq!(Piece::from_json(&json).ok(), Some(piece.clone()));
            piece.validate().is_ok()
        };
        assert!(!piece.to_json().contains("pedals"));
        assert!(ok(2, &[(0, Some(1)), (1, Some(2)), (3, Some(4))]));
        assert!(ok(2, &[(0, Some(1)), (3, None)]));
        // Empty, overlapping, past the end, with an open one that is not the last, and on one staff.
        assert!(!ok(2, &[(1, Some(1))]));
        assert!(!ok(2, &[(0, Some(2)), (1, Some(3))]));
        assert!(!ok(2, &[(3, Some(5))]));
        assert!(!ok(2, &[(4, None)]));
        assert!(!ok(2, &[(0, None), (3, Some(4))]));
        assert!(!ok(1, &[(0, Some(1))]));
    }

    #[test]
    fn invariant_18_slurs_belong_to_a_voice() {
        let quarter = || EventKind::Note {
            pitch: Pitch {
                letter: Letter::C,
                alter: 0,
                octave: 4,
            },
            written: Duration::new(4, 0),
            tied: Vec::new(),
            tie_next: false,
            ornament: None,
            finger: None,
            marks: Vec::new(),
        };
        let four = || (0..4).map(|_| quarter()).collect::<Vec<_>>();
        let piece = two_voices(four(), four());
        let id = |v: usize, i: usize| piece.parts[0].staves[0].voices[v].events[i].id;
        let ok = |slurs: &[(u32, u32)]| {
            let mut piece = piece.clone();
            piece.parts[0].staves[0].slurs = slurs
                .iter()
                .map(|&(first, last)| Slur { first, last })
                .collect();
            piece.validate().is_ok()
        };
        // At the same time, one in each voice; but not from one voice to the other.
        assert!(ok(&[(id(0, 0), id(0, 2)), (id(1, 1), id(1, 3))]));
        assert!(!ok(&[(id(0, 0), id(1, 2))]));
        assert!(!ok(&[(id(1, 0), id(1, 2)), (id(1, 1), id(1, 3))]));
    }

    #[test]
    fn a_hairpin_is_for_both_staves_unless_the_other_has_its_own() {
        let mut part = one_bar(Vec::new()).parts.remove(0);
        part.staves.push(part.staves[0].clone());
        let h = |from, to, kind| Hairpin {
            from: Ratio::new(from, 4),
            to: Ratio::new(to, 4),
            kind,
            one_hand: false,
            arrives: None,
        };
        let d = |at, level| Dynamic {
            at: Ratio::new(at, 4),
            level,
            one_hand: false,
        };
        part.staves[0].hairpins = vec![h(0, 4, HairpinKind::Cresc), h(4, 8, HairpinKind::Dim)];
        part.staves[1].hairpins = vec![h(5, 6, HairpinKind::Cresc)];
        part.staves[1].dynamics = vec![d(2, Level::P)];
        let at = |staff, n| {
            let l = part.loudness_at(staff, Ratio::new(n, 4));
            (l.from, l.to, l.done)
        };
        let part_way = |n, d| Ratio::new(n, d);
        // Both grow; then the left hand leaves with a dynamic of its own, and the right goes on.
        assert_eq!(at(1, 1), (Level::Mf, Level::F, part_way(1, 4)));
        assert_eq!(at(1, 3).1, Level::P);
        assert_eq!(at(0, 3), (Level::Mf, Level::F, part_way(3, 4)));
        // Two at once: each hand has its own, from its own level.
        assert_eq!(at(0, 6), (Level::F, Level::Mf, part_way(1, 2)));
        assert_eq!(at(1, 5), (Level::P, Level::Mp, part_way(0, 1)));
        assert_eq!((at(0, 8).1, at(1, 8).1), (Level::Mf, Level::Mp));
    }
}
