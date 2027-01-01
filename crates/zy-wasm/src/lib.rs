//! The browser build of `compile` (decided November 30, Q7).
//!
//! A thin adapter outside the core: plain WebAssembly exports, wrapped by the
//! hand-written `zhiyin.mjs`. The source goes in as UTF-8 bytes; the result
//! comes back as one JSON document (`musicxml`, `diagnostics`, whether there is a
//! MIDI file, and `timeline`: where in the source each sound comes from, for the
//! playground's highlighter) plus the bytes of the two MIDI files, as written and as performed
//! (contract 0.10, D4). `./verify` layer 10 requires every
//! output to be byte-identical to `zy build`.
//!
//! Protocol, as used by `zhiyin.mjs`:
//! 1. `zy_alloc(len)` returns a buffer; JavaScript writes the source into it.
//! 2. `zy_compile(ptr, len)` compiles it and keeps the result.
//! 3. `zy_free(ptr, len)` releases the source buffer.
//! 4. `zy_result_json_ptr/len`, `zy_result_midi_ptr/len` and `zy_result_performance_ptr/len`
//!    locate the result, which stays valid until the next `zy_compile`.
//!
//! Swap condition (spec): when the JavaScript interface grows beyond `compile`,
//! replace this crate and `zhiyin.mjs` with generated glue.

use std::cell::RefCell;
use std::collections::HashMap;
use zy_ir::{Duration, EventKind, Span, Time};

thread_local! {
    /// The last result: the JSON document, and the bytes of the two MIDI files, if any.
    static RESULT: RefCell<[Vec<u8>; 3]> =
        const { RefCell::new([Vec::new(), Vec::new(), Vec::new()]) };
}

/// A stretch of the source that sounds: bytes `from..to`, from `start` until `end`, in quarter notes.
#[derive(serde::Serialize)]
struct Sounding {
    start: f64,
    end: f64,
    from: u32,
    to: u32,
    /// Counted from the top of the score.
    staff: usize,
    /// 0, or 1 for the lower of two voices on that staff.
    voice: usize,
    /// A grace note has its true time; the notes around it have the times they are written with.
    /// While a grace note sounds, it is the only one its voice sounds.
    grace: bool,
    /// Which of `Timeline::bars` it is in.
    bar: usize,
}

/// A bar each time it is played (contract 0.13, D5), from `start` until `end`, in quarter notes.
#[derive(serde::Serialize)]
struct PlayedBar {
    start: f64,
    end: f64,
    /// Which bar of the score it is, from 0: each part of a bar that a repeat sign cuts is one.
    printed: usize,
    /// Its number, or 0 for the upbeat.
    number: u32,
    /// Which time it is played, from 1.
    pass: u32,
}

/// From `start`, in quarter notes, which is at `seconds`, a quarter note lasts `quarter` seconds.
#[derive(serde::Serialize)]
struct TempoPoint {
    start: f64,
    seconds: f64,
    quarter: f64,
}

/// The tempo track of the performance, which is what plays (contract 0.10, D15), with the seconds worked out.
fn tempo_points(piece: &zy_ir::Piece) -> Vec<TempoPoint> {
    let mut points: Vec<TempoPoint> = Vec::new();
    for (tick, us) in zy_midi::tempo_track(piece, zy_midi::Reading::Performed) {
        let start = tick as f64 / zy_midi::TICKS_PER_QUARTER as f64;
        let seconds = points
            .last()
            .map_or(0.0, |p| p.seconds + (start - p.start) * p.quarter);
        points.push(TempoPoint {
            start,
            seconds,
            quarter: f64::from(us) / 1e6,
        });
    }
    points
}

/// One note of the performance, found in its MIDI file by when it is struck and released, its channel
/// and its key, and the words of `Timeline::notes` it sounds (contract 0.11, D9).
#[derive(serde::Serialize)]
struct Struck {
    tick: i64,
    end: i64,
    channel: u8,
    key: u8,
    words: Vec<usize>,
}

/// Which source text sounds when.
#[derive(serde::Serialize)]
struct Timeline {
    /// Seconds per quarter note at the start, as the MIDI file has it (whole microseconds).
    quarter: f64,
    /// Every tempo of the piece, the first one included, in order (contract 0.9, D16).
    tempos: Vec<TempoPoint>,
    /// In the order they sound.
    bars: Vec<PlayedBar>,
    /// A word that is played again is there again.
    notes: Vec<Sounding>,
    struck: Vec<Struck>,
}

