//! The sound reading: lowers a Core IR `Piece` to a Standard MIDI File (format 1).
//!
//! 960 ticks per quarter note, so every planned length lands on a whole tick.
//! Repeats are written out before anything else is worked out (contract 0.13, D5), so every function
//! here is about the bars in the order they are played.
//! There are two of them (contract 0.10, D4): the piece as written, and the performance, which the
//! rules of a player make from it. No rule moves a note in its bar: what bends is the tempo.
//! Track 0 holds the tempo and time signature; each part gets its own track,
//! named after the part, on its own channel, with its General MIDI program.

mod romantic;

use romantic::Shapes;
use std::collections::BTreeMap;
use zy_ir::{
    Duration, EndNote, Event, EventKind, Level, Loudness, Mark, Ornament, OrnamentStyle, Part,
    Pedal, Piece, Pitch, Sign, Slur, Stretch, Time, is_struck, midi_channel,
};

pub const TICKS_PER_QUARTER: i64 = 960;
/// The controller of the pedal that holds every note: 127 is down, 0 up.
const HOLD_PEDAL: u8 = 64;
/// How often the tempo changes in a bend.
const THIRTY_SECOND: i64 = TICKS_PER_QUARTER / 8;
/// How loud a note is with no mark and no dynamic: `mf` (contract 0.9, D4).
const PLAIN: u8 = velocity_of(Level::Mf);

/// The MIDI loudness of a dynamic (contract 0.9, D4). The softest ones are louder than the usual
/// numbers, which on our piano are close to silence.
const fn velocity_of(level: Level) -> u8 {
    match level {
        Level::Ppp => 30,
        Level::Pp => 40,
        Level::P => 52,
        Level::Mp => 66,
        Level::Mf => 80,
        Level::F => 96,
        Level::Ff => 112,
        Level::Fff => 127,
    }
}

/// One sounding note, as the MIDI file will contain it. Used for snapshots and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiNote {
    pub track: String,
    pub channel: u8,
    pub key: u8,
    pub start: i64,
    pub length: i64,
    /// The MIDI loudness of the note, 1 to 127.
    pub velocity: u8,
    /// The ids of the Core IR events it sounds: more than one when a tie joins them. Not in the file.
    pub events: Vec<u32>,
}

/// The tick a place falls on, rounded down: only some tuplets need that (contract 0.12, D1). A length
/// goes from the tick of its start to that of its end (`ticks_between`), so nothing overlaps.
fn to_ticks(t: Time) -> i64 {
    floor(t * 4 * TICKS_PER_QUARTER)
}

fn ticks_between(from: Time, to: Time) -> i64 {
    to_ticks(to) - to_ticks(from)
}

fn from_ticks(ticks: i64) -> Time {
    Time::new(ticks, 4 * TICKS_PER_QUARTER)
}

fn floor(t: Time) -> i64 {
    t.floor().to_integer()
}

/// The tempo track: each tempo with the tick it starts at, in whole microseconds per quarter note,
/// the first one at 0. What starts before the next tempo keeps its own (contract 0.9, D10, D14).
/// A `rit` or `accel` has a tempo for every thirty-second note, each the average of the curve there, and
/// one from every note that starts between two of them, as in a triplet.
/// During a hold the tempo is that much slower (D12).
/// In the performance the tempo bends in each steady bar too, and may slow down at the end of a longer
/// piece (contract 0.10, D9, D10); and `style romantic` hurries a cadenza (contract 0.12, D16).
pub fn tempo_track(piece: &Piece, reading: Reading) -> Vec<(i64, u32)> {
    let piece = &*piece.unfold();
    let clock = Clock::new(piece);
    let written = written_tempos(&clock);
    match reading {
        Reading::Written => written,
        Reading::Performed => romantic::hurry(piece, with_contrast(&clock, written)),
    }
}

fn written_tempos(clock: &Clock) -> Vec<(i64, u32)> {
    let piece = clock.piece;
    let stretches = piece.stretches();
    let end = to_ticks(piece.length());
    let mut out: Vec<(i64, u32)> = Vec::new();
    for (i, stretch) in stretches.iter().enumerate() {
        let from = to_ticks(stretch.from);
        let to = stretches.get(i + 1).map_or(end, |next| to_ticks(next.from));
        // Where the tempo changes inside it: where a hold starts or ends, and in a bend every
        // thirty-second note and every note.
        let mut cuts: Vec<i64> = clock.holds.iter().flat_map(|h| [h.from, h.to]).collect();
        if stretch.bend.is_some() {
            cuts.extend((from..to).step_by(THIRTY_SECOND as usize));
            cuts.extend(struck_ticks(piece));
        }
        cuts.extend([from, to]);
        cuts.retain(|tick| (from..=to).contains(tick));
        cuts.sort_unstable();
        cuts.dedup();
        for (tick, next) in cuts.iter().zip(&cuts[1..]) {
            let slower = clock.slower(|h| h.from <= *tick && *tick < h.to);
            let us = if stretch.bend.is_some() {
                let lasts = stretch.seconds(from_ticks(*next)) - stretch.seconds(from_ticks(*tick));
                let quarters = (next - tick) as f64 / TICKS_PER_QUARTER as f64;
                (lasts / quarters * 1e6 * to_f64(slower)).round() as i64
            } else {
                floor(Time::from_integer(60_000_000) / stretch.tempo * slower)
            };
            out.push((*tick, us as u32));
        }
    }
    out
}

/// How much longer a player makes a piece of a bar that lasts `seconds` (contract 0.10, D9). From rule
/// DDC 1 in Friberg, "Generative Rules for Music Performance" (1991).
fn contrast(seconds: f64) -> f64 {
    const CHANGES: [(f64, f64); 4] = [(0.03, 0.0), (0.2, -0.0165), (0.4, -0.0105), (0.6, 0.0)];
    let mut lines = CHANGES.windows(2);
    let line = lines.find(|line| (line[0].0..=line[1].0).contains(&seconds));
    line.map_or(0.0, |line| {
        let ((from, less), (to, more)) = (line[0], line[1]);
        less + (more - less) * (seconds - from) / (to - from)
    })
}

/// Where a note is struck, on any staff.
fn struck_ticks(piece: &Piece) -> Vec<i64> {
    let staves = piece.parts.iter().flat_map(|p| &p.staves);
    let mut struck = Vec::new();
    for voice in staves.flat_map(|s| &s.voices) {
        let starts = (0..voice.events.len()).filter(|&i| is_struck(&voice.events, i));
        struck.extend(starts.map(|i| to_ticks(voice.events[i].at.time)));
    }
    struck
}

