//! Resolver: the syntax tree to Core IR.
//!
//! Handles the default part `melody` in 4/4 at tempo 120. Carrying (rule R7)
//! is desugared first, line by line, so nothing after it knows carrying exists.
//! Pitches follow the accidental rules A1-A4 with no key signature, and every bar
//! must fill its time signature (R6). Declared parts (F10) arrive later; until
//! then they get an "arrives later" error rather than a silent guess.

use crate::syntax::{File, NoteSyntax, StaffLine};
use crate::{Diagnostic, Severity, diagnostic, error};
use std::collections::HashMap;
use zy_ir::{
    Bar, Clef, Duration, Event, EventKind, Instrument, Letter, Part, Piece, Pitch, Position, Span,
    Staff, Time, TimeSig, Voice, fmt_time,
};

const DEFAULT_TIME: TimeSig = TimeSig { beats: 4, unit: 4 };
const DEFAULT_TEMPO: u32 = 120;

/// Builds the piece with its hints, or returns no piece and the errors that prevent it.
pub fn resolve(source: &str, file: &File) -> (Option<Piece>, Vec<Diagnostic>) {
    match build(source, file) {
        Ok((piece, hints)) => (Some(piece), hints),
        Err(diags) => (None, diags),
    }
}

fn build(source: &str, file: &File) -> Result<(Piece, Vec<Diagnostic>), Vec<Diagnostic>> {
    let not_yet = |span: Span, message: &str| error(source, "E0000", span, message.into(), None);

    let Some(line) = file.lines.first() else {
        let whole = Span {
            start: 0,
            end: source.len() as u32,
        };
        return Err(vec![not_yet(whole, "the piece has no staff lines")]);
    };
    let (full, mut diags) = carry(source, line);
    let hints: Vec<Diagnostic> = diags
        .extract_if(.., |d| d.severity != Severity::Error)
        .collect();
    for extra in &file.lines[1..] {
        diags.push(not_yet(
            extra.staff_span,
            "more than one staff line arrives with blocks (feature F11)",
        ));
    }
    if line.staff != "melody" {
        diags.push(not_yet(
            line.staff_span,
            "only the default part `melody` is supported so far; parts arrive in feature F10",
        ));
    }

    let mut bars = Vec::new();
    let mut events = Vec::new();
    let mut now = Time::from_integer(0);
    for (i, written) in full.iter().enumerate() {
        if written.is_empty() {
            let span = line.staff_span;
            diags.push(not_yet(
                span,
                "an empty bar needs rests, which arrive in 0.3",
            ));
        }
        let length = DEFAULT_TIME.bar_length();
        bars.push(Bar {
            number: i as u32 + 1,
            start: Time::from_integer(i as i64) * length,
            length,
            time: DEFAULT_TIME,
        });
        if !written.is_empty() {
            diags.extend(bar_check(
                source,
                &line.staff,
                i as u32 + 1,
                DEFAULT_TIME,
                written,
            ));
        }
        // A2-A4: a written accidental lasts to the barline, for the same letter and octave.
        let mut in_bar: HashMap<(Letter, i8), i8> = HashMap::new();
        for (n, octave, (base, dots)) in written {
            let alter = match n.accidental {
                Some(a) => {
                    in_bar.insert((n.letter, *octave), a);
                    a
                }
                // No key line: C major, no signature, so a plain letter is natural (A1).
                None => in_bar.get(&(n.letter, *octave)).copied().unwrap_or(0),
            };
            let dur = Duration {
                base: *base,
                dots: *dots,
            };
            events.push(Event {
                id: events.len() as u32 + 1,
                at: Position {
                    time: now,
                    order: 0,
                },
                kind: EventKind::Note {
                    pitch: Pitch {
                        letter: n.letter,
                        alter,
                        octave: *octave,
                    },
                    written: dur,
                },
                src: Some(n.span),
            });
            now += dur.value();
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }

    let piece = Piece {
        title: None,
        tempo: DEFAULT_TEMPO,
        parts: vec![Part {
            id: "melody".into(),
            instrument: Instrument {
                name: "Melody".into(),
                midi_program: 1,
            },
            staves: vec![Staff {
                id: "melody".into(),
                clef: Clef::Treble,
                bars,
                keys: Vec::new(),
                voices: vec![Voice { events }],
            }],
        }],
    };
    match piece.validate() {
        Ok(()) => Ok((piece, hints)),
        // The checks above should make this unreachable; if not, it is a compiler bug.
        Err(e) => Err(vec![not_yet(
            line.staff_span,
            &format!("internal error: {e}"),
        )]),
    }
}

/// A note with its octave and length after carrying.
type Carried<'a> = (&'a NoteSyntax, i8, (u8, u8));