/// The words of a tied note, `C4/8~ | C/2`, each with its own length. They are one event in the
/// Core IR, whose `src` is the first word, but the score prints a note for each. None when the
/// words do not add up to the event exactly.
///
/// A note of a run states no length: it is one printed note, whatever its length is.
fn tied_words(source: &str, first: Span, pieces: &[Duration]) -> Option<Vec<(Time, Span)>> {
    let mut words: Vec<(Option<Time>, bool, Span)> = Vec::new();
    let mut span = first;
    let mut carried = None;
    // The braces open where the word stands, and whether each is a run's.
    let mut braces: Vec<bool> = Vec::new();
    let line_start = source[..first.start as usize]
        .rfind('\n')
        .map_or(0, |n| n + 1);
    follow_braces(&source[line_start..first.start as usize], &mut braces);
    loop {
        let in_run = braces.contains(&true);
        let word = source.get(span.start as usize..span.end as usize)?;
        if let Some((_, after)) = word.split_once('/') {
            let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let base: i64 = after[..digits].parse().ok().filter(|&n| n > 0)?;
            let dots = after[digits..].chars().take_while(|&c| c == '.').count() as u32;
            let halves = 2_i64.checked_pow(dots)?;
            carried = Some(Time::new(2 * halves - 1, base.checked_mul(halves)?));
        }
        words.push((carried, in_run, span));
        if !word.contains('~') {
            break;
        }
        let rest = &source[span.end as usize..];
        let line = rest.lines().next()?;
        // What may stand between the two: a barline, a brace, `(`, a dynamic, `triplet {`. The words
        // of a new tempo, or for the player, may look like notes, so what is in quotes is passed over.
        let mut quoted = false;
        let mut apart = |c: char| {
            quoted ^= c == '"';
            quoted || c == '"' || c.is_whitespace() || "|{}()".contains(c)
        };
        let next = line
            .split(&mut apart)
            .find(|word| word.starts_with(|c: char| ('A'..='G').contains(&c)))?;
        let between = next.as_ptr() as usize - rest.as_ptr() as usize;
        follow_braces(&rest[..between], &mut braces);
        let start = span.end + between as u32;
        let end = next.len() as u32;
        span = Span {
            start,
            end: start + end,
        };
    }
    // Words before the first written length all have the one carried into the tie. The notes of a run
    // take a printed note each, so what is left for those words is found by trying.
    let zero = Time::from_integer(0);
    let walk = |share: Time| -> Option<Vec<(Time, Span)>> {
        let mut pieces = pieces.iter();
        let mut out = Vec::new();
        for &(value, in_run, span) in &words {
            // More than one piece where a barline cuts the word.
            let (mut printed, mut sounds) = (zero, zero);
            let whole = value.unwrap_or(share);
            loop {
                let piece = pieces.next()?;
                printed += piece.printed();
                sounds += piece.value();
                if in_run || printed >= whole {
                    break;
                }
            }
            if !in_run && printed != whole {
                return None;
            }
            out.push((sounds, span));
        }
        pieces.next().is_none().then_some(out)
    };
    if words
        .iter()
        .all(|(value, in_run, _)| *in_run || value.is_some())
    {
        return walk(zero);
    }
    let mut shares = Vec::new();
    for from in 0..pieces.len() {
        let mut share = zero;
        for piece in &pieces[from..] {
            share += piece.printed();
            shares.push(share);
        }
    }
    shares.into_iter().find_map(walk)
}

/// Goes through `text` and keeps which braces are open: for each, whether it is a run's.
fn follow_braces(text: &str, open: &mut Vec<bool>) {
    let mut from = 0;
    for (at, c) in text.char_indices() {
        match c {
            '{' => {
                let mut before = text[from..at].split_whitespace().rev();
                before.next(); // the run's length
                open.push(before.next() == Some("run"));
            }
            '}' => {
                open.pop();
            }
            _ => continue,
        }
        from = at + 1;
    }
}

/// When each grace note sounds, in ticks (start, length), in the order the events are written:
/// the sound reading decides that, so it is read off its notes, before it plays the ornaments.
fn grace_times(piece: &zy_ir::Piece) -> Vec<(i64, i64)> {
    let (notes, _) = zy_midi::written_notes(piece);
    let mut heard = notes.iter();
    let mut graces = Vec::new();
    let staves = piece.parts.iter().flat_map(|p| &p.staves);
    for voice in staves.flat_map(|s| &s.voices) {
        // The keys tied into the next event: they go on sounding, so the file has no new note.
        let mut open: Vec<i32> = Vec::new();
        for event in &voice.events {
            if event.kind.as_grace().is_some() {
                graces.extend(heard.next().map(|n| (n.start, n.length)));
                continue;
            }
            let pitches: Vec<(i32, bool)> = match &event.kind {
                EventKind::Note {
                    pitch, tie_next, ..
                } => vec![(pitch.midi(), *tie_next)],
                EventKind::Chord { notes, .. } => {
                    notes.iter().map(|n| (n.pitch.midi(), n.tie_next)).collect()
                }
                _ => Vec::new(),
            };
            for _ in pitches.iter().filter(|(key, _)| !open.contains(key)) {
                heard.next();
            }
            open = pitches.iter().filter(|p| p.1).map(|p| p.0).collect();
        }
    }
    graces
}