/// `written` with a tempo for each piece of a bar between two places where a note starts, on any staff.
/// Long pieces go slower and short ones faster, so that the bar lasts as long as before. A bar whose
/// tempo is not steady, or with a fermata, is left alone (contract 0.10, D9).
fn with_contrast(clock: &Clock, written: Vec<(i64, u32)>) -> Vec<(i64, u32)> {
    let piece = clock.piece;
    let ritard = final_ritard(clock);
    let struck = struck_ticks(piece);
    let bars = piece.parts.first().and_then(|p| p.staves.first());
    let end = end_tick(piece);
    let mut out: BTreeMap<i64, u32> = written.into_iter().collect();
    for bar in bars.map_or(&[][..], |s| &s.bars) {
        if ritard.is_some_and(|r| bar.start >= r.from) {
            break;
        }
        let (from, to) = (
            to_ticks(bar.start),
            to_ticks(bar.start + bar.length).min(end),
        );
        let steady = clock.stretches.iter().all(|s| {
            let at = to_ticks(s.from);
            let bends = s.bend.is_some_and(|(until, _)| to_ticks(until) > from);
            at >= to || at <= from && !bends
        });
        if !steady || clock.holds.iter().any(|h| h.from < to && from < h.to) {
            continue;
        }
        let mut cuts: Vec<i64> = struck
            .iter()
            .copied()
            .filter(|tick| (from..to).contains(tick))
            .chain([from, to])
            .collect();
        cuts.sort_unstable();
        cuts.dedup();
        let tempo = clock.tempo(bar.start, false);
        let quarter = 60.0 / to_f64(tempo);
        let lasts = |a: i64, b: i64| (b - a) as f64 / TICKS_PER_QUARTER as f64 * quarter;
        let pieces: Vec<(i64, f64, f64)> = cuts
            .windows(2)
            .map(|cut| (cut[0], lasts(cut[0], cut[1])))
            .map(|(at, seconds)| (at, seconds, seconds + contrast(seconds)))
            .collect();
        let played: f64 = pieces.iter().map(|(_, _, played)| played).sum();
        let evenly = lasts(from, to) / played;
        let slower = |seconds: f64, played: f64| played * evenly / seconds;
        // Even notes stay as they are, to the last microsecond.
        if pieces
            .iter()
            .all(|&(_, s, p)| (slower(s, p) - 1.0).abs() < 1e-9)
        {
            continue;
        }
        for (at, seconds, played) in pieces {
            let us = quarter * 1e6 * slower(seconds, played);
            out.insert(at, us.round() as u32);
        }
        if to < end {
            out.entry(to).or_insert((quarter * 1e6).floor() as u32);
        }
    }
    if let Some((ritard, (last, arrives))) = ritard.and_then(|r| Some((r, r.bend?))) {
        let (from, to) = (to_ticks(ritard.from), to_ticks(last));
        let mut cuts: Vec<i64> = (from..to).step_by(THIRTY_SECOND as usize).collect();
        cuts.extend(struck.iter().filter(|tick| (from..to).contains(tick)));
        cuts.push(to);
        cuts.sort_unstable();
        cuts.dedup();
        for (tick, next) in cuts.iter().zip(&cuts[1..]) {
            out.insert(*tick, average(&ritard, *tick, *next));
        }
        out.insert(to, (60e6 / to_f64(arrives)).round() as u32);
    }
    let mut now = None;
    out.into_iter()
        .filter(|&(_, us)| now.replace(us) != Some(us))
        .collect()
}

/// How a piece of two bars or more with `final-rit on` ends in the performance (contract 0.10, D10, D16): over the bar before the
/// last one it slows down to three quarters of its tempo, along the curve of a `rit`, and the last bar
/// stays there. None when the writer says anything about the tempo in those two bars, with a fermata
/// too, or a `rit` or `accel` lasts until they begin (Q17) or longer.
fn final_ritard(clock: &Clock) -> Option<Stretch> {
    let piece = clock.piece;
    if !piece.final_rit {
        return None;
    }
    let bars = &piece.parts.first()?.staves.first()?.bars;
    let [.., slows, last] = bars.as_slice() else {
        return None;
    };
    let from = to_ticks(slows.start);
    let written = piece.tempo_changes.iter().any(|c| c.at >= slows.start);
    let bends = clock.stretches.iter().filter_map(|s| s.bend);
    let waits = clock.holds.iter().any(|h| h.to > from);
    if written || waits || bends.into_iter().any(|(to, _)| to >= slows.start) {
        return None;
    }
    let tempo = piece.tempo_at(slows.start);
    // No slower than MIDI can say.
    let arrives = (tempo * Time::new(3, 4)).max(Time::from_integer(4));
    Some(Stretch {
        from: slows.start,
        tempo,
        bend: Some((last.start, arrives)),
    })
}

/// The average tempo between two ticks of a bend, in whole microseconds per quarter note.
fn average(stretch: &Stretch, from: i64, to: i64) -> u32 {
    let lasts = stretch.seconds(from_ticks(to)) - stretch.seconds(from_ticks(from));
    let quarters = (to - from) as f64 / TICKS_PER_QUARTER as f64;
    (lasts / quarters * 1e6).round() as u32
}

fn to_f64(t: Time) -> f64 {
    *t.numer() as f64 / *t.denom() as f64
}

/// A place where everyone waits (contract 0.9, D12): from the last note that starts under a fermata to
/// where the held note ends, the piece goes `slower` times slower.
struct Hold {
    from: i64,
    to: i64,
    slower: Time,
}

/// The longest a quarter note can last in a MIDI file, in microseconds: 24 bits.
const LONGEST_QUARTER: i64 = 0xFF_FFFF;

