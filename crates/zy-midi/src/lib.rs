//! The sound reading: lowers a Core IR `Piece` to a Standard MIDI File (format 1).
//!
//! 960 ticks per quarter note, so every planned length lands on a whole tick.
//! Track 0 holds the tempo and time signature; each part gets its own track,
//! named after the part, on its own channel, with its General MIDI program.

use zy_ir::{
    Duration, Event, EventKind, Level, Loudness, Mark, Ornament, OrnamentStyle, Piece, Pitch, Sign,
    Slur, Time, is_struck, midi_channel,
};

pub const TICKS_PER_QUARTER: i64 = 960;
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
}

fn to_ticks(t: Time) -> i64 {
    let ticks = t * 4 * TICKS_PER_QUARTER;
    assert!(ticks.is_integer(), "time {t} does not land on a whole tick");
    ticks.to_integer()
}

fn from_ticks(ticks: i64) -> Time {
    Time::new(ticks, 4 * TICKS_PER_QUARTER)
}

fn floor(t: Time) -> i64 {
    t.floor().to_integer()
}

/// The tempo track: each tempo with the tick it starts at, in whole microseconds per quarter note,
/// the first one at 0. What starts before the next tempo keeps its own (contract 0.9, D10, D14).
/// A `rit` or `accel` has a tempo for every thirty-second note, each the average of the curve there.
pub fn tempo_track(piece: &Piece) -> Vec<(i64, u32)> {
    let micros = |tempo: Time| floor(Time::from_integer(60_000_000) / tempo) as u32;
    let mut out: Vec<(i64, u32)> = Vec::new();
    for stretch in piece.stretches() {
        let from = to_ticks(stretch.from);
        // Where two stretches start in one place, the later one counts.
        out.pop_if(|(tick, _)| *tick == from);
        let Some((to, _)) = stretch.bend else {
            out.push((from, micros(stretch.tempo)));
            continue;
        };
        let to = to_ticks(to);
        for tick in (from..to).step_by(TICKS_PER_QUARTER as usize / 8) {
            let next = to.min(tick + TICKS_PER_QUARTER / 8);
            let lasts = stretch.seconds(from_ticks(next)) - stretch.seconds(from_ticks(tick));
            let quarters = (next - tick) as f64 / TICKS_PER_QUARTER as f64;
            out.push((tick, (lasts / quarters * 1e6).round() as u32));
        }
    }
    // The last bend may end with the piece.
    let end = to_ticks(piece.length());
    out.retain(|(tick, _)| *tick < end || *tick == 0);
    out
}

/// The notes the MIDI file will contain, in track order, then time order.
pub fn notes(piece: &Piece) -> Vec<MidiNote> {
    let (struck, ornaments) = written_notes(piece);
    // Ornaments are worked out last, on what each note really sounds: after its grace notes, with
    // everything tied to it, and less what it gives to grace notes after it (contract 0.8, D3).
    let mut ornaments = ornaments.into_iter().peekable();
    let mut out = Vec::new();
    for (index, note) in struck.into_iter().enumerate() {
        match ornaments.next_if(|(at, _)| *at == index) {
            Some((_, ornament)) => out.extend(expand(
                piece.tempo_at(from_ticks(note.start)),
                piece.ornaments,
                &note,
                ornament,
            )),
            None => out.push(note),
        }
    }
    out
}

