//! Repeat signs (contract 0.13, D1): which bars they stand between, whether they pair, and what may not
//! go over them.

use crate::resolve::{amount_in_words, bar_time, silence};
use crate::syntax::StaffLine;
use crate::{Diagnostic, error};
use zy_ir::{Bar, Pitch, Span, Time, Voice, joins};

/// `|:` or `:|`, or one half of a `:|:`.
#[derive(Debug, Clone, Copy)]
pub struct Sign {
    /// How many bars of the piece are before it.
    pub after: u64,
    pub starts: bool,
    span: Span,
}

/// `ending 1 { … }`, with the numbers of its first bar and of its last.
#[derive(Debug, Clone, Copy)]
pub struct Ending {
    pub number: u32,
    pub first: u64,
    pub last: u64,
    span: Span,
}

/// Something every line may write for all: how it is spelled, and where.
struct Written {
    /// How many bars are before it and before its end, and its number: two that are the same have the same.
    at: (usize, usize, u32),
    word: String,
    /// Where it is in the music, for a message.
    place: String,
    span: Span,
}

/// The one line of a block that writes for all, by its index, and E0409 for another that does not write the
/// same.
fn writer(source: &str, lines: &[StaffLine], of: &[Vec<Written>]) -> Result<usize, Diagnostic> {
    let mut writers = (0..lines.len()).filter(|i| !of[*i].is_empty());
    let Some(one) = writers.next() else {
        return Ok(0);
    };
    for other in writers {
        // The first that only one of the two has.
        let lacks = |i: usize, w: &Written| of[i].iter().all(|t| t.at != w.at);
        let only = |has: usize, not: usize| {
            let first = of[has].iter().find(|w| lacks(not, w));
            first.map(|w| (w, has, not))
        };
        if let Some((w, has, not)) = only(other, one).or_else(|| only(one, other)) {
            let (has, not) = (&lines[has].staff, &lines[not].staff);
            let what = if w.word.starts_with("ending") {
                "endings"
            } else {
                "repeat signs"
            };
            return Err(error(
                source,
                "E0409",
                w.span,
                format!("{has} has `{}` {}, but {not} does not", w.word, w.place),
                Some(format!(
                    "write the {what} on one line, or at the same places on both"
                )),
            ));
        }
    }
    Ok(one)
}

/// The signs and endings of a block that starts at bar `first`. They are for every staff, so one line may
/// write them for all; E0409 where two lines write the same kind at different places.
pub fn of_block(
    source: &str,
    lines: &[StaffLine],
    first: u64,
    named: &dyn Fn(u64) -> String,
) -> (Vec<Sign>, Vec<Ending>, Vec<Diagnostic>) {
    let mut signs: Vec<Sign> = Vec::new();
    for starts in [false, true] {
        let of = |line: &StaffLine| -> Vec<Written> {
            let kind = line.repeats.iter().filter(|s| s.starts == starts);
            let written = kind.map(|s| Written {
                at: (s.after, s.after, 0),
                word: if starts { "|:" } else { ":|" }.into(),
                place: match starts {
                    true => format!("before {}", named(first + s.after as u64)),
                    false => match (first + s.after as u64).checked_sub(1) {
                        Some(before) if before > 0 => format!("after {}", named(before)),
                        _ => "before any bar".into(),
                    },
                },
                span: s.span,
            });
            written.collect()
        };
        let of: Vec<Vec<Written>> = lines.iter().map(of).collect();
        // Two lines that differ are one mistake.
        match writer(source, lines, &of) {
            Err(d) => return (signs, Vec::new(), vec![d]),
            Ok(one) => signs.extend(of.get(one).into_iter().flatten().map(|w| Sign {
                after: first - 1 + w.at.0 as u64,
                starts,
                span: w.span,
            })),
        }
    }
    let of = |line: &StaffLine| -> Vec<Written> {
        let written = line.endings.iter().map(|e| Written {
            at: (e.bars.0, e.bars.1, e.number),
            word: format!("ending {}", e.number),
            place: match (first + e.bars.0 as u64, first + e.bars.1 as u64 - 1) {
                (a, b) if a >= b => format!("for {}", named(a)),
                (a, b) => format!(
                    "for bars {} to {}",
                    named(a).trim_start_matches("bar "),
                    named(b).trim_start_matches("bar ")
                ),
            },
            span: e.span,
        });
        written.collect()
    };
    let of: Vec<Vec<Written>> = lines.iter().map(of).collect();
    match writer(source, lines, &of) {
        Err(d) => (signs, Vec::new(), vec![d]),
        Ok(one) => {
            let endings = lines.get(one).into_iter().flat_map(|l| &l.endings);
            let endings = endings.map(|e| Ending {
                number: e.number,
                first: first + e.bars.0 as u64,
                last: first - 1 + e.bars.1 as u64,
                span: e.span,
            });
            (signs, endings.collect(), Vec::new())
        }
    }
}

