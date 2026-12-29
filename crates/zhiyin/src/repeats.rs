//! Repeat signs (contract 0.13, D1): which bars they stand between, whether they pair, and what may not
//! go over them.

use crate::syntax::StaffLine;
use crate::{Diagnostic, error};
use zy_ir::{Bar, Pitch, Span, Time, Voice};

/// `|:` or `:|`, or one half of a `:|:`.
#[derive(Debug, Clone, Copy)]
pub struct Sign {
    /// How many bars of the piece are before it.
    pub after: u64,
    pub starts: bool,
    span: Span,
}

/// The signs of a block that starts at bar `first`. They are for every staff, so one line may write them
/// for all; E0409 where two lines write the same kind at different places.
pub fn of_block(source: &str, lines: &[StaffLine], first: u64) -> (Vec<Sign>, Vec<Diagnostic>) {
    let mut out: Vec<Sign> = Vec::new();
    let mut diags = Vec::new();
    for starts in [false, true] {
        let word = if starts { "|:" } else { ":|" };
        let of = |line: &StaffLine| -> Vec<(usize, Span)> {
            let kind = line.repeats.iter().filter(|s| s.starts == starts);
            kind.map(|s| (s.after, s.span)).collect()
        };
        let mut writers = lines.iter().filter(|l| !of(l).is_empty());
        let Some(one) = writers.next() else { continue };
        let signs = of(one);
        for other in writers {
            let theirs = of(other);
            let lacks =
                |signs: &[(usize, Span)], s: &(usize, Span)| signs.iter().all(|t| t.0 != s.0);
            // The first sign that only one of the two has, at its place.
            let only = (theirs
                .iter()
                .filter(|s| lacks(&signs, s))
                .map(|s| (s, other, one)))
            .chain(
                signs
                    .iter()
                    .filter(|s| lacks(&theirs, s))
                    .map(|s| (s, one, other)),
            )
            .next();
            // Two lines that differ are one mistake.
            if let Some(((after, span), has, not)) = only.filter(|_| diags.is_empty()) {
                let place = if starts {
                    format!("before bar {}", first + *after as u64)
                } else {
                    format!("after bar {}", first + *after as u64 - 1)
                };
                diags.push(error(
                    source,
                    "E0409",
                    *span,
                    format!(
                        "{} has `{word}` {place}, but {} does not",
                        has.staff, not.staff
                    ),
                    Some(
                        "write the repeat signs on one line, or at the same places on both".into(),
                    ),
                ));
            }
        }
        out.extend(signs.iter().map(|&(after, span)| Sign {
            after: first - 1 + after as u64,
            starts,
            span,
        }));
    }
    (out, diags)
}

/// The repeated sections, each the number of its first bar and of its last. E0408 for a sign without its
/// partner.
pub fn sections(source: &str, signs: &mut [Sign]) -> Result<Vec<(u64, u64)>, Vec<Diagnostic>> {
    let wrong = |at: Span, message: &str, help: &str| {
        error(source, "E0408", at, message.into(), Some(help.into()))
    };
    let mut diags = Vec::new();
    let mut out: Vec<(u64, u64)> = Vec::new();
    let mut open: Option<Sign> = None;
    // At one place, a section ends before the next starts.
    signs.sort_by_key(|s| (s.after, s.starts));
    for sign in signs.iter() {
        match (sign.starts, open) {
            (true, None) => open = Some(*sign),
            (true, Some(_)) => diags.push(wrong(
                sign.span,
                "this `|:` is inside a repeated section",
                "end that section first with `:|`, or write `:|:` here to do both",
            )),
            (false, Some(start)) => {
                out.push((start.after + 1, sign.after));
                open = None;
            }
            (false, None) if out.is_empty() => out.push((1, sign.after)),
            (false, None) => diags.push(wrong(
                sign.span,
                "there is no `|:` between this `:|` and the one before it",
                "write `|:` where the second section starts, or `:|:` where one ends and the next starts",
            )),
        }
    }
    if let Some(start) = open {
        diags.push(wrong(
            start.span,
            "this repeated section is never closed",
            "write `:|` after its last bar",
        ));
    }
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}

/// What must stay on one side of a repeat sign, and how it is written.
pub struct Passage {
    pub from: Time,
    pub to: Time,
    pub what: String,
    pub span: Span,
}

/// E0410: something that goes over a repeat sign. Behind the sign another bar may follow than the next one.
pub fn crossed(
    source: &str,
    passages: &[Passage],
    sections: &[(u64, u64)],
    start: impl Fn(u64) -> Time,
) -> Vec<Diagnostic> {
    // The number of the bar behind each sign.
    let signs = sections.iter().flat_map(|(first, last)| [*first, last + 1]);
    let mut bars: Vec<u64> = signs.collect();
    bars.sort_unstable();
    let mut out: Vec<Diagnostic> = Vec::new();
    for p in passages {
        let over = |bar: &&u64| p.from < start(**bar) && start(**bar) < p.to;
        if let Some(bar) = bars.iter().find(over) {
            out.push(error(
                source,
                "E0410",
                p.span,
                format!("{} goes over the repeat sign after bar {}", p.what, bar - 1),
                Some("end it before the sign, and start another behind it".into()),
            ));
        }
    }
    out
}

/// What is still tied at the end of a bar.
pub struct TiedOut {
    /// The voice, by its index among all.
    pub voice: usize,
    pub bar: u64,
    /// Each pitch, how it is spelled, and its `~`.
    pub pitches: Vec<(Pitch, String, Span)>,
}

/// E0503: a tie before a `:|` goes into the bar the music goes back to, so that starts with the same pitch.
pub fn ties(
    source: &str,
    tied: &[TiedOut],
    sections: &[(u64, u64)],
    voices: &[Voice],
    bars: &[Bar],
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut seen: Vec<Span> = Vec::new();
    for t in tied {
        let Some((first, _)) = sections.iter().find(|s| s.1 == t.bar) else {
            continue;
        };
        let start = bars[*first as usize - 1].start;
        let begins = voices[t.voice].pitches_at(start);
        let mut events = voices[t.voice].events.iter();
        let grace = events.any(|e| e.at.time == start && e.kind.as_grace().is_some());
        for (pitch, name, tie) in &t.pitches {
            if begins.contains(pitch) || seen.contains(tie) {
                continue;
            }
            seen.push(*tie);
            let (why, help) = if grace {
                let help = "remove the `~`: a tie does not go over a grace note".into();
                ("starts with a grace note".to_string(), help)
            } else {
                let help = format!("start bar {first} with `{name}` too, or remove the `~`");
                (format!("does not start with `{name}`"), help)
            };
            let message =
                format!("`{name}` is tied, but the repeat goes back to bar {first}, which {why}");
            out.push(error(source, "E0503", *tie, message, Some(help)));
        }
    }
    out
}