/// The notes an ornament plays in place of `note`, which they fill exactly.
fn expand(tempo: Time, style: OrnamentStyle, note: &MidiNote, ornament: Ornament) -> Vec<MidiNote> {
    let main = note.key;
    let key = |p: Option<Pitch>| p.map_or(main, |p| p.midi() as u8);
    let (above, below) = (key(ornament.above), key(ornament.below));
    // The notes before the last, which all sound equally long, and that length in ticks.
    let (quick, each) = match ornament.sign {
        // D4: as quick as acciaccaturas, and together at most half of the note.
        Sign::Prall => (vec![main, above], acciaccatura_ticks(tempo, 2, note.length)),
        Sign::Mordent => (vec![main, below], acciaccatura_ticks(tempo, 2, note.length)),
        // D7: at trill speed, or four equal notes when there is no time for that.
        Sign::Turn => {
            let each = floor(tempo * TICKS_PER_QUARTER / 720).min(note.length / 4);
            (vec![above, main, below], each)
        }
        // D6: as many equal notes as fit at 12 a second, ending on the main note.
        Sign::Trill => {
            let most = floor(Time::from_integer(note.length * 720) / (tempo * TICKS_PER_QUARTER));
            let (first, second, count) = match style {
                // Starts on the note above: an even number, at least 4.
                OrnamentStyle::Baroque => (above, main, (most / 2 * 2).max(4)),
                // Starts on the main note: an odd number, at least 3.
                OrnamentStyle::Modern => (main, above, ((most - 1) / 2 * 2 + 1).max(3)),
            };
            let quick = (0..count - 1)
                .map(|n| if n % 2 == 0 { first } else { second })
                .collect();
            (quick, note.length / count)
        }
    };
    // Too short to divide: the note alone.
    let quick = if each > 0 { quick } else { Vec::new() };
    let last = note.length - each * quick.len() as i64;
    let mut start = note.start;
    quick
        .into_iter()
        .map(|key| (key, each))
        .chain([(main, last)])
        .map(|(key, length)| {
            let played = MidiNote {
                key,
                start,
                length,
                ..note.clone()
            };
            start += length;
            played
        })
        .collect()
}

