//! Repeat signs (contract 0.13, D1): which bars they stand between, whether they pair, and what may not
//! go over them.

use crate::resolve::{amount_in_words, bar_of, bar_time, silence};
use crate::syntax::{JumpWord, StaffLine};
use crate::{Diagnostic, error};
use zy_ir::{Bar, Jump, Pitch, Span, Time, Voice, back_from, joins};

/// `|:` or `:|`, or one half of a `:|:`.
#[derive(Debug, Clone, Copy)]
pub struct Sign {
    /// How many bars of the piece are before it.
    pub after: u64,
    pub starts: bool,
    /// How often the section it closes is played.
    pub times: u32,
    pub span: Span,
}

/// `ending 1 { … }`, with the numbers of its first bar and of its last.
#[derive(Debug, Clone, Copy)]
pub struct Ending {
    pub number: u32,
    pub first: u64,
    pub last: u64,
    span: Span,
}

/// `segno`, `coda`, `fine`, `dc-al-fine` and so on, with the number of the bar it is in (contract 0.13, D4).
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    pub word: JumpWord,
    pub bar: u64,
    span: Span,
}

impl Mark {
    /// How many bars of the piece are before the barline it stands at.
    pub fn after(&self) -> u64 {
        match self.word {
            JumpWord::Segno | JumpWord::Coda => self.bar - 1,
            JumpWord::End(_) => self.bar,
        }
    }

    pub fn goes_back(&self) -> bool {
        self.word.goes_back()
    }

    /// The jump itself, as a player calls it.
    fn called(&self) -> &'static str {
        match self.word {
            JumpWord::End(jump) if jump.to_segno() => "D.S.",
            _ => "D.C.",
        }
    }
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
            // Both have a `:|` there, and one of them says `times`: that is the one to look at.
            let there = |i: usize| {
                of[i]
                    .iter()
                    .find(|t| t.word.starts_with(":|") && t.at.0 == w.at.0)
            };
            let twin = there(not).filter(|_| w.word.starts_with(":|"));
            let (w, has, not) = match twin {
                Some(t) if w.word == ":|" => (t, not, has),
                _ => (w, has, not),
            };
            let (has, not) = (&lines[has].staff, &lines[not].staff);
            let what = match w.word.as_str() {
                word if twin.is_some() => &format!("`{word}`"),
                word if word.starts_with([':', '|']) => "the repeat signs",
                word if word.starts_with("ending") => "the endings",
                word => &format!("`{word}`"),
            };
            let places = match what.starts_with('`') {
                true => "place",
                false => "places",
            };
            let help = match twin {
                Some(_) => format!("write {what} on both lines, or the signs on one line"),
                None => format!("write {what} on one line, or at the same {places} on both"),
            };
            return Err(error(
                source,
                "E0409",
                w.span,
                format!("{has} has `{}` {}, but {not} does not", w.word, w.place),
                Some(help),
            ));
        }
    }
    Ok(one)
}