/// The words of one voice in the order played: when each starts, how long it lasts, where it is in the text.
///
/// They are read from the piece as written, where the words of a tie follow each other, and then placed:
/// what comes next in the sound, such as a second ending, need not be next in the text.
fn placed_words(
    source: &str,
    voice: &zy_ir::Voice,
    bars: &[(Time, Time, Time)],
) -> Vec<(Time, Time, Span)> {
    let mut words = Vec::new();
    for e in voice.events.iter().filter(|e| e.kind.as_grace().is_none()) {
        let (Some(src), None) = (e.src, e.kind.as_rest()) else {
            continue;
        };
        let pieces = e.kind.as_note_pieces();
        let tied = pieces.and_then(|(_, pieces)| tied_words(source, src, &pieces));
        let mut at = e.at.time;
        for (length, src) in tied.unwrap_or_else(|| vec![(e.kind.length(), src)]) {
            words.push((at, length, src));
            at += length;
        }
    }
    let here = |&(from, to, now): &(Time, Time, Time)| {
        let first = words.partition_point(|w| w.0 < from);
        let last = words.partition_point(|w| w.0 < to);
        let words = words[first..last].iter();
        words.map(move |&(at, length, src)| (at - from + now, length, src))
    };
    bars.iter().flat_map(here).collect()
}

fn timeline(source: &str, piece: &zy_ir::Piece) -> Timeline {
    let quarters = |t: Time| *t.numer() as f64 * 4.0 / *t.denom() as f64;
    let printed = piece;
    let staff = printed.parts.iter().flat_map(|p| &p.staves).next();
    let score = staff.map_or(&[][..], |s| &s.bars);
    // Each bar played: from where to where it is written, and when it starts.
    let mut places: Vec<(Time, Time, Time)> = Vec::new();
    let mut bars = Vec::new();
    let mut now = Time::from_integer(0);
    for played in printed.play_order() {
        let bar = &score[played.bar];
        places.push((bar.start, bar.end(), now));
        bars.push(PlayedBar {
            start: quarters(now),
            end: quarters(now + bar.length),
            printed: played.bar,
            number: bar.number,
            pass: played.pass,
        });
        now += bar.length;
    }
    let bar_of = |at: Time| places.partition_point(|p| p.2 <= at).max(1) - 1;
    // Its times are those of the sound, in which a repeated bar comes twice (contract 0.13, D5).
    let piece = &*piece.unfold();
    let in_quarters = |ticks: i64| ticks as f64 / zy_midi::TICKS_PER_QUARTER as f64;
    let mut graces = grace_times(piece).into_iter();
    let written = zy_midi::notes_of(piece, zy_midi::Reading::Written);
    let mut notes = Vec::new();
    // The words of each event, by its id.
    let mut words_of: HashMap<u32, Vec<usize>> = HashMap::new();
    let on_page = printed.parts.iter().flat_map(|p| &p.staves);
    let staves = piece.parts.iter().flat_map(|p| &p.staves).zip(on_page);
    for (staff, (s, on_page)) in staves.enumerate() {
        let placed: Vec<_> = (on_page.voices.iter())
            .map(|v| placed_words(source, v, &places))
            .collect();
        let voices = s.voices.iter().enumerate();
        let events = voices.flat_map(|(n, v)| (0..v.events.len()).map(move |i| (n, v, i)));
        for (voice, v, i) in events {
            let e = &v.events[i];
            let time = e.kind.as_grace().and_then(|_| graces.next());
            let (Some(src), None) = (e.src, e.kind.as_rest()) else {
                continue;
            };
            let first = notes.len();
            if let Some((start, length)) = time {
                words_of.insert(e.id, vec![first]);
                notes.push(Sounding {
                    start: in_quarters(start),
                    end: in_quarters(start + length),
                    from: src.start,
                    to: src.end,
                    staff,
                    voice,
                    grace: true,
                    bar: bar_of(e.at.time),
                });
                continue;
            }
            let length = e.kind.length();
            let ends_at = e.at.time + length;
            let words = &placed[voice];
            let first_word = words.partition_point(|w| w.0 < e.at.time);
            let last_word = words.partition_point(|w| w.0 < ends_at);
            let words = words[first_word..last_word].iter();
            let mut words: Vec<(Time, Span)> = words.map(|w| (w.1, w.2)).collect();
            if words.is_empty() {
                words.push((length, src));
            }
            let mut at = e.at.time;
            // In a free bar the last word may sound for longer than is written.
            if let Some((last, _)) = words.last_mut() {
                *last += s.sounds_until(v, i) - at - length;
            }
            for (length, src) in words {
                notes.push(Sounding {
                    start: quarters(at),
                    end: quarters(at + length),
                    from: src.start,
                    to: src.end,
                    staff,
                    voice,
                    grace: false,
                    bar: bar_of(at),
                });
                at += length;
            }
            words_of.insert(e.id, (first..notes.len()).collect());
            // The small notes that end its trill, which take its last moments.
            // Another voice may strike the same key then: the two are one sound, as long as the longer.
            let ends: Vec<(&zy_ir::EndNote, f64, f64)> = v
                .trill_end(e.id)
                .iter()
                .filter_map(|end| {
                    let sound = written.iter().find(|n| n.events.contains(&end.id))?;
                    let start = in_quarters(sound.start);
                    Some((end, start, in_quarters(sound.start + sound.length)))
                })
                .collect();
            for (nth, &(end, start, until)) in ends.iter().enumerate() {
                let Some(src) = end.src else {
                    continue;
                };
                // A tied note so short that they begin before it keeps its place in the score.
                if nth == 0
                    && let Some(main) = notes.last_mut()
                    && main.start < start
                {
                    main.end = start;
                }
                let next = ends.get(nth + 1).map_or(quarters(at), |next| next.1);
                words_of.insert(end.id, vec![notes.len()]);
                notes.push(Sounding {
                    start,
                    end: until.min(next),
                    from: src.start,
                    to: src.end,
                    staff,
                    voice,
                    grace: true,
                    bar: places.partition_point(|p| p.2 < ends_at) - 1,
                });
            }
        }
    }
    let performed = zy_midi::notes_of(piece, zy_midi::Reading::Performed);
    let struck = performed.into_iter().map(|n| Struck {
        tick: n.start,
        end: n.start + n.length,
        channel: n.channel,
        key: n.key,
        words: n
            .events
            .iter()
            .flat_map(|id| words_of.get(id).into_iter().flatten().copied())
            .collect(),
    });
    let struck = struck.collect();
    let tempos = tempo_points(piece);
    Timeline {
        quarter: tempos[0].quarter,
        tempos,
        bars,
        notes,
        struck,
    }
}