/// Every hold of the piece, in order. A fermata makes the written note under it last twice as long,
/// but at most 2 seconds longer. Fermatas that end together make one hold, as long as the longest.
fn holds(piece: &Piece) -> Vec<Hold> {
    // Where each note that is struck starts, and each written note with a fermata: end, start.
    let (mut struck, mut held) = (Vec::new(), Vec::new());
    for staff in piece.parts.iter().flat_map(|p| &p.staves) {
        for events in staff.voices.iter().map(|v| &v.events) {
            for (i, event) in events.iter().enumerate() {
                let (at, length) = (event.at.time, event.kind.length());
                if is_struck(events, i) {
                    // An appoggiatura before it comes first, and takes its written time.
                    let long = i.checked_sub(1).and_then(|b| events[b].kind.as_grace());
                    let leans = long.filter(|(_, _, long)| *long);
                    let later =
                        leans.map_or(0, |(_, written, _)| appoggiatura_ticks(written, event));
                    struck.push(to_ticks(at) + later);
                }
                if event.kind.marks().contains(&Mark::Fermata) {
                    let last = event.kind.as_note_pieces();
                    let last = last.map_or(length, |(_, pieces)| pieces[pieces.len() - 1].value());
                    held.push((to_ticks(at + length), to_ticks(at + length - last)));
                }
            }
        }
    }
    if held.is_empty() {
        return Vec::new();
    }
    // The longest of those that end together comes first.
    held.sort_unstable();
    held.dedup_by_key(|(to, _)| *to);
    let stretches = piece.stretches();
    let mut out: Vec<Hold> = Vec::new();
    for (to, start) in held {
        let last = struck.iter().filter(|t| (start..to).contains(t)).max();
        let after = out.last().map_or(0, |h| h.to);
        let from = last.map_or(start, |t| *t).max(after);
        let (note, _) = seconds(&stretches, start, to);
        let (waits, slowest) = seconds(&stretches, from, to);
        // To a ten-thousandth, a half going up whatever the last bits are, and never slower than
        // MIDI can say.
        let slower = 1.0 + note.min(2.0) / waits;
        let most = slowest * Time::new(LONGEST_QUARTER, 60_000_000);
        out.push(Hold {
            from,
            to,
            slower: Time::new((slower * 1e4 + 0.5 + 1e-6).floor() as i64, 10_000)
                .min((most * 10_000).floor() / 10_000)
                .max(Time::from_integer(1)),
        });
    }
    out
}

/// The seconds between two ticks, without any hold, and the slowest tempo there.
fn seconds(stretches: &[Stretch], from: i64, to: i64) -> (f64, Time) {
    let (from, to) = (from_ticks(from), from_ticks(to));
    let mut total = 0.0;
    let mut slowest = None;
    for (i, stretch) in stretches.iter().enumerate() {
        let start = stretch.from.max(from);
        let end = stretches.get(i + 1).map_or(to, |next| next.from.min(to));
        if start < end {
            total += stretch.seconds(end) - stretch.seconds(start);
            let here = stretch.tempo_at(start).min(stretch.tempo_at(end));
            slowest = Some(slowest.map_or(here, |s: Time| s.min(here)));
        }
    }
    (total, slowest.unwrap_or(stretches[0].tempo))
}

/// The holds of a piece, and what they do to notes that go on at their usual speed while the rest
/// waits: grace notes, ornaments, and the lift at the end of a slur (contract 0.9, D12).
struct Clock<'a> {
    piece: &'a Piece,
    stretches: Vec<Stretch>,
    holds: Vec<Hold>,
}

impl Clock<'_> {
    fn new(piece: &Piece) -> Clock<'_> {
        Clock {
            piece,
            stretches: piece.stretches(),
            holds: holds(piece),
        }
    }

    fn slower(&self, here: impl Fn(&&Hold) -> bool) -> Time {
        let hold = self.holds.iter().find(here);
        hold.map_or(Time::from_integer(1), |h| h.slower)
    }

    /// The tempo of what starts at `time`, or with `ends` of what ends there, holds included.
    fn tempo(&self, time: Time, ends: bool) -> Time {
        let tick = to_ticks(time);
        if ends {
            self.piece.tempo_before(time) / self.slower(|h| h.from < tick && tick <= h.to)
        } else {
            self.piece.tempo_at(time) / self.slower(|h| h.from <= tick && tick < h.to)
        }
    }

    /// The seconds between two ticks, with every hold.
    fn seconds(&self, from: i64, to: i64) -> f64 {
        let waits = self.holds.iter().map(|h| {
            let (from, to) = (from.max(h.from), to.min(h.to));
            if from < to {
                let more = h.slower - 1;
                let more = *more.numer() as f64 / *more.denom() as f64;
                more * seconds(&self.stretches, from, to).0
            } else {
                0.0
            }
        });
        waits.fold(seconds(&self.stretches, from, to).0, |sum, s| sum + s)
    }

    /// How many ticks `lasts` seconds take when they end at `end`, whatever the tempo does there,
    /// rounded up (contract 0.9, D8, Q19).
    fn ticks_before(&self, end: i64, lasts: f64) -> i64 {
        // The last tick that is far enough from the end, whatever the last bits are.
        let (mut far, mut near) = (0, end);
        if self.seconds(far, end) < lasts - 1e-9 {
            return end;
        }
        while near - far > 1 {
            let middle = far + (near - far) / 2;
            if self.seconds(middle, end) < lasts - 1e-9 {
                near = middle;
            } else {
                far = middle;
            }
        }
        end - far
    }

    /// The tick as it would be if the holds were written out: every tick of a hold counts for
    /// `slower` of them.
    fn written_out(&self, tick: i64) -> Time {
        let more = self.holds.iter().map(|h| {
            let inside = (tick.min(h.to) - h.from).max(0);
            (h.slower - 1) * inside
        });
        more.fold(Time::from_integer(tick), |sum, m| sum + m)
    }

    /// The other way: the last tick that is not after `place`.
    fn tick_at(&self, place: Time) -> i64 {
        let mut before = Time::from_integer(0);
        for h in &self.holds {
            let length = h.slower * (h.to - h.from);
            if place - before <= Time::from_integer(h.from) {
                break;
            }
            if place - before <= Time::from_integer(h.from) + length {
                return h.from + floor((place - before - h.from) / h.slower);
            }
            before += length - (h.to - h.from);
        }
        floor(place - before)
    }
}

/// How long an appoggiatura sounds: its written length, whatever the tempo. `compile` keeps it
/// shorter than its note; in other Core IR it takes half of the first written piece.
fn appoggiatura_ticks(written: Duration, main: &Event) -> i64 {
    let ticks = to_ticks(written.value());
    if ticks < ticks_between(main.at.time, main.at.time + main.kind.length()) {
        ticks
    } else {
        first_piece(main) / 2
    }
}