/// A repeated section.
#[derive(Debug, Clone)]
pub struct Section {
    /// Its first bar, and the one where the music goes back first.
    pub first: u64,
    pub last: u64,
    /// The first bar and the last of each of its endings.
    pub endings: Vec<(u64, u64)>,
}

impl Section {
    /// The bars after which the music goes back.
    pub fn goes_back(&self) -> impl Iterator<Item = u64> + '_ {
        let but_last = self.endings.len().saturating_sub(1);
        let endings = self.endings[..but_last].iter().map(|e| e.1);
        endings.chain(self.endings.is_empty().then_some(self.last))
    }
}

/// The repeated sections. E0408 for a sign without its partner, and E0411 for an ending that is not in its
/// place.
pub fn sections(
    source: &str,
    signs: &mut [Sign],
    endings: &[Ending],
) -> Result<Vec<Section>, Vec<Diagnostic>> {
    let wrong = |code: &'static str, at: Span, message: &str, help: &str| {
        error(source, code, at, message.into(), Some(help.into()))
    };
    // The endings of each section.
    let mut groups: Vec<Vec<Ending>> = Vec::new();
    for e in endings {
        let before = groups.last_mut().and_then(|g| Some((*g.last()?, g)));
        match before {
            _ if e.number == 1 => groups.push(vec![*e]),
            Some((b, group)) if b.last + 1 == e.first && b.number + 1 == e.number => group.push(*e),
            _ => {
                let message = match e.number.checked_sub(1) {
                    Some(n) if n > 0 => {
                        format!(
                            "there is no `ending {n}` right before `ending {}`",
                            e.number
                        )
                    }
                    _ => "the endings are numbered from 1".into(),
                };
                let help = "such as `ending 1 { D/1 :| } ending 2 { E/1 }`";
                return Err(vec![wrong("E0411", e.span, &message, help)]);
            }
        }
    }
    let mut diags = Vec::new();
    let closes = |e: &Ending| signs.iter().any(|s| !s.starts && s.after == e.last);
    for group in &groups {
        let last = group.len() - 1;
        for (n, e) in group.iter().enumerate() {
            let next = e.number + 1;
            // Another line may have written it.
            let mut inside = signs
                .iter()
                .filter(|s| e.first <= s.after && s.after < e.last);
            if let Some(s) = inside.next() {
                let message = format!("this sign stands inside `ending {}`", e.number);
                let help = "a `:|` closes an ending, and a `|:` stands behind the last one";
                diags.push(wrong("E0411", s.span, &message, help));
            } else if n < last && !closes(e) {
                let message = format!("`ending {}` does not go back", e.number);
                let help = "every ending but the last closes with `:|`, before its `}`";
                diags.push(wrong("E0411", e.span, &message, help));
            } else if n == last && last == 0 {
                let message = "there is no `ending 2` after `ending 1`";
                let help = "a section has two endings or more, or none";
                diags.push(wrong("E0411", e.span, message, help));
            } else if n == last && closes(e) {
                let message = format!(
                    "`ending {}` goes back, but there is no `ending {next}` after it",
                    e.number
                );
                let help = "leave out the `:|`: the music goes on after the last ending";
                diags.push(wrong("E0411", e.span, &message, help));
            }
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    let mut out: Vec<Section> = Vec::new();
    let mut open: Option<Sign> = None;
    // At one place, a section ends before the next starts.
    signs.sort_by_key(|s| (s.after, s.starts));
    for sign in signs.iter() {
        let group = groups
            .iter()
            .find(|g| g.iter().any(|e| e.last == sign.after));
        let group = group.filter(|_| !sign.starts);
        // A later ending goes back as the first one does.
        if group.is_some_and(|g| g[0].last != sign.after) {
            continue;
        }
        let ends = |first: u64| Section {
            first,
            last: sign.after,
            endings: group.map_or(Vec::new(), |g| {
                g.iter().map(|e| (e.first, e.last)).collect()
            }),
        };
        match (sign.starts, open) {
            (true, None) => open = Some(*sign),
            (true, Some(_)) => diags.push(wrong(
                "E0408",
                sign.span,
                "this `|:` is inside a repeated section",
                "end that section first with `:|`, or write `:|:` here to do both",
            )),
            (false, Some(start)) => {
                out.push(ends(start.after + 1));
                open = None;
            }
            (false, None) if out.is_empty() => out.push(ends(1)),
            // `C5/1 :| ending 1 { … }`.
            (false, None) if group.is_some_and(|g| out.last().is_some_and(|s| s.last + 1 == g[0].first)) => {
                let first = group.map_or(sign.span, |g| g[0].span);
                diags.push(wrong(
                    "E0411",
                    first,
                    "the section is closed before `ending 1`",
                    "write `|` in place of the `:|` before it: the ending has its own",
                ));
            }
            (false, None) => diags.push(wrong(
                "E0408",
                sign.span,
                "there is no `|:` between this `:|` and the one before it",
                "write `|:` where the second section starts, or `:|:` where one ends and the next starts",
            )),
        }
    }
    if let Some(start) = open {
        diags.push(wrong(
            "E0408",
            start.span,
            "this repeated section is never closed",
            "write `:|` after its last bar",
        ));
    }
    for section in &out {
        if section
            .endings
            .first()
            .is_some_and(|e| e.0 <= section.first)
        {
            let first = groups.iter().find(|g| g[0].last == section.last);
            let at = first.expect("just found")[0].span;
            let message = "the section has no bar before `ending 1`";
            let help = "it starts with what is played every time, such as `|: C5/1 | ending 1 { D/1 :| } ending 2 { E/1 }`";
            diags.push(wrong("E0411", at, message, help));
        }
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
    sections: &[Section],
    bar: impl Fn(u64) -> (Time, String),
) -> Vec<Diagnostic> {
    // The number of the bar behind each sign, and what is there.
    let mut bars: Vec<(u64, String)> = Vec::new();
    for s in sections {
        for (n, (first, last)) in (1..).zip(&s.endings) {
            bars.push((*first, format!("goes into `ending {n}`")));
            bars.push((last + 1, format!("goes out of `ending {n}`")));
        }
        for behind in [s.first, s.last + 1].into_iter().filter(|b| *b > 1) {
            let sign = format!("goes over the repeat sign after {}", bar(behind).1);
            bars.push((behind, sign));
        }
    }
    // At one place, the ending says more than the sign.
    bars.sort_by_key(|b| b.0);
    let mut out: Vec<Diagnostic> = Vec::new();
    for p in passages {
        let over = |behind: &&(u64, String)| {
            let start = bar(behind.0).0;
            p.from < start && start < p.to
        };
        if let Some((_, over)) = bars.iter().find(over) {
            let help = if over.contains("ending") {
                "end it at the barline, and start another behind it"
            } else {
                "end it before the sign, and start another behind it"
            };
            out.push(error(
                source,
                "E0410",
                p.span,
                format!("{} {over}", p.what),
                Some(help.into()),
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
    sections: &[Section],
    voices: &[Voice],
    bars: &[Bar],
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut seen: Vec<Span> = Vec::new();
    for t in tied {
        let goes_back = |s: &&Section| s.goes_back().any(|last| last == t.bar);
        let Some(Section { first, .. }) = sections.iter().find(goes_back) else {
            continue;
        };
        let Bar { start, number, .. } = bars[*first as usize - 1];
        let back = match number {
            0 => "the upbeat".to_string(),
            number => format!("bar {number}"),
        };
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
                let help = format!("start {back} with `{name}` too, or remove the `~`");
                (format!("does not start with `{name}`"), help)
            };
            let message =
                format!("`{name}` is tied, but the repeat goes back to {back}, which {why}");
            out.push(error(source, "E0503", *tie, message, Some(help)));
        }
    }
    out
}

/// A short bar of one line, and where it begins.
pub struct Short {
    pub bar: u64,
    pub staff: String,
    pub lasts: Time,
    pub at: Span,
}

/// E0413, where two bars that meet in the order played do not fill their time signature together (D3), and E0401 for
/// a bar that is just too short: whatever comes next, a new bar begins there.
pub fn fits(source: &str, bars: &[Bar], signs: &[Sign], short: &[Short]) -> Vec<Diagnostic> {
    let named = |b: usize| match bars[b].number {
        0 => "the upbeat".to_string(),
        number => format!("bar {number}"),
    };
    let zero = Time::from_integer(0);
    let all = joins(bars);
    let mut seen: Vec<Span> = Vec::new();
    let mut parts: Vec<usize> = Vec::new();
    let mut out: Vec<Diagnostic> = Vec::new();
    for &(a, b, _) in all.iter().filter(|(.., fits)| !fits) {
        let bar = &bars[a];
        let (full, meter) = (
            bar.time.bar_length(),
            format!("{}/{}", bar.time.beats, bar.time.unit),
        );
        let starts = |b: Option<usize>| b.map_or(zero, |b| bars[b].offset);
        let new_bar = all.iter().filter(|j| j.0 == a).all(|j| starts(j.1) == zero);
        if new_bar && bar.offset == zero {
            let missing = full - bar.length;
            let lines = short.iter().filter(|s| s.bar == a as u64 + 1);
            let lines = lines.map(|s| {
                error(
                    source,
                    "E0401",
                    s.at,
                    format!(
                        "{} of {} lasts {}; {meter} needs {} more",
                        named(a),
                        s.staff,
                        bar_time(s.lasts),
                        bar_time(missing)
                    ),
                    Some(silence(missing)),
                )
            });
            let lines: Vec<Diagnostic> = lines.collect();
            out.extend(
                lines
                    .into_iter()
                    .filter(|d| !out.contains(d))
                    .collect::<Vec<_>>(),
            );
            continue;
        }
        // The sign the music goes back at, or goes on over.
        let sign = |ends: bool| {
            let here = |s: &&Sign| s.after == a as u64 + 1 && s.starts != ends;
            signs.iter().find(here).map(|s| s.span)
        };
        let back = b.is_some_and(|b| b <= a);
        let first = || short.iter().find(|s| s.bar == a as u64 + 1).map(|s| s.at);
        let at = sign(true).or_else(|| sign(false)).or_else(first);
        let Some(at) = at else { continue };
        let together = bar.filled() + full - starts(b);
        let (amount, more) = match together > full {
            true => (together - full, true),
            false => (full - together, false),
        };
        let differ = match more {
            true => format!("{} too long", amount_in_words(amount)),
            false => format!("{} too short", amount_in_words(amount)),
        };
        let short = amount_in_words(full - bar.filled());
        let bar_a = named(a);
        let (message, help) = match b {
            // What follows is no upbeat, but a new bar.
            Some(_) if back && starts(b) == zero => (
                format!("{bar_a} is {short} short, and the repeat goes back to a full bar"),
                format!("fill {bar_a}, or start the section with a pickup of {short}"),
            ),
            Some(_) if starts(b) == zero => (
                format!("{bar_a} is {short} short, and the bar after the repeat is a full one"),
                format!("start what follows with a pickup of {short}, or write two endings"),
            ),
            _ => {
                let message = match b {
                    Some(b) if back => {
                        let goes_to = match bars[b].number {
                            0 => "the upbeat".to_string(),
                            _ => format!("the pickup inside {}", named(b)),
                        };
                        format!(
                            "on the repeat, {bar_a} and {goes_to} make one bar, and it is {differ}"
                        )
                    }
                    Some(_) => format!(
                        "{bar_a} is split by the repeat sign, and its two parts are {differ}"
                    ),
                    None => format!("{bar_a} is the last, and it is {differ}"),
                };
                let help = match more {
                    true => format!("shorten {bar_a} by {}", amount_in_words(amount)),
                    false => silence(amount),
                };
                (message, help)
            }
        };
        // One message for each sign, and for each short part: all its joins have the same mistake.
        let part = b.filter(|&b| bars[b].offset > zero && bars[b].number > 0);
        let is_known = part.is_some_and(|b| parts.contains(&b));
        parts.extend(part);
        if !seen.contains(&at) && !is_known {
            seen.push(at);
            out.push(error(source, "E0413", at, message, Some(help)));
        }
    }
    out
}
