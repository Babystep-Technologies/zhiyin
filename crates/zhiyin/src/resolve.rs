//! Resolver: the syntax tree to Core IR.
//!
//! Parts come from the `part` lines (R1), or the default part `melody`. The
//! music is a list of blocks; top-level staff lines form one implicit block
//! (decision D1). Blocks number their bars in order, and a written range is
//! checked (R4); every staff appears once in every block (R5). Within each
//! staff line, carrying (R7) is desugared first, so nothing after it knows
//! carrying exists. Pitches follow A1-A4 with no key signature, and every bar
//! must fill its time signature (R6). Header defaults are 4/4 and 120 (R3).

use crate::syntax::{BarRange, File, NoteSyntax, StaffLine};
use crate::{Diagnostic, Severity, diagnostic, error};
use std::collections::{HashMap, HashSet};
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

/// A part that can receive music: id, the instrument as written, its sound and clef.
struct PartInfo {
    id: String,
    written: String,
    instrument: Instrument,
    clef: Clef,
}

/// One block's view, explicit or the implicit top-level one.
struct BlockView<'a> {
    /// Where block-level errors point: the `block` keyword, or the first staff line.
    anchor: Span,
    range: Option<BarRange>,
    explicit: bool,
    lines: &'a [StaffLine],
}