/// The first written length of an event, in ticks.
fn first_piece(event: &Event) -> i64 {
    let first = event.kind.pieces().first().map(|d| d.value());
    let length = first.unwrap_or_else(|| event.kind.length());
    ticks_between(event.at.time, event.at.time + length)
}

/// Which sound of a piece: exactly what is written, or as a player gives it (contract 0.10, D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    Written,
    Performed,
}

/// The notes of the written sound, in track order, then time order.
pub fn notes(piece: &Piece) -> Vec<MidiNote> {
    notes_of(piece, Reading::Written)
}

/// The notes of one of the two sounds, in track order, then time order.
pub fn notes_of(piece: &Piece, reading: Reading) -> Vec<MidiNote> {
    let piece = &*piece.unfold();
    let Struck {
        notes,
        ornaments,
        ends,
        played,
        shared,
        rolled,
    } = struck_notes(piece, reading);
    let clock = Clock::new(piece);
    // Ornaments are worked out last, on what each note really sounds: after its grace notes, with
    // everything tied to it, and less what it gives to grace notes after it (contract 0.8, D3).
    let mut ornaments = ornaments.into_iter().peekable();
    let mut out: Vec<MidiNote> = Vec::new();
    // Where each key that two voices or both hands may strike is in `out`, by its part and start.
    let mut struck: BTreeMap<(usize, i64, u8), usize> = BTreeMap::new();
    for (index, note) in notes.into_iter().enumerate() {
        let first = out.len();
        match ornaments.next_if(|(at, _)| *at == index) {
            Some((_, ornament)) => {
                let end = ends.iter().find(|(at, _)| *at == index);
                let end = end.map_or(&[][..], |(_, notes)| notes);
                out.extend(expand(&clock, &note, ornament, end));
            }
            None => out.push(note),
        }
        // The notes of ornaments too, each by its own pitch (contract 0.10, D11).
        if reading == Reading::Performed {
            for note in &mut out[first..] {
                note.velocity = performed_loudness(note.velocity, note.key, played[index]);
            }
        }
        if let Some(part) = shared[index] {
            for note in out.split_off(first) {
                // A note of a rolled chord is struck where its chord is (contract 0.14, D1).
                let place = note.start - rolled[index];
                match struck.get(&(part, place, note.key)) {
                    Some(&at) => out[at] = together(&out[at], note),
                    None => {
                        struck.insert((part, place, note.key), out.len());
                        out.push(note);
                    }
                }
            }
        }
    }
    out
}

/// The one sound of a key that both voices of a staff, or both hands of a pianist, strike at one
/// moment: as long as the longer note, and as loud as the louder one (contract 0.12, D3, Q17).
fn together(one: &MidiNote, other: MidiNote) -> MidiNote {
    let start = one.start.min(other.start);
    let end = (one.start + one.length).max(other.start + other.length);
    MidiNote {
        start,
        length: end - start,
        velocity: one.velocity.max(other.velocity),
        events: one.events.iter().copied().chain(other.events).collect(),
        ..one.clone()
    }
}

/// How loud a player gives a note that is written as loud as `written` (contract 0.10, D7, D11):
/// one step more for every two semitones above C4 and one less for every two below, rounded toward
/// C4; and 8 steps less in a left hand `under` the melody (D8). Together they never take it below 30
/// or above 127. What is written softer than 30 stays as it is. In a cadenza
/// nothing is softer than 30 (contract 0.12, D16).
fn performed_loudness(written: u8, key: u8, played: Played) -> u8 {
    const SOFTEST: u8 = 30;
    if written < SOFTEST && !played.gesture {
        return written;
    }
    let higher = (i16::from(key) - 60) / 2;
    (i16::from(written) + higher - i16::from(played.softer)).clamp(SOFTEST.into(), 127) as u8
}

/// The notes an ornament plays in place of `note`, which they fill exactly. They keep their usual
/// speed through a hold, so there each takes fewer ticks: a trill goes on while the others wait. The
/// notes that `end` a trill are as long as its own (contract 0.12, D10).
fn expand(clock: &Clock, note: &MidiNote, ornament: Ornament, end: &[EndNote]) -> Vec<MidiNote> {
    let tempo = clock.piece.tempo_at(from_ticks(note.start));
    let start = clock.written_out(note.start);
    let until = note.start + note.length;
    let whole = floor(clock.written_out(until) - start);
    let main = note.key;
    let key = |p: Option<Pitch>| p.map_or(main, |p| p.midi() as u8);
    let (above, below) = (key(ornament.above), key(ornament.below));
    // The notes before the last, which all sound equally long, and that length in ticks.
    let (quick, each) = match ornament.sign {
        // D4: as quick as acciaccaturas, and together at most half of the note.
        Sign::Prall => (vec![main, above], acciaccatura_ticks(tempo, 2, whole)),
        Sign::Mordent => (vec![main, below], acciaccatura_ticks(tempo, 2, whole)),
        // D7: at trill speed, or four equal notes when there is no time for that.
        Sign::Turn => {
            let each = floor(tempo * TICKS_PER_QUARTER / 720).min(whole / 4);
            (vec![above, main, below], each)
        }
        // D6: as many equal notes as fit at 12 a second, ending on the main note, or on those that end it.
        Sign::Trill => {
            let more = end.len() as i64;
            let most = floor(Time::from_integer(whole * 720) / (tempo * TICKS_PER_QUARTER)) - more;
            let (first, second, count) = match clock.piece.ornaments {
                // Starts on the note above: an even number, at least 4.
                OrnamentStyle::Baroque => (above, main, (most / 2 * 2).max(4)),
                // Starts on the main note: an odd number, at least 3.
                OrnamentStyle::Modern => (main, above, ((most - 1) / 2 * 2 + 1).max(3)),
            };
            let quick = (0..count - 1)
                .map(|n| if n % 2 == 0 { first } else { second })
                .collect();
            (quick, whole / (count + more))
        }
    };
    // Too short to divide: the note alone.
    let (quick, end) = if each > 0 {
        (quick, end)
    } else {
        (Vec::new(), &[][..])
    };
    let last = (quick.len() + end.len()) as i64;
    let place = |n: i64| clock.tick_at(start + each * n);
    let own = quick.into_iter().chain([main]);
    own.map(|key| (key, note.events.clone()))
        .chain(end.iter().map(|n| (n.pitch.midi() as u8, vec![n.id])))
        .zip(0..)
        .map(|((key, events), n)| {
            let from = if n == 0 { note.start } else { place(n) };
            let to = if n == last { until } else { place(n + 1) };
            MidiNote {
                key,
                start: from,
                length: to - from,
                events,
                ..note.clone()
            }
        })
        .collect()
}