/// Every note as written, one for each printed note that is struck, with grace notes given their
/// time; and which of them, by index, have an ornament to be played in their place. The playground
/// times its marks by these, because an ornament is one note on the page (contract 0.8, D12).
pub fn written_notes(piece: &Piece) -> (Vec<MidiNote>, Vec<(usize, Ornament)>) {
    let mut out: Vec<MidiNote> = Vec::new();
    let mut ornaments = Vec::new();
    // Notes that end early (contract 0.9, D2, D8): the index into `out`, why, and how long the last
    // written piece sounds, which is the part that is shortened (D3).
    let mut early: Vec<(usize, Early, i64)> = Vec::new();
    for (i, part) in piece.parts.iter().enumerate() {
        for (si, staff) in part.staves.iter().enumerate() {
            for voice in &staff.voices {
                let slurred = slurred(&staff.slurs, &voice.events);
                // True while a tie holds a note with a tenuto.
                let mut held_tenuto = false;
                // Notes tied into the next event, as indexes into `out`: that event's note of the
                // same key goes on sounding instead of starting again.
                let mut open: Vec<(u8, usize)> = Vec::new();
                // Grace notes waiting for the note they belong to (contract 0.7, D6).
                let mut graces: Vec<(Pitch, Option<Duration>)> = Vec::new();
                // The event before this one: its notes, as indexes into `out` (none for a rest),
                // and how long it sounds after its own grace notes, in ticks.
                let mut before: Option<(Vec<usize>, i64)> = None;
                for (event, slurred) in voice.events.iter().zip(slurred) {
                    if let Some((pitch, written, long)) = event.kind.as_grace() {
                        graces.push((pitch, long.then_some(written)));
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
                    let level = velocity_at(part.loudness_at(si, event.at.time));
                    let mut start = to_ticks(event.at.time);
                    let mut length = to_ticks(event.kind.length());
                    let modern = piece.ornaments == OrnamentStyle::Modern
                        && !matches!(graces.first(), Some((_, Some(_))));
                    let count = graces.len() as i64;
                    // Grace notes before the beat start, and the note before them ends, while the old
                    // tempo still holds; on the beat the new one does (contract 0.9, D11).
                    let (tempo_before, tempo_here) = (
                        piece.tempo_before(event.at.time),
                        piece.tempo_at(event.at.time),
                    );
                    // Before the beat, if the event before has time to give: when the grace notes
                    // would round to nothing, they are played on the beat (Q13).
                    let lender = before
                        .take()
                        .filter(|_| modern && count > 0)
                        .map(|(notes, sounds)| {
                            (notes, acciaccatura_ticks(tempo_before, count, sounds))
                        })
                        .filter(|&(_, each)| each > 0);
                    if let Some((notes, each)) = lender {
                        // Before the beat: the grace notes end where this note starts, and the
                        // event before them makes room. A rest gives up its silence.
                        for index in notes {
                            out[index].length -= count * each;
                            for (_, _, last) in early.iter_mut().filter(|(at, _, _)| *at == index) {
                                *last -= count * each;
                            }
                        }
                        for (j, (pitch, _)) in graces.drain(..).enumerate() {
                            out.push(MidiNote {
                                track: part.id.clone(),
                                channel: midi_channel(i),
                                key: pitch.midi() as u8,
                                start: start - (count - j as i64) * each,
                                length: each,
                                velocity: level,
                            });
                        }
                    } else if !graces.is_empty() {
                        // On the beat: the grace notes take their time from the start of this
                        // note, which then sounds that much later and shorter.
                        let first_piece = match (event.kind.as_chord(), event.kind.as_note_pieces())
                        {
                            (Some((_, written)), _) => to_ticks(written.value()),
                            (None, Some((_, pieces))) => to_ticks(pieces[0].value()),
                            (None, None) => length,
                        };
                        let each = match graces[0].1 {
                            // An appoggiatura sounds its written length, whatever the tempo.
                            // `compile` keeps it shorter than its note; other Core IR is capped.
                            Some(written) if to_ticks(written.value()) < length => {
                                to_ticks(written.value())
                            }
                            Some(_) => first_piece / 2,
                            None => acciaccatura_ticks(tempo_here, count, first_piece),
                        };
                        for (j, (pitch, _)) in graces.drain(..).enumerate() {
                            out.push(MidiNote {
                                track: part.id.clone(),
                                channel: midi_channel(i),
                                key: pitch.midi() as u8,
                                start: start + j as i64 * each,
                                length: each,
                                velocity: level,
                            });
                        }
                        start += count * each;
                        length -= count * each;
                    }
                    let marks = event.kind.marks();
                    let velocity = loudness(level, marks, slurred.softer);
                    let mut next_open = Vec::new();
                    let mut sounding = Vec::new();
                    let mut tied_on = Vec::new();
                    let is_held = pitches
                        .iter()
                        .all(|(p, _)| open.iter().any(|(k, _)| *k == p.midi() as u8));
                    held_tenuto = marks.contains(&Mark::Tenuto) || (held_tenuto && is_held);
                    for (pitch, tie_next) in pitches {
                        let key = pitch.midi() as u8;
                        let index = match open.iter().find(|(k, _)| *k == key) {
                            // A tied note is one sound as long as all its pieces.
                            Some(&(_, index)) => {
                                out[index].length += length;
                                index
                            }
                            None => {
                                out.push(MidiNote {
                                    track: part.id.clone(),
                                    channel: midi_channel(i),
                                    key,
                                    start,
                                    length,
                                    velocity,
                                });
                                out.len() - 1
                            }
                        };
                        sounding.push(index);
                        if tie_next {
                            tied_on.push(index);
                            next_open.push((key, index));
                        }
                    }
                    let why = match marks.iter().find(|m| m.at_end()) {
                        // Dots under a slur mean portato on paper (D8).
                        Some(Mark::Staccato) if slurred.inside => Some(Early::Mark(Mark::Portato)),
                        Some(&mark) => Some(Early::Mark(mark)),
                        // The hand lifts at the end of a slur, unless the last note is held long.
                        None if slurred.last && !held_tenuto => {
                            let end = event.at.time + event.kind.length();
                            Some(Early::Lift(piece.tempo_before(end)))
                        }
                        None => None,
                    };
                    if let Some(why) = why {
                        let last = event.kind.as_note_pieces().map_or(length, |(_, pieces)| {
                            to_ticks(pieces[pieces.len() - 1].value()).min(length)
                        });
                        // What a tie holds on into the next chord does not lift.
                        let ends = sounding.iter().filter(|index| !tied_on.contains(index));
                        early.extend(ends.map(|&index| (index, why, last)));
                    }
                    // A chord's notes are stored low to high, and its highest is decorated (D3).
                    if let (Some((ornament, _)), Some(&index)) =
                        (event.kind.as_ornament(), sounding.last())
                    {
                        ornaments.push((index, ornament));
                    }
                    open = next_open;
                    before = Some((sounding, length));
                }
            }
        }
    }
    // Grace notes of the next note may have taken the whole of a short last piece already.
    for (index, why, last) in early.into_iter().filter(|&(_, _, last)| last > 0) {
        out[index].length -= last - shortened(why, last);
    }
    (out, ornaments)
}

/// Why a note ends early.
#[derive(Clone, Copy)]
enum Early {
    /// Staccato or portato.
    Mark(Mark),
    /// The end of a slur, at this many quarter notes a minute.
    Lift(Time),
}

/// What is left of `ticks`, rounded down to a whole tick but never to nothing: half for staccato,
/// three quarters for portato (contract 0.9, D2). At the end of a slur a quarter goes, but at most
/// 1/8 of a second (D8), which at `tempo` quarter notes a minute is `2 * tempo` ticks.
fn shortened(why: Early, ticks: i64) -> i64 {
    match why {
        Early::Mark(Mark::Staccato) => ticks / 2,
        Early::Mark(Mark::Portato) => ticks * 3 / 4,
        Early::Mark(_) => ticks,
        Early::Lift(tempo) => (ticks * 3 / 4).max(floor(Time::from_integer(ticks) - tempo * 2)),
    }
    .max(1)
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
fn loudness(level: u8, marks: &[Mark], softer: bool) -> u8 {
    let more: u8 = marks
        .iter()
        .map(|m| match m {
            Mark::Tenuto => 8,
            Mark::Accent => 16,
            Mark::Sforzando => 32,
            _ => 0,
        })
        .sum();
    let less = if softer { 8 } else { 0 };
    (level + more - less).min(127)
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
    piece
        .parts
        .iter()
        .flat_map(|p| &p.staves)
        .flat_map(|s| &s.bars)
        .map(|b| to_ticks(b.start + b.length))
        .max()
        .unwrap_or(0)
}

/// A readable dump of the file's musical content, for snapshots.
pub fn dump(piece: &Piece) -> String {
    let mut s = format!("ticks-per-quarter {TICKS_PER_QUARTER}\n");
    for (tick, us) in tempo_track(piece) {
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
    s.push_str(&format!("end {}\n", end_tick(piece)));
    s
}

/// Writes the Standard MIDI File.
pub fn write(piece: &Piece) -> Vec<u8> {
    let mut tracks: Vec<Vec<u8>> = Vec::new();

    // Track 0: the tempos and the first time signature.
    let mut conductor = Vec::new();
    let push_tempo = |track: &mut Vec<u8>, delta: i64, us: u32| {
        let bytes = [(us >> 16) as u8, (us >> 8) as u8, us as u8];
        push_meta(track, delta as u32, 0x51, &bytes);
    };
    let mut tempos = tempo_track(piece).into_iter();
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

    let all = notes(piece);
    for (i, part) in piece.parts.iter().enumerate() {
        let channel = midi_channel(i);
        let mut events: Vec<(i64, u8, u8, u8, u8)> = Vec::new(); // (tick, order, status, key, velocity): note-offs sort before note-ons
        for n in all.iter().filter(|n| n.track == part.id) {
            events.push((n.start, 1, 0x90 | channel, n.key, n.velocity));
            events.push((n.start + n.length, 0, 0x80 | channel, n.key, 0));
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
}
