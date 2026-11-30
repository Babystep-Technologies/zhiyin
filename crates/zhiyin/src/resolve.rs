//! Resolver: the syntax tree to Core IR.
//!
//! F03 handles the default part `melody` with fully written notes in 4/4 at
//! tempo 120. Carrying (F07), accidental rules (F04), the bar check (F08) and
//! declared parts (F10) arrive later; until then they get an "arrives later"
//! error rather than a silent guess.

use crate::syntax::{File, NoteSyntax};
use crate::{Diagnostic, error};
use zy_ir::{
    Bar, Clef, Duration, Event, EventKind, Instrument, Part, Piece, Pitch, Position, Span, Staff,
    Time, TimeSig, Voice,
};

const DEFAULT_TIME: TimeSig = TimeSig { beats: 4, unit: 4 };
const DEFAULT_TEMPO: u32 = 120;

/// Builds the piece, or returns the errors that prevent it.
pub fn resolve(source: &str, file: &File) -> Result<Piece, Vec<Diagnostic>> {
    let mut diags = Vec::new();
    let not_yet = |span: Span, message: &str| error(source, "E0000", span, message.into(), None);

    let Some(line) = file.lines.first() else {
        let whole = Span {
            start: 0,
            end: source.len() as u32,
        };
        return Err(vec![not_yet(whole, "the piece has no staff lines")]);
    };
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
    for (i, written) in line.bars.iter().enumerate() {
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
        for n in written {
            match full_note(n) {
                Ok((pitch, dur)) => {
                    events.push(Event {
                        id: events.len() as u32 + 1,
                        at: Position {
                            time: now,
                            order: 0,
                        },
                        kind: EventKind::Note {
                            pitch,
                            written: dur,
                        },
                        src: Some(n.span),
                    });
                    now += dur.value();
                }
                Err(message) => diags.push(not_yet(n.span, message)),
            }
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
        Ok(()) => Ok(piece),
        Err(e) => Err(vec![not_yet(
            line.staff_span,
            &format!("the bars do not add up ({e}); the bar check arrives in feature F08"),
        )]),
    }
}

/// A note with every part written out. Carrying and accidentals come later.
fn full_note(n: &NoteSyntax) -> Result<(Pitch, Duration), &'static str> {
    if n.accidental.is_some() {
        return Err("accidentals arrive in feature F04");
    }
    let (Some(octave), Some((base, dots))) = (n.octave, n.length) else {
        return Err("carried octaves and lengths arrive in feature F07; write both for now");
    };
    Ok((
        Pitch {
            letter: n.letter,
            alter: 0,
            octave,
        },
        Duration { base, dots },
    ))
}