/// Every note as written, one for each printed note that is struck, with grace notes given their
/// time; and which of them, by index, have an ornament to be played in their place. The playground
/// times its marks by these, because an ornament is one note on the page (contract 0.8, D12).
pub fn written_notes(piece: &Piece) -> (Vec<MidiNote>, Vec<(usize, Ornament)>) {
    let piece = &*piece.unfold();
    let struck = struck_notes(piece, Reading::Written);
    (struck.notes, struck.ornaments)
}

/// One note for each printed note that is struck.
struct Struck {
    notes: Vec<MidiNote>,
    /// The notes an ornament is played for, as indexes into `notes`.
    ornaments: Vec<(usize, Ornament)>,
    /// The small notes that end a trill, by the index of its note.
    ends: Vec<(usize, Vec<EndNote>)>,
    /// For each note, what a player does with its loudness.
    played: Vec<Played>,
    /// For each note, its part, counted through the piece, if that has several voices or staves.
    shared: Vec<Option<usize>>,
    /// For each note, how much later than its chord it enters, when that is rolled; less than 0 before it.
    rolled: Vec<i64>,
}

/// What a player does with the loudness of a note.
#[derive(Debug, Clone, Copy, Default)]
struct Played {
    /// How much softer a left hand is that stays under the melody.
    softer: u8,
    /// It belongs to a cadenza (contract 0.12, D16).
    gesture: bool,
}

/// Whether what a pianist's left hand has printed at `time` stays under the melody (contract 0.10,
/// D8): the right hand has a note in the same bar, and the writer gives both the same dynamics.
fn under_the_melody(part: &Part, staff: usize, time: Time) -> bool {
    let [right, left] = part.staves.as_slice() else {
        return false;
    };
    let bar = left.bars.iter().rfind(|b| b.start <= time);
    let sounds_in = |from: Time, to: Time| {
        let mut events = right.voices.iter().flat_map(|v| &v.events);
        events.any(|e| {
            let (start, end) = (e.at.time, e.at.time + e.kind.length());
            e.kind.as_rest().is_none() && start < to && from < end
        })
    };
    staff == 1
        && bar.is_some_and(|b| sounds_in(b.start, b.start + b.length))
        && part.agree_at([0, 1], time)
}