/// Desugars carrying (R7) on one staff line: a note without an octave takes the
/// previous note's octave number, and one without a length takes its whole
/// length. Both start fresh on every line. Returns the notes bar by bar, with
/// E0301 when the first note is incomplete and H0301 on leaps the carry causes.
fn carry<'a>(source: &str, line: &'a StaffLine) -> (Vec<Vec<Carried<'a>>>, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let mut previous: Option<(&NoteSyntax, i8, (u8, u8))> = None;
    let bars = line
        .bars
        .iter()
        .map(|bar| {
            bar.iter()
                .map(|n| {
                    let (octave, length) = match previous {
                        None => {
                            if n.octave.is_none() || n.length.is_none() {
                                diags.push(error(
                                    source,
                                    "E0301",
                                    n.span,
                                    "the first note of a staff line needs an octave and a length"
                                        .into(),
                                    None,
                                ));
                            }
                            // Stand-ins keep the rest of the line quiet after E0301; no piece is built.
                            (n.octave.unwrap_or(4), n.length.unwrap_or((4, 0)))
                        }
                        Some((before, before_octave, before_length)) => {
                            let octave = n.octave.unwrap_or(before_octave);
                            if n.octave.is_none() {
                                diags.extend(leap_hint(source, before, before_octave, n, octave));
                            }
                            (octave, n.length.unwrap_or(before_length))
                        }
                    };
                    previous = Some((n, octave, length));
                    (n, octave, length)
                })
                .collect()
        })
        .collect();
    (bars, diags)
}

/// R6: a bar's written lengths add up exactly to its time signature. A short bar
/// is reported at its first note (E0401), a long one at the first note that goes
/// past the barline (E0402).
fn bar_check(
    source: &str,
    staff: &str,
    number: u32,
    time: TimeSig,
    notes: &[Carried<'_>],
) -> Option<Diagnostic> {
    let full = time.bar_length();
    let meter = format!("{}/{}", time.beats, time.unit);
    let mut total = Time::from_integer(0);
    let mut first_over = None;
    for (n, _, (base, dots)) in notes {
        total += Duration {
            base: *base,
            dots: *dots,
        }
        .value();
        if total > full && first_over.is_none() {
            first_over = Some(n.span);
        }
    }
    let lasts = fmt_time(total);
    if total < full {
        Some(error(
            source,
            "E0401",
            notes[0].0.span,
            format!(
                "bar {number} of {staff} lasts {lasts}; {meter} needs {} more",
                fmt_time(full - total)
            ),
            None,
        ))
    } else {
        first_over.map(|span| {
            error(
                source,
                "E0402",
                span,
                format!(
                    "bar {number} of {staff} lasts {lasts}; {meter} is {} shorter",
                    fmt_time(total - full)
                ),
                None,
            )
        })
    }
}

/// Steps on the staff: C0 is 0, D0 is 1, C1 is 7.
fn staff_step(n: &NoteSyntax, octave: i8) -> i32 {
    octave as i32 * 7
        + match n.letter {
            Letter::C => 0,
            Letter::D => 1,
            Letter::E => 2,
            Letter::F => 3,
            Letter::G => 4,
            Letter::A => 5,
            Letter::B => 6,
        }
}

fn pitch_name(n: &NoteSyntax, octave: i8) -> String {
    let sign = match n.accidental {
        Some(2) => "##",
        Some(1) => "#",
        Some(-1) => "b",
        Some(-2) => "bb",
        _ => "",
    };
    format!("{}{sign}{octave}", n.letter.as_str())
}

/// H0301 when a carried octave makes a leap larger than a fifth (open question 3).
fn leap_hint(
    source: &str,
    before: &NoteSyntax,
    before_octave: i8,
    n: &NoteSyntax,
    octave: i8,
) -> Option<Diagnostic> {
    const NAMES: [&str; 8] = [
        "unison", "step", "third", "fourth", "fifth", "sixth", "seventh", "octave",
    ];
    let leap = staff_step(n, octave) - staff_step(before, before_octave);
    if leap.abs() < 5 {
        return None;
    }
    // The other octave gives the smaller interval, the other way.
    let other = octave - leap.signum() as i8;
    let other_leap = staff_step(n, other) - staff_step(before, before_octave);
    let direction = |l: i32| if l < 0 { "below" } else { "above" };
    let way = |l: i32| if l < 0 { "down" } else { "up" };
    Some(diagnostic(
        source,
        Severity::Hint,
        "H0301",
        n.span,
        format!(
            "the carried octave makes {}, a {} {} {}",
            pitch_name(n, octave),
            NAMES[leap.unsigned_abs() as usize],
            direction(leap),
            pitch_name(before, before_octave)
        ),
        Some(format!(
            "write {} for the {} {}",
            pitch_name(n, other),
            NAMES[other_leap.unsigned_abs() as usize],
            way(other_leap)
        )),
    ))
}