/// What the wrapper reads: the JSON document, and the two MIDI files if there are any.
pub struct Parts {
    pub json: Vec<u8>,
    pub midi: Option<Vec<u8>>,
    pub performance: Option<Vec<u8>>,
}

/// Compiles `source` into what the wrapper reads.
/// `midi` in the JSON says whether there are MIDI files, since an empty buffer is ambiguous.
/// Serialised from the diagnostics themselves (not through `serde_json::Value`, which
/// sorts keys), so each diagnostic keeps the field order of `diagnostics.json`.
pub fn compile_to_parts(source: &str) -> Parts {
    #[derive(serde::Serialize)]
    struct Result<'a> {
        musicxml: &'a Option<String>,
        midi: bool,
        diagnostics: &'a [zhiyin::Diagnostic],
        timeline: Option<Timeline>,
    }
    let out = zhiyin::compile(source);
    let json = serde_json::to_vec(&Result {
        musicxml: &out.musicxml,
        midi: out.midi.is_some(),
        diagnostics: &out.diagnostics,
        timeline: out.ir.as_ref().map(|p| timeline(source, p)),
    })
    .expect("the result always serialises");
    Parts {
        json,
        midi: out.midi,
        performance: out.performance,
    }
}

/// Returns a buffer of `len` bytes for the caller to fill.
#[unsafe(no_mangle)]
pub extern "C" fn zy_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len);
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// Releases a buffer from `zy_alloc`.
///
/// # Safety
/// `ptr` must come from `zy_alloc(len)` with the same `len`, and not be freed twice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zy_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len) });
}