fn struck_notes(piece: &Piece, reading: Reading) -> Struck {
    let clock = Clock::new(piece);
    let mut out: Vec<MidiNote> = Vec::new();
    let mut ornaments: Vec<(usize, Ornament)> = Vec::new();
    let mut ends_of: Vec<(usize, Vec<EndNote>)> = Vec::new();
    let mut played = Vec::new();
    let mut shared = Vec::new();
    let mut rolled = Vec::new();
    // Notes that end early (contract 0.9, D2, D8): the index into `out`, why, and how long the last
    // written piece sounds, which is the part that is shortened (D3).
    let mut early: Vec<(usize, Early, i64)> = Vec::new();
    for (i, part) in piece.parts.iter().enumerate() {
        let several = part.staves.iter().map(|s| s.voices.len()).sum::<usize>() > 1;
        for (si, staff) in part.staves.iter().enumerate() {
            for voice in &staff.voices {
                let slurred = slurred(&staff.slurs, &voice.events);
                let shapes = Shapes::of(piece, part, si, voice);
                // True while a tie holds a note with a tenuto.
                let mut held_tenuto = false;
                let mut held_marcato = false;
                // Notes tied into the next event, as indexes into `out`: that event's note of the
                // same key goes on sounding instead of starting again.
                let mut open: Vec<(u8, usize)> = Vec::new();
                // Grace notes waiting for the note they belong to (contract 0.7, D6).
                let mut graces: Vec<(Pitch, Option<Duration>, u32)> = Vec::new();
                // The event before this one: its notes, as indexes into `out` (none for a rest),
                // and how long it sounds after its own grace notes, in ticks.
                let mut before: Option<(Vec<usize>, i64)> = None;
                for (n, (event, slurred)) in voice.events.iter().zip(slurred).enumerate() {
                    if let Some((pitch, written, long)) = event.kind.as_grace() {
                        graces.push((pitch, long.then_some(written), event.id));
                        continue;
                    }
                    // A chord is one note for each of its pitches, all starting together.
                    let pitches: Vec<(Pitch, bool)> = match event.kind.as_chord() {
                        Some((notes, _)) => notes.iter().map(|n| (n.pitch, n.tie_next)).collect(),
                        None => event
                            .kind
                            .as_note()
                            .map(|(p, _)| {
                                let tie =
                                    matches!(event.kind, EventKind::Note { tie_next: true, .. });
                                (p, tie)
                            })
                            .into_iter()
                            .collect(),
                    };
                    // Grace notes take the dynamic of their main note, but not its marks.
                    let written = velocity_at(part.loudness_at(si, event.at.time));
                    let shaped = shapes.at(event.at.time, written);
                    let (level, gesture) = match reading {
                        Reading::Written => (i16::from(written), false),
                        Reading::Performed => (shaped.level, shaped.gesture),
                    };
                    let mut start = to_ticks(event.at.time);
                    let ends = staff.sounds_until(voice, n);
                    let mut length = ticks_between(event.at.time, ends);
                    let modern = piece.ornaments == OrnamentStyle::Modern
                        && !matches!(graces.first(), Some((_, Some(_), _)));
                    let count = graces.len() as i64;
                    let marks = event.kind.marks();
                    let is_open = |p: &Pitch| open.iter().any(|(k, _)| *k == p.midi() as u8);
                    // How many notes of a rolled chord enter before its highest: what a tie holds is
                    // not struck (contract 0.14, D1).
                    let lower = match marks.contains(&Mark::Arpeggio) {
                        true => pitches.iter().filter(|(p, _)| !is_open(p)).count() as i64 - 1,
                        false => 0,
                    }
                    .max(0);
                    // Grace notes before the beat start, and the note before them ends, while the old
                    // tempo still holds; on the beat the new one does (contract 0.9, D11).
                    let (tempo_before, tempo_here) = (
                        clock.tempo(event.at.time, true),
                        clock.tempo(event.at.time, false),
                    );
                    // Before the beat, if the event before has time to give: when the grace notes
                    // would round to nothing, they are played on the beat (Q13).
                    let lender = before
                        .take()
                        .filter(|_| modern && count + lower > 0)
                        .map(|(notes, sounds)| {
                            let each = acciaccatura_ticks(tempo_before, count + lower, sounds);
                            (notes, each)
                        })
                        .filter(|&(_, each)| each > 0);
                    // How much later each next note of a rolled chord enters, and where the first does.
                    let mut roll = (0, 0);
                    if let Some((notes, each)) = lender {
                        roll = (each, -lower * each);
                        // Before the beat: the grace notes end where this note starts, and the
                        // event before them makes room. A rest gives up its silence.
                        let given = (count + lower) * each;
                        for index in notes {
                            // What is tied into a rolled chord sounds on.
                            if lower > 0 && open.iter().any(|(_, at)| *at == index) {
                                continue;
                            }
                            out[index].length -= given;
                            for (_, _, last) in early.iter_mut().filter(|(at, _, _)| *at == index) {
                                *last -= given;
                            }
                        }
                        for (j, (pitch, _, id)) in graces.drain(..).enumerate() {
                            out.push(MidiNote {
                                track: part.id.clone(),
                                channel: midi_channel(i),
                                key: pitch.midi() as u8,
                                start: start - given + j as i64 * each,
                                length: each,
                                velocity: level.clamp(1, 127) as u8,
                                events: vec![id],
                            });
                        }
                    } else if !graces.is_empty() {
                        // On the beat: the grace notes take their time from the start of this
                        // note, which then sounds that much later and shorter.
                        let each = match graces[0].1 {
                            Some(written) => appoggiatura_ticks(written, event),
                            None => acciaccatura_ticks(tempo_here, count, first_piece(event)),
                        };
                        for (j, (pitch, _, id)) in graces.drain(..).enumerate() {
                            out.push(MidiNote {
                                track: part.id.clone(),
                                channel: midi_channel(i),
                                key: pitch.midi() as u8,
                                start: start + j as i64 * each,
                                length: each,
                                velocity: level.clamp(1, 127) as u8,
                                events: vec![id],
                            });
                        }
                        start += count * each;
                        length -= count * each;
                    }
                    let velocity = loudness(level, marks, slurred.softer);
                    let mut next_open = Vec::new();
                    let mut sounding = Vec::new();
                    let mut tied_on = Vec::new();
                    let is_held = pitches
                        .iter()
                        .all(|(p, _)| open.iter().any(|(k, _)| *k == p.midi() as u8));
                    held_tenuto = marks.contains(&Mark::Tenuto) || (held_tenuto && is_held);
                    held_marcato = marks.contains(&Mark::Marcato) || (held_marcato && is_held);
                    let why = match marks.iter().find(|m| m.at_end() && m.is_touch()) {
                        // Dots under a slur mean portato on paper (D8).
                        Some(Mark::Staccato) if slurred.inside => Some(Early::Mark(Mark::Portato)),
                        Some(&mark) => Some(Early::Mark(mark)),
                        // A marcato is short too, unless the note is held long (contract 0.13, D10).
                        None if held_marcato && !held_tenuto && !marks.contains(&Mark::Fermata) => {
                            Some(Early::Mark(Mark::Marcato))
                        }
                        // The hand lifts at the end of a slur, unless the last note is held long.
                        None if slurred.last && !held_tenuto => Some(Early::Lift),
                        // Between plain notes a player leaves a gap, as large as at the end of a
                        // slur (contract 0.10, D6).
                        None if reading == Reading::Performed
                            && !slurred.inside
                            && !held_tenuto
                            && !marks.contains(&Mark::Fermata) =>
                        {
                            Some(Early::Lift)
                        }
                        None => None,
                    };
                    if lower > 0 && roll.0 == 0 {
                        // On the beat: all enter in the first half of what sounds of the chord.
                        let sounds = first_piece(event) - (start - to_ticks(event.at.time));
                        let sounds = match why {
                            Some(Early::Mark(mark)) if pitches.iter().any(|(_, tie)| !tie) => {
                                kept_of(mark, sounds)
                            }
                            _ => sounds,
                        };
                        roll.0 = acciaccatura_ticks(tempo_here, lower, sounds);
                    }
                    let mut enters = roll.1;
                    let mut latest = 0;
                    for (pitch, tie_next) in pitches {
                        let key = pitch.midi() as u8;
                        let index = match open.iter().find(|(k, _)| *k == key) {
                            // A tied note is one sound as long as all its pieces.
                            Some(&(_, index)) => {
                                out[index].length += length;
                                out[index].events.push(event.id);
                                index
                            }
                            None => {
                                out.push(MidiNote {
                                    track: part.id.clone(),
                                    channel: midi_channel(i),
                                    key,
                                    start: start + enters,
                                    length: length - enters,
                                    velocity,
                                    events: vec![event.id],
                                });
                                rolled.resize(out.len() - 1, 0);
                                rolled.push(enters);
                                latest = latest.max(enters);
                                enters += roll.0;
                                out.len() - 1
                            }
                        };
                        sounding.push(index);
                        if tie_next {
                            tied_on.push(index);
                            next_open.push((key, index));
                        }
                    }
                    if let Some(why) = why {
                        let last = event.kind.as_note_pieces().map_or_else(
                            || event.kind.length(),
                            |(_, pieces)| pieces[pieces.len() - 1].value(),
                        );
                        // What sounds on to the end of a free bar was not written.
                        let more = ticks_between(event.at.time + event.kind.length(), ends);
                        let last = ticks_between(ends - last, ends).min(length - more);
                        // What a tie holds on into the next chord does not lift.
                        let lifted = sounding.iter().filter(|index| !tied_on.contains(index));
                        early.extend(lifted.map(|&index| (index, why, last)));
                    }
                    // A chord's notes are stored low to high, and its highest is decorated (D3).
                    if let (Some((ornament, _)), Some(&index)) =
                        (event.kind.as_ornament(), sounding.last())
                    {
                        ornaments.push((index, ornament));
                    }
                    // The end of a trill, which may have come here through ties.
                    let end = voice.trill_end(event.id);
                    let trills = ornaments.iter().rev().map(|(at, _)| *at);
                    if let Some(at) = trills
                        .filter(|_| !end.is_empty())
                        .find(|at| sounding.contains(at))
                    {
                        ends_of.push((at, end.to_vec()));
                    }
                    // Its grace notes too (contract 0.10, D11).
                    let softer =
                        reading == Reading::Performed && under_the_melody(part, si, event.at.time);
                    let softer = if softer {
                        shapes.under(event.at.time)
                    } else {
                        0
                    };
                    played.resize(out.len(), Played { softer, gesture });
                    shared.resize(out.len(), several.then_some(i));
                    rolled.resize(out.len(), 0);
                    open = next_open;
                    // In a free bar there may be nothing between its end and the next note (contract
                    // 0.12, D6).
                    let next = voice.events.get(n + 1).map_or(ends, |e| e.at.time);
                    before = Some(match ticks_between(ends, next) {
                        0 => (sounding, length - latest),
                        empty => (Vec::new(), empty),
                    });
                }
            }
        }
    }
    // What is left is rounded down to a whole tick but never to nothing: half for staccato, three
    // quarters for portato (contract 0.9, D2) and marcato, a quarter for staccatissimo (0.13, D10). At the end of a slur a quarter goes, but at most 1/8
    // of a second (D8), and the same of a plain note in a performance (contract 0.10, D6). Grace
    // notes of the next note may have taken the whole of a short last piece already.
    for (index, why, last) in early.into_iter().filter(|&(_, _, last)| last > 0) {
        let kept = match why {
            Early::Mark(mark) => kept_of(mark, last),
            Early::Lift => {
                let end = out[index].start + out[index].length;
                (last * 3 / 4).max(last - clock.ticks_before(end, 0.125))
            }
        };
        out[index].length -= last - kept.max(1);
    }
    Struck {
        notes: out,
        ornaments,
        ends: ends_of,
        played,
        shared,
        rolled,
    }
}