/// The signs, endings and jumps of a block that starts at bar `first`. They are for every staff, so one line may
/// write them for all; E0409 where two lines write the same kind at different places.
pub fn of_block(
    source: &str,
    lines: &[StaffLine],
    first: u64,
    named: &dyn Fn(u64) -> String,
) -> (Vec<Sign>, Vec<Ending>, Vec<Mark>, Vec<Diagnostic>) {
    let mut signs: Vec<Sign> = Vec::new();
    for starts in [false, true] {
        let of = |line: &StaffLine| -> Vec<Written> {
            let kind = line.repeats.iter().filter(|s| s.starts == starts);
            let written = kind.map(|s| Written {
                at: (s.after, s.after, if starts { 2 } else { s.times }),
                word: match s.times {
                    _ if starts => "|:".into(),
                    2 => ":|".into(),
                    n => format!(":| times {n}"),
                },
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
            Err(d) => return (signs, Vec::new(), Vec::new(), vec![d]),
            Ok(one) => signs.extend(of.get(one).into_iter().flatten().map(|w| Sign {
                after: first - 1 + w.at.0 as u64,
                starts,
                times: w.at.2,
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
                (a, b) => {
                    // "bars 1 to 2 of `chorus`".
                    let a = named(a);
                    let a = a.split(" of ").next().unwrap_or(&a);
                    format!(
                        "for bars {} to {}",
                        a.trim_start_matches("bar "),
                        named(b).trim_start_matches("bar ")
                    )
                }
            },
            span: e.span,
        });
        written.collect()
    };
    let of: Vec<Vec<Written>> = lines.iter().map(of).collect();
    let endings: Vec<Ending> = match writer(source, lines, &of) {
        Err(d) => return (signs, Vec::new(), Vec::new(), vec![d]),
        Ok(one) => {
            let endings = lines.get(one).into_iter().flat_map(|l| &l.endings);
            let endings = endings.map(|e| Ending {
                number: e.number,
                first: first + e.bars.0 as u64,
                last: first - 1 + e.bars.1 as u64,
                span: e.span,
            });
            endings.collect()
        }
    };
    let mut jumps: Vec<Mark> = Vec::new();
    for word in JumpWord::ALL {
        let of = |line: &StaffLine| -> Vec<Written> {
            let here = line.jumps.iter().filter(|j| j.word == word);
            let written = here.map(|j| Written {
                at: (j.bar, j.bar, 0),
                word: word.as_str().into(),
                place: match word {
                    JumpWord::End(_) => format!("after {}", named(first + j.bar as u64)),
                    _ => format!("before {}", named(first + j.bar as u64)),
                },
                span: j.span,
            });
            written.collect()
        };
        let of: Vec<Vec<Written>> = lines.iter().map(of).collect();
        match writer(source, lines, &of) {
            Err(d) => return (signs, endings, jumps, vec![d]),
            Ok(one) => jumps.extend(of.get(one).into_iter().flatten().map(|w| Mark {
                word,
                bar: first + w.at.0 as u64,
                span: w.span,
            })),
        }
    }
    jumps.sort_by_key(|j| (j.after(), j.span.start));
    (signs, endings, jumps, Vec::new())
}

/// E0414, where the jumps of a piece of `count` bars do not make sense together (contract 0.13, D4).
pub fn jumps(
    source: &str,
    jumps: &[Mark],
    sections: &[Section],
    count: u64,
    named: &dyn Fn(u64) -> String,
) -> Result<(), Vec<Diagnostic>> {
    let wrong = |at: &Mark, message: String, help: String| {
        Err(vec![error(source, "E0414", at.span, message, Some(help))])
    };
    let of = |word: JumpWord| jumps.iter().find(|j| j.word == word);
    // One of each, and one that goes back.
    for (n, mark) in jumps.iter().enumerate() {
        let word = mark.word.as_str();
        let mut before = jumps[..n].iter();
        if let Some(first) = before.find(|j| j.word == mark.word) {
            let place = named(first.bar);
            return wrong(
                mark,
                format!("there is a `{word}` already, in {place}"),
                "a piece has only one: leave one of the two out".into(),
            );
        }
        let mut before = jumps[..n].iter();
        if let Some(first) = before.find(|j| mark.goes_back() && j.goes_back()) {
            let (first, place) = (first.word.as_str(), named(first.bar));
            return wrong(
                mark,
                format!("the music goes back already, at the `{first}` in {place}"),
                "a piece has one D.C. or D.S.: write out what a second one would play".into(),
            );
        }
        let is_end = |j: &Mark| matches!(j.word, JumpWord::End(_));
        let mut before = jumps[..n].iter();
        if let Some(first) = before.find(|j| is_end(j) && is_end(mark) && j.bar == mark.bar) {
            let help = "a repeated section, `|: … :|`, says the same";
            return wrong(
                mark,
                format!(
                    "`{}` and `{word}` stand at one barline",
                    first.word.as_str()
                ),
                help.into(),
            );
        }
    }
    let (segno, coda) = (of(JumpWord::Segno), of(JumpWord::Coda));
    let fine = of(JumpWord::End(Jump::Fine));
    let leaves = of(JumpWord::End(Jump::ToCoda));
    let Some(back) = jumps.iter().find(|j| j.goes_back()) else {
        let Some(mark) = jumps.first() else {
            return Ok(());
        };
        let word = mark.word.as_str();
        let (needs, one) = match mark.word {
            JumpWord::Segno => ("the music never goes back to this", "ds-al-fine"),
            JumpWord::Coda => ("the music never jumps to this", "dc-al-coda"),
            JumpWord::End(Jump::ToCoda) => ("the music never jumps from this", "dc-al-coda"),
            _ => ("the music never ends at this", "dc-al-fine"),
        };
        return wrong(
            mark,
            format!("{needs} `{word}`"),
            format!("write `{one}` at the end of the bar where the music goes back"),
        );
    };
    let JumpWord::End(jump) = back.word else {
        return Ok(());
    };
    let (word, called) = (back.word.as_str(), back.called());
    let to_coda = matches!(jump, Jump::DcAlCoda | Jump::DsAlCoda);
    let to_fine = matches!(jump, Jump::DcAlFine | Jump::DsAlFine);
    // What it needs, and what it has no use for.
    let target = match (jump.to_segno(), segno) {
        (true, None) => {
            let help = "write `segno` before the first note of the bar it goes back to";
            return wrong(
                back,
                format!("there is no `segno` for this `{word}`"),
                help.into(),
            );
        }
        (false, Some(segno)) => {
            let ds = word.replacen("dc", "ds", 1);
            return wrong(
                segno,
                format!("`{word}` goes back to the beginning, not to this `segno`"),
                format!("write `{ds}` to go back here, or leave out the `segno`"),
            );
        }
        (_, segno) => segno.map_or(1, |s| s.bar),
    };
    if to_fine && fine.is_none() {
        let help = "write `fine` at the end of the bar where the piece ends";
        return wrong(
            back,
            format!("there is no `fine` for this `{word}`"),
            help.into(),
        );
    }
    match (leaves, coda) {
        (None, _) if to_coda => {
            let help = "write `to-coda` at the end of the bar after which the coda comes";
            return wrong(
                back,
                format!("there is no `to-coda` for this `{word}`"),
                help.into(),
            );
        }
        (_, None) if to_coda => {
            let help = "write `coda` before the first note of the bar where it starts";
            return wrong(
                back,
                format!("there is no `coda` for this `{word}`"),
                help.into(),
            );
        }
        (Some(leaves), None) if !to_fine => {
            let help = "write `coda` before the first note of the bar where it starts";
            return wrong(
                leaves,
                "there is no `coda` for this `to-coda`".into(),
                help.into(),
            );
        }
        (None, Some(coda)) if !to_fine => {
            let help = "write `to-coda` at the end of the bar after which the coda comes";
            return wrong(
                coda,
                "there is no `to-coda` for this `coda`".into(),
                help.into(),
            );
        }
        _ => {}
    }
    let unused = match (fine, leaves.or(coda)) {
        (Some(_), Some(other)) if to_fine => Some((other, "ends at the `fine`")),
        (Some(fine), Some(_)) => Some((fine, "ends with the coda")),
        _ => None,
    };
    if let Some((mark, ends)) = unused {
        return wrong(
            mark,
            format!(
                "after the {called} the piece {ends}, so this `{}` does nothing",
                mark.word.as_str()
            ),
            "leave it out".into(),
        );
    }
    // Where each stands.
    if let Some(segno) = segno.filter(|s| s.bar > back.bar) {
        return wrong(
            segno,
            format!("this `segno` comes after the `{word}`"),
            "the music goes back to it, so it stands in an earlier bar".into(),
        );
    }
    let ending_at = |bar: u64| {
        let endings = sections
            .iter()
            .flat_map(|s| (1..).zip(&s.endings).map(move |e| (s, e)));
        let mut here = endings.filter(|(_, (_, e))| e.0 <= bar && bar <= e.1);
        here.next().map(|(s, (n, _))| (n, n == s.endings.len()))
    };
    if let Some((segno, (n, _))) = segno.and_then(|s| Some((s, ending_at(s.bar)?))) {
        return wrong(
            segno,
            format!("the `segno` stands inside `ending {n}`"),
            "it goes before a bar that is played every time".into(),
        );
    }
    let ends = |s: &Section| s.endings.last().map_or(s.last, |e| e.1);
    let mut around = sections
        .iter()
        .filter(|s| s.first <= back.bar && back.bar < ends(s));
    if let Some(section) = around.next() {
        let help = match section.endings.is_empty() {
            true => "write it right before the `:|`, where it waits for the last time through",
            false => "write it at the end of the last ending, or behind that",
        };
        let message = format!("this `{word}` stands inside a repeated section");
        return wrong(back, message, help.into());
    }
    for mark in [fine, leaves].into_iter().flatten() {
        let name = mark.word.as_str();
        let message = format!("after the {called} the music never comes to this `{name}`");
        let help = match ending_at(mark.bar) {
            _ if mark.bar < target => {
                format!("write it after the `segno`, in {} or later", named(target))
            }
            _ if mark.bar > back.bar => format!("write it in a bar before the `{word}`"),
            Some((_, false)) => "only the last ending is played then, so write it there".into(),
            _ => continue,
        };
        return wrong(mark, message, help);
    }
    if let Some(coda) = coda.filter(|c| c.bar <= back.bar) {
        return wrong(
            coda,
            format!("the coda starts before the `{word}`"),
            format!("it comes at the end: start it in the bar after the `{word}`"),
        );
    }
    let next = back.bar + 1;
    match coda {
        Some(coda) if coda.bar > next => wrong(
            coda,
            format!(
                "{} is never played: the {called} comes before it",
                named(next)
            ),
            format!("start the coda in {}", named(next)),
        ),
        None if fine.is_some() && back.bar < count => wrong(
            back,
            format!(
                "{} is never played: the piece ends at the `fine`",
                named(next)
            ),
            format!("write `{word}` at the end of the last bar"),
        ),
        _ => Ok(()),
    }
}

/// A repeated section.
#[derive(Debug, Clone)]
pub struct Section {
    /// Its first bar, and the one where the music goes back first.
    pub first: u64,
    pub last: u64,
    /// How often it is played, if it has no endings.
    pub times: u32,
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
            times: sign.times,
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

/// E0410: something that goes over a repeat sign or a jump. Behind the sign another bar may follow than the next one.
pub fn crossed(
    source: &str,
    passages: &[Passage],
    (sections, jumps): (&[Section], &[Mark]),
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
    for mark in jumps.iter().filter(|j| j.after() > 0) {
        bars.push((
            mark.after() + 1,
            format!("goes over the `{}`", mark.word.as_str()),
        ));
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
            } else if !over.contains("repeat sign") {
                "end it at that barline, and start another behind it"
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

/// E0503: a tie before a `:|`, a *D.C.* or a *D.S.* goes into the bar the music goes back to, and one before a
/// `to-coda` into the coda, so that starts with the same pitch. None goes over a `fine`.
pub fn ties(
    source: &str,
    tied: &[TiedOut],
    (sections, jumps): (&[Section], &[Mark]),
    voices: &[Voice],
    bars: &[Bar],
    named: &dyn Fn(u64) -> String,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut seen: Vec<Span> = Vec::new();
    let bar_of = |word: JumpWord| jumps.iter().find(|j| j.word == word).map(|j| j.bar);
    let segno = bar_of(JumpWord::Segno).unwrap_or(1);
    let coda = bar_of(JumpWord::Coda);
    // Where the music goes from the end of each bar, but to the next one.
    let goes_to = |bar: u64| -> Vec<(u64, &str)> {
        let back = sections
            .iter()
            .filter(|s| s.goes_back().any(|last| last == bar));
        let back = back.map(|s| (s.first, "the repeat goes back to"));
        let jumps = jumps
            .iter()
            .filter(|j| j.bar == bar)
            .filter_map(|j| match j.word {
                JumpWord::End(Jump::ToCoda) => Some((coda?, "the music goes on to the coda in")),
                JumpWord::End(jump) if jump.to_segno() => Some((segno, "the D.S. goes back to")),
                JumpWord::End(jump) if jump.goes_back() => Some((1, "the D.C. goes back to")),
                _ => None,
            });
        back.chain(jumps).collect()
    };
    let fine = bar_of(JumpWord::End(Jump::Fine));
    for t in tied.iter().filter(|t| Some(t.bar) == fine) {
        for (_, name, tie) in t.pitches.iter().filter(|(.., tie)| !seen.contains(tie)) {
            let message = format!("`{name}` is tied, but the piece ends at this `fine`");
            let help = "remove the `~`: the last note ends with its bar".into();
            out.push(error(source, "E0503", *tie, message, Some(help)));
        }
        seen.extend(t.pitches.iter().map(|(.., tie)| *tie));
    }
    let goes = tied
        .iter()
        .flat_map(|t| goes_to(t.bar).into_iter().map(move |to| (t, to)));
    for (t, (first, goes)) in goes {
        let Bar { start, .. } = bars[first as usize - 1];
        let back = named(first);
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
            let message = format!("`{name}` is tied, but {goes} {back}, which {why}");
            out.push(error(source, "E0503", *tie, message, Some(help)));
        }
    }
    out
}

/// A short bar of one line, and where it begins.
#[derive(Clone)]
pub struct Short {
    pub bar: u64,
    pub staff: String,
    pub lasts: Time,
    pub at: Span,
}

/// E0413, where two bars that meet in the order played do not fill their time signature together (D3), and E0401 for
/// a bar that is just too short: whatever comes next, a new bar begins there.
pub fn fits(
    source: &str,
    bars: &[Bar],
    (signs, jumps): (&[Sign], &[Mark]),
    short: &[Short],
    bar_named: &dyn Fn(u64) -> String,
) -> Vec<Diagnostic> {
    let named = |b: usize| bar_named(b as u64 + 1);
    let zero = Time::from_integer(0);
    let all = joins(bars);
    let mut seen: Vec<Span> = Vec::new();
    let mut parts: Vec<usize> = Vec::new();
    let mut out: Vec<Diagnostic> = Vec::new();
    for &(a, b, _) in all.iter().filter(|(.., fits)| !fits) {
        let bar = &bars[a];
        // What is wrong with the last bar of a section is wrong where it goes back to its upbeat, and said there.
        let starts_short = |s: usize| {
            let back = |j: &&(usize, Option<usize>, bool)| j.1 == Some(s) && !j.2 && j.0 >= s;
            bars[s].offset > zero && all.iter().any(|j| back(&j))
        };
        if b.is_none() && back_from(bars, a).is_some_and(starts_short) {
            continue;
        }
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
                        "{} lasts {}; {meter} needs {} more",
                        bar_of(&named(a), &s.staff),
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
        // The jump at its end that goes there, or the repeat.
        let mut here = jumps.iter().filter(|j| j.bar == a as u64 + 1);
        let jump = here.find(|j| match j.word {
            JumpWord::End(Jump::ToCoda) => b.is_some_and(|b| bars[b].coda),
            JumpWord::End(jump) if jump.goes_back() => {
                let segno = bars.iter().position(|b| b.segno);
                back && b == Some(segno.filter(|_| jump.to_segno()).unwrap_or(0))
                    && !(bars[a].repeat_end && back_from(bars, a) == b)
            }
            _ => false,
        });
        let what = jump.map_or("the repeat", |j| match j.called() {
            "D.S." => "the D.S.",
            _ => "the D.C.",
        });
        // The one that was played already, where the music goes on behind it.
        let mut here = jumps.iter().filter(|j| j.bar == a as u64 + 1);
        let is_over = here.find(|j| !back && j.word.goes_back());
        let goes_on = is_over.map(|j| match j.called() {
            "D.S." => ("D.S.", "ds-al-fine"),
            _ => ("D.C.", "dc-al-fine"),
        });
        let first = || short.iter().find(|s| s.bar == a as u64 + 1).map(|s| s.at);
        let at = jump.or(is_over).map(|j| j.span).or_else(|| sign(true));
        let at = at.or_else(|| sign(false)).or_else(first);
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
            Some(b) if bars[b].coda && starts(Some(b)) == zero && jump.is_some() => (
                format!("{bar_a} is {short} short, and the coda starts with a full bar"),
                format!("fill {bar_a}"),
            ),
            // What follows is no upbeat, but a new bar.
            Some(_) if back && starts(b) == zero => (
                format!("{bar_a} is {short} short, and {what} goes back to a full bar"),
                match jump {
                    Some(_) => format!(
                        "fill {bar_a}, or start {} with a pickup of {short}",
                        match b {
                            Some(0) => "the piece",
                            _ => "that bar",
                        }
                    ),
                    None => format!("fill {bar_a}, or start the section with a pickup of {short}"),
                },
            ),
            // Only behind a sign may a bar be short, so what follows a *D.C.* cannot begin with a pickup.
            Some(b) if starts(Some(b)) == zero && goes_on.is_some() => {
                let (called, word) = goes_on.expect("just looked");
                // The last bar may be short itself, by the upbeat of the piece.
                let after = match bars[b].filled() == bars[b].time.bar_length() {
                    true => format!(", and the bar after the {called} is a full one"),
                    false => String::new(),
                };
                (
                    format!("{bar_a} is {short} short{after}"),
                    format!("end the piece there, with `fine` and `{word}`"),
                )
            }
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
                        format!("on {what}, {bar_a} and {goes_to} make one bar, and it is {differ}")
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
    let closes = |bar: u64| {
        let mut here = all.iter().filter(|j| j.0 as u64 + 1 == bar);
        here.any(|j| matches!(j.1, None | Some(0)))
    };
    match bars[0].offset == zero {
        true => perhaps_an_upbeat(source, bars[0].time.bar_length(), short, closes, out),
        false => out,
    }
}

/// Where the first bar and the last are too short, and fill one bar together, the first is most likely an upbeat:
/// E0401 for it alone, with a help that says how to write one. `closes`: the bars after which the piece ends, or
/// starts again.
pub fn perhaps_an_upbeat(
    source: &str,
    full: Time,
    short: &[Short],
    closes: impl Fn(u64) -> bool,
    diags: Vec<Diagnostic>,
) -> Vec<Diagnostic> {
    let Some(first) = short.iter().find(|s| s.bar == 1) else {
        return diags;
    };
    let fills = |s: &&Short| s.bar > 1 && closes(s.bar) && s.lasts + first.lasts == full;
    let last: Vec<&Short> = short.iter().filter(fills).collect();
    if last.is_empty() {
        return diags;
    }
    let place = |s: &Short| crate::line_and_column(source, s.at);
    let is_at = |d: &Diagnostic, s: &Short| d.code == "E0401" && (d.line, d.column) == place(s);
    let kept = (diags.into_iter()).filter(|d| !last.iter().any(|s| is_at(d, s)));
    let helped = kept.map(|mut d| {
        if short.iter().any(|s| s.bar == 1 && is_at(&d, s)) {
            let silence = silence(full - first.lasts);
            d.help = Some(format!(
                "if it is an upbeat, write it as `block upbeat {{ … }}`, or else {silence}"
            ));
        }
        d
    });
    helped.collect()
}