/// Compiles the UTF-8 source at `ptr..ptr+len` and keeps the result.
///
/// # Safety
/// `ptr..ptr+len` must be readable memory, such as a buffer from `zy_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zy_compile(ptr: *const u8, len: usize) {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let source = String::from_utf8_lossy(bytes);
    let parts = compile_to_parts(&source);
    let [midi, performance] = [parts.midi, parts.performance].map(Option::unwrap_or_default);
    RESULT.with(|r| *r.borrow_mut() = [parts.json, midi, performance]);
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_json_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow()[0].as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_json_len() -> usize {
    RESULT.with(|r| r.borrow()[0].len())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_midi_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow()[1].as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_midi_len() -> usize {
    RESULT.with(|r| r.borrow()[1].len())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_performance_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow()[2].as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn zy_result_performance_len() -> usize {
    RESULT.with(|r| r.borrow()[2].len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_carries_all_three_fields() {
        let Parts { json, midi, .. } = compile_to_parts("melody: C4/1\n");
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert!(v["musicxml"].as_str().unwrap().contains("<score-partwise"));
        assert_eq!(v["midi"], true);
        assert_eq!(v["diagnostics"], serde_json::json!([]));
        assert_eq!(midi, zhiyin::compile("melody: C4/1\n").midi);
    }

    /// The keys struck and the words each one sounds.
    fn struck(source: &str) -> Vec<(u64, Vec<String>)> {
        let Parts { json, .. } = compile_to_parts(source);
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        let word = |i: &serde_json::Value| {
            let n = &v["timeline"]["notes"][i.as_u64().unwrap() as usize];
            let at = |k: &str| n[k].as_u64().unwrap() as usize;
            source[at("from")..at("to")].to_string()
        };
        let notes = v["timeline"]["struck"].as_array().unwrap().iter();
        notes
            .map(|n| {
                let words = n["words"].as_array().unwrap().iter().map(word).collect();
                (n["key"].as_u64().unwrap(), words)
            })
            .collect()
    }

    #[test]
    fn the_end_of_a_trill_has_words_and_times_of_its_own() {
        let source = "tempo 60\nmelody: F5/4!tr~ F/4 trill-end { E5 G } G/2\n";
        let json = compile_to_parts(source).json;
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        let notes: Vec<(String, f64, f64, bool)> = v["timeline"]["notes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| {
                let at = |k: &str| n[k].as_u64().unwrap() as usize;
                let time = |k: &str| n[k].as_f64().unwrap();
                let word = source[at("from")..at("to")].to_string();
                (word, time("start"), time("end"), n["grace"] == true)
            })
            .collect();
        let (e, g) = (2.0 - 2.0 / 12.0, 2.0 - 1.0 / 12.0);
        let word = |w: &str, from, to, grace| (w.to_string(), from, to, grace);
        assert_eq!(
            notes,
            [
                word("F5/4!tr~", 0.0, 1.0, false),
                word("F/4", 1.0, e, false),
                word("E5", e, g, true),
                word("G", g, 2.0, true),
                word("G/2", 2.0, 4.0, false),
            ]
        );
        let last = struck("melody: F5/2!tr trill-end { E5 F } G/2\n");
        let words: Vec<&str> = last.iter().rev().take(4).map(|n| n.1[0].as_str()).collect();
        assert_eq!(words, ["G/2", "F", "E5", "F5/2!tr"]);
    }

    #[test]
    fn each_struck_note_knows_its_words() {
        let words = |w: &[&str]| w.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        // The same key in both hands at once is one note with the words of both (0.12, Q17); a tie is
        // one note of two words.
        let piano = "part pno piano\npno.rh: C4/2 E~ | E/1\npno.lh: C4/1 | [C3 E3]/1\n";
        assert_eq!(
            struck(piano),
            [
                (60, words(&["C4/2", "C4/1"])),
                (64, words(&["E~", "E/1"])),
                (48, words(&["[C3 E3]/1"])),
                (52, words(&["[C3 E3]/1"])),
            ]
        );
        // A grace note has its own word; every note of an ornament has its note's.
        let line = struck("melody: acciaccatura { D5 } C5/2 E!prall\n");
        assert_eq!(line[0], (74, words(&["D5"])));
        assert_eq!(line[1], (72, words(&["C5/2"])));
        assert_eq!(line.len(), 5);
        assert!(line[2..].iter().all(|n| n.1 == ["E!prall"]));
    }

    #[test]
    fn the_timeline_says_which_text_sounds_when() {
        let source = "tempo 90\nmelody: C4/4 r [E4 G4]/2 | D/1\n";
        let Parts { json, .. } = compile_to_parts(source);
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert_eq!(v["timeline"]["quarter"], 0.666666);
        let notes: Vec<(f64, f64, &str)> = v["timeline"]["notes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| {
                let at = |k: &str| n[k].as_u64().unwrap() as usize;
                let time = |k: &str| n[k].as_f64().unwrap();
                (time("start"), time("end"), &source[at("from")..at("to")])
            })
            .collect();
        assert_eq!(
            notes,
            [
                (0.0, 1.0, "C4/4"),
                (2.0, 4.0, "[E4 G4]/2"),
                (4.0, 8.0, "D/1")
            ]
        );
    }

    #[test]
    fn the_timeline_has_every_tempo_with_its_seconds() {
        // Contract 0.9, 052d: two quarters at 120, then a quarter note a second, for all staves.
        let points = |source: &str| -> Vec<(f64, f64, f64)> {
            let v: serde_json::Value =
                serde_json::from_slice(&compile_to_parts(source).json).unwrap();
            let tempos = v["timeline"]["tempos"].as_array().unwrap().iter();
            let number = |t: &serde_json::Value, k: &str| t[k].as_f64().unwrap();
            tempos
                .map(|t| {
                    (
                        number(t, "start"),
                        number(t, "seconds"),
                        number(t, "quarter"),
                    )
                })
                .collect()
        };
        assert_eq!(
            points("melody: C5/2 tempo 60 D | tempo 8=60 E5/1\n"),
            [(0.0, 0.0, 0.5), (2.0, 1.0, 1.0), (4.0, 3.0, 2.0)]
        );
        assert_eq!(
            points("tempo 4.=60\nmelody: C5/1\n"),
            [(0.0, 0.0, 0.666666)]
        );
        // 053a: a tempo for each thirty-second note of the `rit`, slower and slower, then the first
        // one again. The B starts 3.678 seconds in, and the last bar 4.368.
        let bent = points("melody: C5/4 D E F | rit { E5/4 D C5 B4 } | a-tempo C5/1\n");
        assert_eq!(bent.len(), 1 + 32 + 1);
        assert!(bent[1..33].windows(2).all(|w| w[0].2 < w[1].2));
        let seconds = |start: f64| bent.iter().find(|p| p.0 == start).unwrap().1;
        assert!((seconds(4.0) - 2.0).abs() < 0.0005);
        assert!((seconds(7.0) - 3.678).abs() < 0.0005);
        assert!((seconds(8.0) - 4.368).abs() < 0.0005);
        assert_eq!(bent[33].2, 0.5);
        // 054b: the left hand's last quarter waits for the held note, 2 seconds more.
        assert_eq!(
            points("part pno piano\npno.rh: C5/1!fermata | D5/1\npno.lh: C3/4 D E F | G3/1\n"),
            [(0.0, 0.0, 0.5), (3.0, 1.5, 2.5), (4.0, 4.0, 0.5)]
        );
    }

    #[test]
    fn the_timeline_has_the_seconds_of_the_performance() {
        // Contract 0.10, D9, 061b: two eighths go a little faster than the three quarters after them,
        // and the bar lasts 2 seconds as before.
        let source = "melody: C4/8 C C/4 C C | C/1\n";
        let v: serde_json::Value = serde_json::from_slice(&compile_to_parts(source).json).unwrap();
        let tempos = v["timeline"]["tempos"].as_array().unwrap();
        let seconds = |start: f64| {
            let point = tempos.iter().find(|t| t["start"] == start).unwrap();
            point["seconds"].as_f64().unwrap()
        };
        for (start, wanted) in [(1.0, 0.481), (4.0, 2.0)] {
            assert!((seconds(start) - wanted).abs() < 0.0006, "{start}");
        }
        // D10, 062a: eight bars slow down over the seventh, and the last one stays slow.
        let long = "final-rit on\nmelody: C4/1 | C | C | C | C | C | C | C\n";
        let v: serde_json::Value = serde_json::from_slice(&compile_to_parts(long).json).unwrap();
        let slowing = v["timeline"]["tempos"].as_array().unwrap();
        let last = slowing.last().unwrap();
        assert_eq!(last["start"], 28.0);
        assert!((last["seconds"].as_f64().unwrap() - 14.270).abs() < 0.0006);
        assert_eq!(last["quarter"], 0.666667);
        // What the page shows is what it plays: the tempos of `performance`.
        let piece = zhiyin::compile(source).ir.unwrap();
        let track = zy_midi::tempo_track(&piece, zy_midi::Reading::Performed);
        assert_eq!(tempos.len(), track.len());
    }

    #[test]
    fn each_word_of_a_tied_note_has_its_own_time() {
        let source = "melody: C4/4 D/4.~ D/8 E/4~ | E/2 F~ | F/2. G/4\n";
        let Parts { json, .. } = compile_to_parts(source);
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        let words: Vec<(f64, f64, &str)> = v["timeline"]["notes"]
            .as_array()
            .unwrap_or_else(|| panic!("{v}"))
            .iter()
            .map(|n| {
                let at = |k: &str| n[k].as_u64().unwrap() as usize;
                let time = |k: &str| n[k].as_f64().unwrap();
                (time("start"), time("end"), &source[at("from")..at("to")])
            })
            .collect();
        assert_eq!(
            words,
            [
                (0.0, 1.0, "C4/4"),
                (1.0, 2.5, "D/4.~"),
                (2.5, 3.0, "D/8"),
                (3.0, 4.0, "E/4~"),
                (4.0, 6.0, "E/2"),
                (6.0, 8.0, "F~"),
                (8.0, 11.0, "F/2."),
                (11.0, 12.0, "G/4"),
            ]
        );
    }

    #[test]
    fn a_tie_goes_on_past_a_brace() {
        let words = |source: &str| -> Vec<(f64, f64, String)> {
            let v: serde_json::Value =
                serde_json::from_slice(&compile_to_parts(source).json).unwrap();
            let notes = v["timeline"]["notes"].as_array().unwrap().iter();
            let at = |n: &serde_json::Value, k: &str| n[k].as_u64().unwrap() as usize;
            let time = |n: &serde_json::Value, k: &str| n[k].as_f64().unwrap();
            notes
                .map(|n| {
                    let word = source[at(n, "from")..at(n, "to")].to_string();
                    (time(n, "start"), time(n, "end"), word)
                })
                .collect()
        };
        let tied = words("melody: r/8 triplet { C5/4 E/8~ } dim { E/4 F/8~ } F G\n");
        let times: Vec<_> = tied.iter().map(|(a, b, w)| (*a, *b, w.as_str())).collect();
        assert_eq!(
            times,
            [
                (0.5, 7.0 / 6.0, "C5/4"),
                (7.0 / 6.0, 1.5, "E/8~"),
                (1.5, 2.5, "E/4"),
                (2.5, 3.0, "F/8~"),
                (3.0, 3.5, "F"),
                (3.5, 4.0, "G"),
            ]
        );
        // Into a run and out of it: its notes have a length of their own.
        let tied = words("melody: C5/4~ run 1/2 { C D E F~ } F/4\n");
        let times: Vec<_> = tied.iter().map(|(a, b, w)| (*a, *b, w.as_str())).collect();
        assert_eq!(
            times,
            [
                (0.0, 1.0, "C5/4~"),
                (1.0, 1.5, "C"),
                (1.5, 2.0, "D"),
                (2.0, 2.5, "E"),
                (2.5, 3.0, "F~"),
                (3.0, 4.0, "F/4"),
            ]
        );
    }

    #[test]
    fn words_in_quotes_are_no_notes_of_a_tie() {
        let words = |source: &str| -> Vec<String> {
            let v: serde_json::Value =
                serde_json::from_slice(&compile_to_parts(source).json).unwrap();
            let notes = v["timeline"]["notes"].as_array().unwrap().iter();
            let at = |n: &serde_json::Value, k: &str| n[k].as_u64().unwrap() as usize;
            let word = |n| source[at(n, "from")..at(n, "to")].to_string();
            notes.map(word).collect()
        };
        for source in [
            "melody: C5/1~ | C/2 D | \"dolce\" E/1\n",
            "melody: C5/1~ | \"Come prima\" C/2 D | E/1\n",
            "melody: C5/1~ | tempo 4=90 \"Con brio\" C/2 D | \"E F\" E/1\n",
        ] {
            assert_eq!(words(source), ["C5/1~", "C/2", "D", "E/1"], "{source}");
        }
    }

    #[test]
    fn a_repeated_bar_is_there_each_time_it_is_played() {
        let source = "melody: |: D5/2 E~ | ending 1 { E/2 F :| } ending 2 { E/4 G D/2 }\n";
        let v: serde_json::Value = serde_json::from_slice(&compile_to_parts(source).json).unwrap();
        let number = |t: &serde_json::Value, k: &str| t[k].as_u64().unwrap();
        let bars = v["timeline"]["bars"].as_array().unwrap().iter();
        let bars: Vec<_> = bars
            .map(|b| {
                (
                    b["start"].as_f64().unwrap(),
                    number(b, "number"),
                    number(b, "pass"),
                )
            })
            .collect();
        assert_eq!(bars, [(0.0, 1, 1), (4.0, 2, 1), (8.0, 1, 2), (12.0, 3, 1)]);
        // The tie goes on to the first word of the second ending, which is not the next in the text.
        let notes = v["timeline"]["notes"].as_array().unwrap().iter();
        let words: Vec<_> = notes
            .map(|n| {
                let word = &source[number(n, "from") as usize..number(n, "to") as usize];
                (n["start"].as_f64().unwrap(), word, number(n, "bar"))
            })
            .collect();
        assert_eq!(
            words,
            [
                (0.0, "D5/2", 0),
                (2.0, "E~", 0),
                (4.0, "E/2", 1),
                (6.0, "F", 1),
                (8.0, "D5/2", 2),
                (10.0, "E~", 2),
                (12.0, "E/4", 3),
                (13.0, "G", 3),
                (14.0, "D/2", 3),
            ]
        );
        assert_eq!(struck(source)[4].1, ["E~", "E/4"]);
        // An upbeat has the number 0.
        let upbeat = "block upbeat {\n  melody: G4/4\n}\nblock {\n  melody: C5/1 | D/2.\n}\n";
        let v: serde_json::Value = serde_json::from_slice(&compile_to_parts(upbeat).json).unwrap();
        assert_eq!(v["timeline"]["bars"][0]["number"], 0);
        assert_eq!(v["timeline"]["bars"][1]["number"], 1);
    }

    #[test]
    fn grace_notes_have_the_times_of_the_midi_file() {
        // At 120 a short grace note is 1/8 of a quarter. The tied C sends no second MIDI note.
        let graces = |source: &str| -> Vec<(f64, f64)> {
            let v: serde_json::Value =
                serde_json::from_slice(&compile_to_parts(source).json).unwrap();
            let notes = v["timeline"]["notes"].as_array().unwrap().iter();
            notes
                .filter(|n| n["grace"] == true)
                .map(|n| (n["start"].as_f64().unwrap(), n["end"].as_f64().unwrap()))
                .collect()
        };
        let tune = "melody: C4/4~ [C E] acciaccatura { D4 E } C appoggiatura { D } C\n";
        assert_eq!(graces(tune), [(2.0, 2.125), (2.125, 2.25), (3.0, 3.5)]);
        let modern = "ornaments modern\nmelody: C4/4 acciaccatura { D4 E } C C/2\n";
        assert_eq!(graces(modern), [(0.75, 0.875), (0.875, 1.0)]);
    }

    #[test]
    fn an_ornament_is_one_word_as_long_as_its_note() {
        // At 120 the trill plays 12 notes; the grace notes around it keep their times.
        let source = "melody: acciaccatura { D5 } C5/2!tr acciaccatura { E5 } D5/4!turn [C5 E5]!mordent | C5/2!tr~ C5/2 | acciaccatura { D5 } C5/1\n";
        let v: serde_json::Value = serde_json::from_slice(&compile_to_parts(source).json).unwrap();
        assert_eq!(v["diagnostics"], serde_json::json!([]));
        let words: Vec<(f64, f64, &str, bool)> = v["timeline"]["notes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| {
                let at = |k: &str| n[k].as_u64().unwrap() as usize;
                let time = |k: &str| n[k].as_f64().unwrap();
                let grace = n["grace"] == true;
                (
                    time("start"),
                    time("end"),
                    &source[at("from")..at("to")],
                    grace,
                )
            })
            .collect();
        assert_eq!(
            words,
            [
                (0.0, 0.125, "D5", true),
                (0.0, 2.0, "C5/2!tr", false),
                (2.0, 2.125, "E5", true),
                (2.0, 3.0, "D5/4!turn", false),
                (3.0, 4.0, "[C5 E5]!mordent", false),
                (4.0, 6.0, "C5/2!tr~", false),
                (6.0, 8.0, "C5/2", false),
                (8.0, 8.125, "D5", true),
                (8.0, 12.0, "C5/1", false),
            ]
        );
    }

    #[test]
    fn errors_give_no_score_and_their_diagnostics() {
        let Parts { json, midi, .. } = compile_to_parts("melody: C4/3\n");
        let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        assert!(v["musicxml"].is_null());
        assert_eq!(v["midi"], false);
        assert_eq!(v["diagnostics"][0]["code"], "E0103");
        assert!(midi.is_none());
    }

    #[test]
    fn the_exports_round_trip_on_the_host() {
        let source = "melody: C4/4 D E F\n";
        let ptr = zy_alloc(source.len());
        unsafe {
            std::ptr::copy_nonoverlapping(source.as_ptr(), ptr, source.len());
            zy_compile(ptr, source.len());
            zy_free(ptr, source.len());
        }
        let json =
            unsafe { std::slice::from_raw_parts(zy_result_json_ptr(), zy_result_json_len()) };
        assert_eq!(json, compile_to_parts(source).json.as_slice());
        assert!(zy_result_midi_len() > 0);
    }
}