/// What is left of a note, or of its last written piece, with this mark.
fn kept_of(mark: Mark, last: i64) -> i64 {
    match mark {
        Mark::Staccato => last / 2,
        Mark::Staccatissimo => last / 4,
        Mark::Portato | Mark::Marcato => last * 3 / 4,
        _ => last,
    }
}

/// Why a note ends early.
#[derive(Clone, Copy)]
enum Early {
    /// Staccato, staccatissimo, portato or marcato.
    Mark(Mark),
    /// The end of a slur, or a plain note in a performance.
    Lift,
}

/// What a slur does to one event (contract 0.9, D8).
#[derive(Clone, Copy, Default)]
struct Slurred {
    /// It is under a slur, its two ends included.
    inside: bool,
    /// It is where the slur ends.
    last: bool,
    /// It is the second note of a slur of exactly two.
    softer: bool,
}

/// What the slurs of a staff do to each of its events.
fn slurred(slurs: &[Slur], events: &[Event]) -> Vec<Slurred> {
    let mut out = vec![Slurred::default(); events.len()];
    let place = |id| events.iter().position(|e| e.id == id);
    for slur in slurs {
        let (Some(first), Some(last)) = (place(slur.first), place(slur.last)) else {
            continue;
        };
        for event in &mut out[first..=last] {
            event.inside = true;
        }
        out[last].last = true;
        // Everything a tie holds is one note.
        let struck: Vec<usize> = (first..=last).filter(|&i| is_struck(events, i)).collect();
        if let [_, second] = struck[..] {
            out[second].softer = true;
        }
    }
    out
}

/// The MIDI loudness on the way between two dynamics, rounded down (contract 0.9, D6).
fn velocity_at(l: Loudness) -> u8 {
    let [from, to] = [l.from, l.to].map(|level| i64::from(velocity_of(level)));
    let now = Time::from_integer(from) + l.done * (to - from);
    now.floor().to_integer() as u8
}

/// The loudness of a note with `marks` where a plain one has `level` (contract 0.9, D2), a little
/// `softer` as the second of two under a slur (D8).
fn loudness(level: i16, marks: &[Mark], softer: bool) -> u8 {
    let more: i16 = marks
        .iter()
        .map(|m| match m {
            Mark::Tenuto => 8,
            Mark::Accent => 16,
            Mark::Marcato => 24,
            Mark::Sforzando => 32,
            _ => 0,
        })
        .sum();
    let less = if softer { 8 } else { 0 };
    (level + more - less).clamp(1, 127) as u8
}

/// How long each of `count` acciaccaturas sounds, in ticks (contract 0.7, D6): 1/16 of a second,
/// which at `tempo` quarter notes per minute is exactly `tempo` ticks (960 per quarter); but a
/// group never takes more than half of the note it takes its time from, `first_piece` ticks
/// long. Rounded down to a whole tick.
pub fn acciaccatura_ticks(tempo: Time, count: i64, first_piece: i64) -> i64 {
    let each = floor(tempo * TICKS_PER_QUARTER / 960);
    let half = first_piece / 2;
    if count * each > half {
        half / count
    } else {
        each
    }
}

/// The tick at which the file ends: the end of the last bar, so a rest at the end is heard (T8).
pub fn end_tick(piece: &Piece) -> i64 {
    let piece = &*piece.unfold();
    piece
        .parts
        .iter()
        .flat_map(|p| &p.staves)
        .flat_map(|s| &s.bars)
        .map(|b| to_ticks(b.start + b.length))
        .max()
        .unwrap_or(0)
}

/// Where the pedal of a part goes down and comes up, in ticks (contract 0.12, D5). One that nothing
/// lifts comes up where the file ends.
fn pedal_ticks(piece: &Piece, part: &Part) -> Vec<(i64, i64)> {
    let up = |p: &Pedal| p.up.map_or_else(|| end_tick(piece), to_ticks);
    part.pedals
        .iter()
        .map(|p| (to_ticks(p.down), up(p)))
        .collect()
}