fn build(source: &str, file: &File) -> Result<(Piece, Vec<Diagnostic>), Vec<Diagnostic>> {
    let not_yet = |span: Span, message: String| error(source, "E0000", span, message, None);
    let time = file.time.unwrap_or(DEFAULT_TIME);
    let (parts, declared, mut diags) = declare_parts(source, file);

    let blocks: Vec<BlockView> = if file.blocks.is_empty() {
        match file.lines.first() {
            Some(first) => vec![BlockView {
                anchor: first.staff_span,
                range: None,
                explicit: false,
                lines: &file.lines,
            }],
            None => {
                let whole = Span {
                    start: 0,
                    end: source.len() as u32,
                };
                return Err(vec![not_yet(whole, "the piece has no staff lines".into())]);
            }
        }
    } else {
        file.blocks
            .iter()
            .map(|b| BlockView {
                anchor: b.keyword_span,
                range: b.range,
                explicit: true,
                lines: &b.lines,
            })
            .collect()
    };

    let mut hints = Vec::new();
    let mut events: Vec<Vec<Event>> = parts.iter().map(|_| Vec::new()).collect();
    let mut next_id = 1;
    let mut next_bar: u32 = 1;
    for block in &blocks {
        let start = next_bar;
        // R4: a written range starts where the previous block ended, and fits its lines.
        if let Some(r) = block.range {
            if r.first != start {
                let message = if start == 1 {
                    format!(
                        "this block starts at bar {}; the piece starts at bar 1",
                        r.first
                    )
                } else {
                    format!(
                        "this block starts at bar {}; the previous block ended at bar {}",
                        r.first,
                        start - 1
                    )
                };
                diags.push(error(source, "E0304", r.span, message, None));
            }
            if r.last < r.first {
                diags.push(error(
                    source,
                    "E0303",
                    r.span,
                    format!("block {} ends before it starts", r.label()),
                    None,
                ));
                continue;
            }
        }
        let count = match block.range {
            Some(r) => r.last - r.first + 1,
            None => block.lines.first().map_or(0, |l| l.bars.len() as u32),
        };
        let label = match block.range {
            Some(r) => format!("block {}", r.label()),
            None if block.explicit => format!("block {}", bar_label(start, count)),
            None => "the music".to_string(),
        };

        let mut seen: HashSet<usize> = HashSet::new();
        for line in block.lines {
            let target = match line_part(source, line, &parts, &declared) {
                Ok(t) => t,
                Err(d) => {
                    diags.push(d);
                    None
                }
            };
            if let Some(k) = target
                && !seen.insert(k)
            {
                diags.push(error(
                    source,
                    "E0310",
                    line.staff_span,
                    format!("{} already has a line in this block", line.staff),
                    None,
                ));
                continue;
            }
            let bars = line.bars.len() as u32;
            if bars != count {
                let message = match block.range {
                    Some(r) => format!(
                        "block {} has {count} {}; {} has {bars}",
                        r.label(),
                        if count == 1 { "bar" } else { "bars" },
                        line.staff
                    ),
                    None => format!(
                        "the lines of this block differ: {} has {count} {}, {} has {bars}",
                        block.lines[0].staff,
                        if count == 1 { "bar" } else { "bars" },
                        line.staff
                    ),
                };
                let at = block.range.map_or(line.staff_span, |r| r.span);
                diags.push(error(source, "E0303", at, message, None));
                continue;
            }
            let Some(k) = target else { continue };

            let (full, mut found) = carry(source, line);
            hints.extend(found.extract_if(.., |d| d.severity != Severity::Error));
            diags.append(&mut found);
            for (j, written) in full.iter().enumerate() {
                let number = start + j as u32;
                if written.is_empty() {
                    diags.push(not_yet(
                        line.staff_span,
                        "an empty bar needs rests, which arrive in 0.3".into(),
                    ));
                    continue;
                }
                diags.extend(bar_check(source, &line.staff, number, time, written));
                let mut now = Time::from_integer((number - 1) as i64) * time.bar_length();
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
                    events[k].push(Event {
                        id: next_id,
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
                    next_id += 1;
                    now += dur.value();
                }
            }
        }
        // R5: every staff of every part appears in every block.
        for (k, part) in parts.iter().enumerate() {
            if !seen.contains(&k) {
                diags.push(error(
                    source,
                    "E0309",
                    block.anchor,
                    format!("{label} has no line for {}", part.id),
                    Some("every staff appears in every block; rests arrive in 0.3".into()),
                ));
            }
        }
        next_bar = start + count;
    }
    if !diags.is_empty() {
        return Err(diags);
    }

    let bars: Vec<Bar> = (1..next_bar)
        .map(|n| Bar {
            number: n,
            start: Time::from_integer((n - 1) as i64) * time.bar_length(),
            length: time.bar_length(),
            time,
        })
        .collect();
    let piece = Piece {
        title: None,
        tempo: file.tempo.unwrap_or(DEFAULT_TEMPO),
        parts: parts
            .into_iter()
            .zip(events)
            .map(|(p, events)| Part {
                id: p.id.clone(),
                instrument: p.instrument,
                staves: vec![Staff {
                    id: p.id,
                    clef: p.clef,
                    bars: bars.clone(),
                    keys: Vec::new(),
                    voices: vec![Voice { events }],
                }],
            })
            .collect(),
    };
    match piece.validate() {
        Ok(()) => Ok((piece, hints)),
        // The checks above should make this unreachable; if not, it is a compiler bug.
        Err(e) => Err(vec![not_yet(
            blocks[0].anchor,
            format!("internal error: {e}"),
        )]),
    }
}

/// `3`, or `3..4`, for the bars a block covers.
fn bar_label(start: u32, count: u32) -> String {
    if count <= 1 {
        start.to_string()
    } else {
        format!("{start}..{}", start + count - 1)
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

/// R1: checks the `part` lines once. Returns the parts that can receive music, in
/// declaration order, every declared name (including failed ones, so their staff
/// lines add no second error), and the errors. No `part` line: the default `melody`.
fn declare_parts(source: &str, file: &File) -> (Vec<PartInfo>, HashSet<String>, Vec<Diagnostic>) {
    let not_yet = |span: Span, message: String| error(source, "E0000", span, message, None);
    if file.parts.is_empty() {
        let melody = PartInfo {
            id: "melody".into(),
            written: "melody".into(),
            instrument: Instrument {
                name: "Melody".into(),
                midi_program: 1,
            },
            clef: Clef::Treble,
        };
        return (
            vec![melody],
            HashSet::from(["melody".to_string()]),
            Vec::new(),
        );
    }
    let mut parts = Vec::new();
    let mut declared = HashSet::new();
    let mut errors = Vec::new();
    for p in &file.parts {
        if !declared.insert(p.name.clone()) {
            errors.push(not_yet(
                p.name_span,
                format!("part `{}` is already declared", p.name),
            ));
        } else if p.instrument == "piano" {
            errors.push(error(
                source,
                "E0302",
                p.instrument_span,
                "piano needs two staves; two-staff instruments arrive in 0.5".into(),
                None,
            ));
        } else if let Some((name, program, clef)) = instrument(&p.instrument) {
            parts.push(PartInfo {
                id: p.name.clone(),
                written: p.instrument.clone(),
                instrument: Instrument {
                    name: name.into(),
                    midi_program: program,
                },
                clef,
            });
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
    (parts, declared, errors)
}

/// R2: the part a staff line writes to, as an index into `parts`. `Ok(None)`
/// when the part's declaration already failed, so the line adds no error.
fn line_part(
    source: &str,
    line: &StaffLine,
    parts: &[PartInfo],
    declared: &HashSet<String>,
) -> Result<Option<usize>, Diagnostic> {
    let not_yet = |message: String| error(source, "E0000", line.staff_span, message, None);
    let (part_name, staff_name) = match line.staff.split_once('.') {
        Some((part, staff)) => (part, Some(staff)),
        None => (line.staff.as_str(), None),
    };
    if let Some(k) = parts.iter().position(|p| p.id == part_name) {
        return match staff_name {
            Some(staff) => Err(not_yet(format!(
                "{} has one staff, so there is no `{part_name}.{staff}`: write `{part_name}:`",
                parts[k].written
            ))),
            None => Ok(Some(k)),
        };
    }
    if declared.contains(part_name) {
        return Ok(None);
    }
    Err(not_yet(
        if declared.contains("melody") && parts.len() == 1 && parts[0].written == "melody" {
            format!(
                "there is no staff `{}`: with no `part` line the piece has one staff, `melody`",
                line.staff
            )
        } else {
            format!("there is no part `{part_name}`; declare it with a `part` line")
        },
    ))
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
