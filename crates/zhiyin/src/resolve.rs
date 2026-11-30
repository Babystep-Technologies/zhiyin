//! Resolver: the syntax tree to Core IR.
//!
//! Handles one declared one-staff part, or the default part `melody` (R1, R2),
//! with the header's time and tempo (R3: 4/4 and 120 when omitted). Carrying (rule R7)
//! is desugared first, line by line, so nothing after it knows carrying exists.
//! Pitches follow the accidental rules A1-A4 with no key signature, and every bar
//! must fill its time signature (R6). Several parts arrive with blocks (F11);
//! until then they get an "arrives later" error rather than a silent guess.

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
    let time = file.time.unwrap_or(DEFAULT_TIME);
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
    let target = match staff_target(source, file, line) {
        Ok(target) => target,
        Err(mut errors) => {
            diags.append(&mut errors);
            None
        }
    };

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
        let length = time.bar_length();
        bars.push(Bar {
            number: i as u32 + 1,
            start: Time::from_integer(i as i64) * length,
            length,
            time,
        });
        if !written.is_empty() {
            diags.extend(bar_check(source, &line.staff, i as u32 + 1, time, written));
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
    let Some((id, instrument, clef)) = target.filter(|_| diags.is_empty()) else {
        return Err(diags);
    };

    let piece = Piece {
        title: None,
        tempo: file.tempo.unwrap_or(DEFAULT_TEMPO),
        parts: vec![Part {
            id: id.clone(),
            instrument,
            staves: vec![Staff {
                id,
                clef,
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

/// R1: the one-staff instruments of 0.1, as display name, General MIDI program and clef.
fn instrument(name: &str) -> Option<(&'static str, u8, Clef)> {
    match name {
        "violin" => Some(("Violin", 41, Clef::Treble)),
        "flute" => Some(("Flute", 74, Clef::Treble)),
        "cello" => Some(("Cello", 43, Clef::Bass)),
        _ => None,
    }
}

/// The part a staff line belongs to: its id, instrument and clef (R1, R2).
/// With no `part` line the piece has the default part `melody`. `Ok(None)`
/// means the part's declaration already has an error, so the line adds none.
fn staff_target(
    source: &str,
    file: &File,
    line: &StaffLine,
) -> Result<Option<(String, Instrument, Clef)>, Vec<Diagnostic>> {
    let not_yet = |span: Span, message: String| error(source, "E0000", span, message, None);
    if file.parts.is_empty() {
        if line.staff != "melody" {
            return Err(vec![not_yet(
                line.staff_span,
                format!(
                    "there is no staff `{}`: with no `part` line the piece has one staff, `melody`",
                    line.staff
                ),
            )]);
        }
        let melody = Instrument {
            name: "Melody".into(),
            midi_program: 1,
        };
        return Ok(Some(("melody".into(), melody, Clef::Treble)));
    }

    let mut errors = Vec::new();
    let mut valid = Vec::new();
    for (k, p) in file.parts.iter().enumerate() {
        if file.parts[..k].iter().any(|q| q.name == p.name) {
            errors.push(not_yet(
                p.name_span,
                format!("part `{}` is already declared", p.name),
            ));
        } else if k > 0 {
            errors.push(not_yet(
                p.name_span,
                "a second part needs a second staff line, which arrives with blocks (feature F11)"
                    .into(),
            ));
        } else if p.instrument == "piano" {
            errors.push(error(
                source,
                "E0302",
                p.instrument_span,
                "piano needs two staves; two-staff instruments arrive in 0.5".into(),
                None,
            ));
        } else if let Some(found) = instrument(&p.instrument) {
            valid.push((p, found));
        } else {
            errors.push(not_yet(
                p.instrument_span,
                format!(
                    "`{}` is not an instrument in 0.1: use violin, flute or cello",
                    p.instrument
                ),
            ));
        }
    }

    let (part_name, staff_name) = match line.staff.split_once('.') {
        Some((part, staff)) => (part, Some(staff)),
        None => (line.staff.as_str(), None),
    };
    if let Some((p, (name, program, clef))) = valid.iter().find(|(p, _)| p.name == part_name) {
        if let Some(staff) = staff_name {
            errors.push(not_yet(
                line.staff_span,
                format!(
                    "{} has one staff, so there is no `{}.{staff}`: write `{}:`",
                    p.instrument, p.name, p.name
                ),
            ));
        }
        let instrument = Instrument {
            name: (*name).into(),
            midi_program: *program,
        };
        return if errors.is_empty() {
            Ok(Some((p.name.clone(), instrument, *clef)))
        } else {
            Err(errors)
        };
    }
    if !file.parts.iter().any(|p| p.name == part_name) {
        errors.push(not_yet(
            line.staff_span,
            format!("there is no part `{part_name}`; declare it with a `part` line"),
        ));
    }
    if errors.is_empty() {
        Ok(None)
    } else {
        Err(errors)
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