/// A readable dump of the file's musical content, for snapshots.
pub fn dump(piece: &Piece) -> String {
    let piece = &*piece.unfold();
    let mut s = format!("ticks-per-quarter {TICKS_PER_QUARTER}\n");
    for (tick, us) in tempo_track(piece, Reading::Written) {
        // The first one reads as it did when a piece had only one.
        s.push_str(&match tick {
            0 => format!("tempo-us-per-quarter {us}\n"),
            _ => format!("tempo-us-per-quarter {us} from {tick}\n"),
        });
    }
    for (i, part) in piece.parts.iter().enumerate() {
        s.push_str(&format!(
            "track {} channel {} program {}\n",
            part.id,
            midi_channel(i) + 1,
            part.instrument.midi_program
        ));
    }
    for n in notes(piece) {
        // Only a loudness of its own is shown, so what is plain reads as it always did.
        let velocity = match n.velocity {
            PLAIN => String::new(),
            v => format!(" velocity {v}"),
        };
        s.push_str(&format!(
            "note {} key {} start {} length {}{velocity}\n",
            n.track, n.key, n.start, n.length
        ));
    }
    for part in &piece.parts {
        for (down, up) in pedal_ticks(piece, part) {
            s.push_str(&format!("pedal {} down {down} up {up}\n", part.id));
        }
    }
    s.push_str(&format!("end {}\n", end_tick(piece)));
    s
}

/// Writes the Standard MIDI File of one of the two sounds.
pub fn write(piece: &Piece, reading: Reading) -> Vec<u8> {
    let piece = &*piece.unfold();
    let mut tracks: Vec<Vec<u8>> = Vec::new();

    // Track 0: the tempos and the first time signature.
    let mut conductor = Vec::new();
    let push_tempo = |track: &mut Vec<u8>, delta: i64, us: u32| {
        let bytes = [(us >> 16) as u8, (us >> 8) as u8, us as u8];
        push_meta(track, delta as u32, 0x51, &bytes);
    };
    let mut tempos = tempo_track(piece, reading).into_iter();
    if let Some((_, us)) = tempos.next() {
        push_tempo(&mut conductor, 0, us);
    }
    if let Some(bar) = piece
        .parts
        .first()
        .and_then(|p| p.staves.first())
        .and_then(|s| s.bars.first())
    {
        let dd = bar.time.unit.trailing_zeros() as u8;
        push_meta(&mut conductor, 0, 0x58, &[bar.time.beats, dd, 24, 8]);
    }
    // Every track ends with the score, not with its last note.
    let end = end_tick(piece);
    let mut now = 0;
    for (tick, us) in tempos {
        push_tempo(&mut conductor, tick - now, us);
        now = tick;
    }
    push_meta(&mut conductor, (end - now) as u32, 0x2F, &[]);
    tracks.push(conductor);

    let all = notes_of(piece, reading);
    for (i, part) in piece.parts.iter().enumerate() {
        let channel = midi_channel(i);
        // (tick, order, status, key, velocity). At one moment old notes end, the pedal comes up, it goes
        // down, and new notes start.
        let mut events: Vec<(i64, u8, u8, u8, u8)> = Vec::new();
        for n in all.iter().filter(|n| n.track == part.id) {
            events.push((n.start, 3, 0x90 | channel, n.key, n.velocity));
            events.push((n.start + n.length, 0, 0x80 | channel, n.key, 0));
        }
        for (down, up) in pedal_ticks(piece, part) {
            events.push((down, 2, 0xB0 | channel, HOLD_PEDAL, 127));
            events.push((up, 1, 0xB0 | channel, HOLD_PEDAL, 0));
        }
        events.sort();
        let mut track = Vec::new();
        push_meta(&mut track, 0, 0x03, part.id.as_bytes());
        push_vlq(&mut track, 0);
        track.extend_from_slice(&[
            0xC0 | channel,
            part.instrument.midi_program.saturating_sub(1),
        ]);
        let mut last = 0i64;
        for (tick, _, status, key, velocity) in events {
            push_vlq(&mut track, (tick - last) as u32);
            track.extend_from_slice(&[status, key, velocity]);
            last = tick;
        }
        push_meta(&mut track, (end - last) as u32, 0x2F, &[]);
        tracks.push(track);
    }

    let mut file = Vec::new();
    file.extend_from_slice(b"MThd");
    file.extend_from_slice(&6u32.to_be_bytes());
    file.extend_from_slice(&1u16.to_be_bytes());
    file.extend_from_slice(&(tracks.len() as u16).to_be_bytes());
    file.extend_from_slice(&(TICKS_PER_QUARTER as u16).to_be_bytes());
    for t in tracks {
        file.extend_from_slice(b"MTrk");
        file.extend_from_slice(&(t.len() as u32).to_be_bytes());
        file.extend_from_slice(&t);
    }
    file
}

fn push_meta(track: &mut Vec<u8>, delta: u32, kind: u8, data: &[u8]) {
    push_vlq(track, delta);
    track.extend_from_slice(&[0xFF, kind]);
    push_vlq(track, data.len() as u32);
    track.extend_from_slice(data);
}

/// MIDI's variable-length quantity: 7 bits per byte, high bit set on all but the last.
fn push_vlq(out: &mut Vec<u8>, mut value: u32) {
    let mut bytes = vec![(value & 0x7F) as u8];
    value >>= 7;
    while value > 0 {
        bytes.push(((value & 0x7F) as u8) | 0x80);
        value >>= 7;
    }
    bytes.reverse();
    out.extend_from_slice(&bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vlq() {
        let enc = |v| {
            let mut o = Vec::new();
            push_vlq(&mut o, v);
            o
        };
        assert_eq!(enc(0), vec![0x00]);
        assert_eq!(enc(0x7F), vec![0x7F]);
        assert_eq!(enc(0x80), vec![0x81, 0x00]);
        assert_eq!(enc(3840), vec![0x9E, 0x00]);
    }

    const RIGHT: Played = Played {
        softer: 0,
        gesture: false,
    };
    const LEFT: Played = Played {
        softer: 8,
        gesture: false,
    };

    #[test]
    fn high_notes_are_louder() {
        // One semitone makes no difference, on either side of C4.
        let steps: Vec<u8> = [57, 58, 59, 60, 61, 62, 63]
            .map(|key| performed_loudness(80, key, RIGHT))
            .into();
        assert_eq!(steps, vec![79, 79, 80, 80, 80, 81, 81]);
        assert_eq!(performed_loudness(30, 21, LEFT), 30);
        assert_eq!(performed_loudness(127, 108, RIGHT), 127);
        // The limits hold for the sum of the rules.
        assert_eq!(performed_loudness(127, 108, LEFT), 127);
        // The second of two slurred notes at `ppp` is written at 22.
        assert_eq!(performed_loudness(22, 21, LEFT), 22);
        assert_eq!(performed_loudness(22, 108, RIGHT), 22);
    }
}
