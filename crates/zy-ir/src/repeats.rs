//! Repeats (contract 0.13): the order in which the bars are played, and the piece written out in it.

use crate::{
    Bar, Dynamic, Event, EventKind, Hairpin, Invalid, Jump, KeySpan, Level, Part, Pedal, Piece,
    Pitch, Position, Slur, Staff, TempoChange, TempoKind, Time, TrillEnd, Voice, fmt_time,
};
use std::borrow::Cow;

/// One bar as it is played: which of the piece's bars, counted from 0, and for which time, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Played {
    pub bar: usize,
    pub pass: u32,
}

/// The bars in the order they sound (contract 0.13, D5). A `:|` goes back to the last `|:`, or to the
/// beginning, once, or as often as its `times` says (contract 0.14, D6); one that closes an ending goes back as well, and then on to the next ending (D2).
///
/// A *D.C.* or *D.S.* waits for the last pass of a section that ends there. From where it goes back to, no
/// repeat is taken again and only the last ending is played, up to the *Fine*, or to the *To Coda* and on from
/// the coda. What was not played before is played with its repeats.
pub fn play_order(bars: &[Bar]) -> Vec<Played> {
    let mut order = Vec::new();
    let Some((jump, start)) = jump_back(bars) else {
        play_with_repeats(bars, 0..bars.len(), &mut order);
        return passes(order);
    };
    play_with_repeats(bars, 0..jump + 1, &mut order);
    let is_last_ending = |n: usize| {
        let mut later = bars[n..].iter();
        let next = later.find(|b| b.ending != bars[n].ending);
        bars[n].ending.is_none() || next.is_none_or(|b| b.ending.is_none())
    };
    for n in (start..=jump).filter(|&n| is_last_ending(n)) {
        order.push(n);
        match bars[n].jump {
            Some(Jump::Fine) => return passes(order),
            Some(Jump::ToCoda) => break,
            _ => {}
        }
    }
    play_with_repeats(bars, jump + 1..bars.len(), &mut order);
    passes(order)
}

/// The bar whose end goes back, and the one it goes back to.
pub(crate) fn jump_back(bars: &[Bar]) -> Option<(usize, usize)> {
    let is_back = |b: &Bar| b.jump.filter(|j| j.goes_back());
    let at = bars.iter().position(|b| is_back(b).is_some())?;
    let to_segno = is_back(&bars[at])?.to_segno();
    let segno = bars.iter().position(|b| b.segno);
    Some((at, segno.filter(|_| to_segno).unwrap_or(0)))
}

fn play_with_repeats(bars: &[Bar], part: std::ops::Range<usize>, order: &mut Vec<usize>) {
    let mut start = part.start;
    for n in part {
        let bar = &bars[n];
        if bar.repeat_start {
            start = n;
        }
        order.push(n);
        if bar.repeat_end {
            // Up to its first ending, if it has any.
            let endings = bars[start..=n].iter().position(|b| b.ending.is_some());
            let again = start..endings.map_or(n + 1, |body| start + body);
            for _ in 1..bar.times.unwrap_or(2) {
                order.extend(again.clone());
            }
        }
    }
}

/// Which time each bar is played.
fn passes(order: Vec<usize>) -> Vec<Played> {
    let mut times: Vec<u32> = vec![0; order.iter().max().map_or(0, |last| last + 1)];
    let played = order.into_iter().map(|bar| {
        times[bar] += 1;
        Played {
            bar,
            pass: times[bar],
        }
    });
    played.collect()
}

/// Where two bars meet in the order played (contract 0.13, D3), and whether they fit: one that ends short of its
/// time signature goes on with what starts there, and one that is full with the beginning of a bar. Each pair
/// once, by their places counted from 0; the last bar meets nothing, and is full or short by the upbeat,
/// of the piece or of the section it closes.
pub fn joins(bars: &[Bar]) -> Vec<(usize, Option<usize>, bool)> {
    let order = play_order(bars);
    let mut out: Vec<(usize, Option<usize>, bool)> = Vec::new();
    for (n, now) in order.iter().enumerate() {
        let next = order.get(n + 1).map(|p| p.bar);
        let bar = &bars[now.bar];
        let whole = bar.filled() == bar.time.bar_length();
        let starts = next.map_or(bars[0].offset, |b| bars[b].offset);
        let zero = Time::from_integer(0);
        // The last one of a section that begins with an upbeat of its own has room for that, in every ending.
        let back = back_from(bars, now.bar).filter(|b| bars[*b].offset > zero);
        let goes_back = next.is_none()
            && (out.iter().any(|(a, _, fits)| *a == now.bar && *fits)
                || back.is_some_and(|b| bar.filled() == bars[b].offset));
        let fits = match whole {
            _ if goes_back => true,
            true => next.is_none() || starts == zero,
            false => starts > zero && bar.filled() == starts,
        };
        if !out.iter().any(|(a, b, _)| (*a, *b) == (now.bar, next)) {
            out.push((now.bar, next, fits));
        }
    }
    out
}

/// Where the repeated section starts that a bar closes: one with a `:|`, or one in an ending.
pub fn back_from(bars: &[Bar], at: usize) -> Option<usize> {
    if !bars[at].repeat_end && bars[at].ending.is_none() {
        return None;
    }
    let start = bars[..=at].iter().rposition(|b| b.repeat_start);
    Some(start.unwrap_or(0))
}

/// Bars that are played one after the other as they are written.
struct Run {
    /// The first bar and the last, counted from 0.
    first: usize,
    last: usize,
    /// From where to where it is written.
    from: Time,
    to: Time,
    /// How much later it is played.
    later: Time,
}

impl Run {
    fn has(&self, at: Time) -> bool {
        self.from <= at && at < self.to
    }
}

fn runs(bars: &[Bar]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let mut now = Time::from_integer(0);
    for Played { bar: n, .. } in play_order(bars) {
        let bar = &bars[n];
        match out.last_mut() {
            Some(run) if run.last + 1 == n => (run.last, run.to) = (n, bar.end()),
            _ => out.push(Run {
                first: n,
                last: n,
                from: bar.start,
                to: bar.end(),
                later: now - bar.start,
            }),
        }
        now += bar.length;
    }
    out
}

/// Every ending but the first of a section, and the coda, start behind another bar in the order played than in
/// the text: where each starts, and where that other bar ends, the one before its section's first ending or the
/// one with *To Coda*.
pub fn later_endings(bars: &[Bar]) -> Vec<(Time, Time)> {
    let mut out = Vec::new();
    let mut body = Time::from_integer(0);
    let leaves = bars.iter().find(|b| b.jump == Some(Jump::ToCoda));
    for (n, bar) in bars.iter().enumerate() {
        if let Some(leaves) = leaves.filter(|_| bar.coda) {
            out.push((bar.start, leaves.end()));
        }
        if bar.ending.is_none() {
            body = bar.end();
        } else if n > 0 && bars[n - 1].ending.is_some() && bars[n - 1].ending != bar.ending {
            out.push((bar.start, body));
        }
    }
    out
}

/// Where the music goes back, or into an ending or the coda, from the bar that ends there, or stops at the *Fine*:
/// a dynamic that a hairpin arrives at there is said once, and holds behind each of them.
pub fn is_a_join(bars: &[Bar], at: Time) -> bool {
    let next = |n: usize| bars.get(n + 1).and_then(|b| b.ending);
    let mut bars = bars.iter().enumerate();
    bars.any(|(n, b)| {
        b.end() == at
            && (b.repeat_end || b.jump.is_some() || b.ending.is_none() && next(n).is_some())
    })
}

/// Whether the bars are played once each, as they are written.
fn is_as_written(bars: &[Bar]) -> bool {
    !bars.iter().any(|b| b.repeat_end) && jump_back(bars).is_none()
}

impl Voice {
    /// What sounds at the start of a bar: the pitches struck or held there; none for a rest or a grace note.
    pub fn pitches_at(&self, at: Time) -> Vec<Pitch> {
        let here =
            |e: &&Event| e.at.time == at || e.at.time < at && at < e.at.time + e.kind.length();
        match self.events.iter().find(here).map(|e| &e.kind) {
            Some(EventKind::Note { pitch, .. }) => vec![*pitch],
            Some(EventKind::Chord { notes, .. }) => notes.iter().map(|n| n.pitch).collect(),
            _ => Vec::new(),
        }
    }

    /// The pitches that are tied over the barline at `at`.
    pub fn tied_over(&self, at: Time) -> Vec<Pitch> {
        let ends = |e: &Event| e.at.time + e.kind.length();
        let mut out = Vec::new();
        for e in self.events.iter().filter(|e| e.at.time < at) {
            match &e.kind {
                EventKind::Note {
                    pitch, tie_next, ..
                } if ends(e) > at || ends(e) == at && *tie_next => out.push(*pitch),
                EventKind::Chord { notes, .. } if ends(e) == at => {
                    out.extend(notes.iter().filter(|n| n.tie_next).map(|n| n.pitch));
                }
                _ => {}
            }
        }
        out
    }
}

impl Part {
    /// The dynamic a staff has reached where the music goes back at `at`, when nothing says it there.
    fn level_out_of(&self, staff: usize, at: Time) -> Level {
        match self.hairpins_of(staff).find(|h| h.to == at) {
            Some(h) => {
                let start = self.starts_at(staff, h);
                let goes = h.arrives.filter(|&end| h.goes(start, end));
                goes.unwrap_or_else(|| h.next_level(start))
            }
            None => self.level_before(staff, at),
        }
    }
}

impl Piece {
    /// The bars, which every staff has alike.
    fn bars(&self) -> &[Bar] {
        let staff = self.parts.iter().flat_map(|p| &p.staves).next();
        staff.map_or(&[], |s| &s.bars)
    }

    /// The bars in the order they sound.
    pub fn play_order(&self) -> Vec<Played> {
        play_order(self.bars())
    }

    /// The same music written out in the order it is played (contract 0.13, D5): what it sounds like is
    /// what this sounds like. A piece without repeats is its own.
    ///
    /// An event played again gets an id of its own, `printed_id` of which is the one on the page. A
    /// note that is tied into over a `:|` is one sound with the note before it.
    pub fn unfold(&self) -> Cow<'_, Piece> {
        let bars = self.bars();
        if is_as_written(bars) {
            return Cow::Borrowed(self);
        }
        let runs = runs(bars);
        let again = self.ids_apart();
        Cow::Owned(Piece {
            title: self.title.clone(),
            tempo: self.tempo,
            tempo_mark: self.tempo_mark.clone(),
            tempo_changes: self.unfold_tempos(&runs),
            ornaments: self.ornaments,
            final_rit: self.final_rit,
            style: self.style,
            parts: (self.parts.iter())
                .map(|part| Part {
                    id: part.id.clone(),
                    instrument: part.instrument.clone(),
                    staves: (unfold_dynamics(part, &runs).into_iter().enumerate())
                        .map(|(i, marks)| unfold_staff(part, i, &runs, again, marks))
                        .collect(),
                    pedals: unfold_pedals(&part.pedals, &runs),
                })
                .collect(),
        })
    }

    /// Where the unfolded piece has for the first time what is written at `at`.
    pub fn first_heard(&self, at: Time) -> Time {
        let bars = self.bars();
        if is_as_written(bars) {
            return at;
        }
        let runs = runs(bars);
        let run = runs.iter().find(|r| r.has(at)).or(runs.last());
        run.map_or(at, |r| at + r.later)
    }

    /// The dynamic that a hairpin of part `p`, staff `i`, starts from the first time it is played.
    pub fn heard_from(&self, p: usize, i: usize, h: &Hairpin) -> Level {
        let from = self.first_heard(h.from);
        let to = from + (h.to - h.from);
        self.unfold().parts[p].starts_at(i, &Hairpin { from, to, ..*h })
    }

    /// The id on the page of an event of the unfolded piece.
    pub fn printed_id(&self, id: u32) -> u32 {
        id % self.ids_apart()
    }

    /// How far apart the ids of an event and the same one played again are.
    fn ids_apart(&self) -> u32 {
        let staves = self.parts.iter().flat_map(|p| &p.staves);
        let voices = staves.flat_map(|s| &s.voices);
        let ids = voices.flat_map(|v| {
            let ends = v.trill_ends.iter().flat_map(|t| &t.notes).map(|n| n.id);
            v.events.iter().map(|e| e.id).chain(ends)
        });
        ids.max().map_or(1, |id| id + 1)
    }

    /// The tempo just before `at`, and the one an `a-tempo` there goes back to.
    fn tempo_into(&self, at: Time) -> (Time, Time) {
        (self.tempo_before(at), self.main_tempo(|c| c < at))
    }

    /// The tempo that `tempo "Più mosso"`, change `k`, is measured from (contract 0.13, D8): the one an
    /// `a-tempo` there would go back to, the first time it is played.
    pub fn tempo_before_change(&self, k: usize) -> Time {
        let at = self.tempo_changes[k].at;
        let so_far = Piece {
            tempo_changes: self.tempo_changes[..k].to_vec(),
            parts: Vec::new(),
            title: None,
            tempo_mark: None,
            ..*self
        };
        let sound = Piece {
            tempo_changes: so_far.unfold_tempos(&runs(self.bars())),
            ..so_far
        };
        sound.main_tempo(|c| c <= self.first_heard(at))
    }

    /// The last tempo written with `tempo` where `holds`.
    fn main_tempo(&self, holds: impl Fn(Time) -> bool) -> Time {
        let mut written = self.tempo_changes.iter().rev().filter(|c| holds(c.at));
        let main = written.find_map(|c| match c.kind {
            TempoKind::Tempo { tempo, .. } | TempoKind::Again { main: tempo, .. } => Some(tempo),
            _ => None,
        });
        main.unwrap_or(self.tempo)
    }

    fn unfold_tempos(&self, runs: &[Run]) -> Vec<TempoChange> {
        // What is written out so far.
        let mut so_far = Piece {
            tempo_changes: Vec::new(),
            parts: Vec::new(),
            title: None,
            tempo_mark: None,
            ..*self
        };
        for (n, run) in runs.iter().enumerate() {
            let here = || self.tempo_changes.iter().filter(|c| run.has(c.at));
            let now = run.from + run.later;
            let says =
                here().any(|c| c.at == run.from && matches!(c.kind, TempoKind::Tempo { .. }));
            // Where a *rit.* ends at the sign, how fast it is by then depends on what comes next.
            if let Some(at) = heard_before(runs, n).filter(|_| !says) {
                let (tempo, main) = so_far.tempo_into(at);
                let mut bends = so_far.stretches().into_iter().filter_map(|s| s.bend);
                if bends.any(|(to, _)| to == now) || so_far.tempo_into(now) != (tempo, main) {
                    so_far.tempo_changes.push(TempoChange {
                        at: now,
                        kind: TempoKind::Again { tempo, main },
                    });
                }
            }
            let out = &mut so_far.tempo_changes;
            out.extend(here().map(|c| TempoChange {
                at: c.at + run.later,
                kind: match &c.kind {
                    TempoKind::Rit { to, words } => TempoKind::Rit {
                        to: *to + run.later,
                        words: words.clone(),
                    },
                    TempoKind::Accel { to, words } => TempoKind::Accel {
                        to: *to + run.later,
                        words: words.clone(),
                    },
                    kind => kind.clone(),
                },
            }));
        }
        so_far.tempo_changes
    }

    /// Invariant 32 (contract 0.14, D4): every staff has the names of sections at the same bars, and none is empty.
    pub(crate) fn validate_sections(&self) -> Result<(), Invalid> {
        let of = |s: &Staff| -> Vec<Option<String>> {
            s.bars.iter().map(|b| b.section.clone()).collect()
        };
        let mut staves = self.parts.iter().flat_map(|p| &p.staves);
        let Some(first) = staves.next().map(of) else {
            return Ok(());
        };
        if staves.any(|s| of(s) != first) {
            return Err(Invalid("the staves have different sections".into()));
        }
        if first.iter().flatten().any(|name| name.trim().is_empty()) {
            return Err(Invalid("the name of a section is empty".into()));
        }
        Ok(())
    }

    /// Invariant 33 (contract 0.14, D6): `times` is 3 or more, at the end of a section without endings, and
    /// the same on every staff.
    pub(crate) fn validate_times(&self) -> Result<(), Invalid> {
        let of = |s: &Staff| -> Vec<Option<u32>> { s.bars.iter().map(|b| b.times).collect() };
        let bars = self.parts.iter().flat_map(|p| &p.staves);
        if bars
            .clone()
            .any(|s| of(s) != of(self.parts[0].staves.first().unwrap_or(s)))
        {
            return Err(Invalid("the staves are repeated differently".into()));
        }
        let fits = |b: &Bar| b.repeat_end && b.ending.is_none() && b.times > Some(2);
        match (bars.flat_map(|s| &s.bars)).find(|b| b.times.is_some() && !fits(b)) {
            Some(b) => {
                let number = b.number;
                Err(Invalid(format!(
                    "bar {number}: `times` is not in its place"
                )))
            }
            None => Ok(()),
        }
    }

    /// Invariant 30 (contract 0.13, D4): every staff has its jumps at the same bars. A piece has at most one
    /// that goes back, one segno, one coda, one *Fine* and one *To Coda*, and none of the others without the first.
    /// It goes back behind the last pass of a section or outside of one, to the beginning or to a segno
    /// before it, which stands in no ending. *Fine* or *To Coda* is on the way from there; the coda starts right
    /// behind the jump, and no bar is never played. No tie goes over the *Fine*.
    pub(crate) fn validate_jumps(&self) -> Result<(), Invalid> {
        let bars = self.bars();
        let err = |msg: &str| Err(Invalid(msg.into()));
        let of = |s: &Staff| -> Vec<(bool, bool, Option<Jump>)> {
            s.bars.iter().map(|b| (b.segno, b.coda, b.jump)).collect()
        };
        let mut staves = self.parts.iter().flat_map(|p| &p.staves);
        let first = staves.clone().next().map(of);
        if staves.any(|s| Some(of(s)) != first) {
            return err("the staves have different jumps");
        }
        let all = |is: &dyn Fn(&Bar) -> bool| -> Vec<usize> {
            (0..bars.len()).filter(|&n| is(&bars[n])).collect()
        };
        let back = all(&|b| b.jump.is_some_and(Jump::goes_back));
        let (segno, coda) = (all(&|b| b.segno), all(&|b| b.coda));
        let fine = all(&|b| b.jump == Some(Jump::Fine));
        let leaves = all(&|b| b.jump == Some(Jump::ToCoda));
        if [&back, &segno, &coda, &fine, &leaves]
            .iter()
            .any(|n| n.len() > 1)
        {
            return err("a jump is there twice");
        }
        let Some((at, to)) = jump_back(bars) else {
            return match [segno, coda, fine, leaves].iter().all(Vec::is_empty) {
                true => Ok(()),
                false => err("nothing goes back to a segno, a coda or a Fine"),
            };
        };
        let jump = bars[at].jump.expect("it goes back");
        let has = (!fine.is_empty(), !leaves.is_empty(), !coda.is_empty());
        let fits = match jump {
            Jump::DcAlFine | Jump::DsAlFine => has == (true, false, false),
            Jump::DcAlCoda | Jump::DsAlCoda => has == (false, true, true),
            _ => has.1 == has.2 && !(has.0 && has.1),
        };
        let in_ending = segno.iter().any(|&n| bars[n].ending.is_some());
        if !fits || jump.to_segno() == segno.is_empty() || to > at || in_ending {
            return err("a jump does not have what it goes to");
        }
        // A section is still open where a `:|` comes before the next `|:`, and in an ending where another bar
        // of that or of a later one comes next.
        let goes_on = bars.get(at + 1).is_some_and(|b| b.ending.is_some());
        let mut later = bars[at + 1..].iter();
        let sign = later.find(|b| b.repeat_start || b.repeat_end);
        let is_inside = sign.is_some_and(|b| !b.repeat_start) && !bars[at].repeat_end;
        if goes_on || is_inside {
            return err("a jump goes back from inside a section");
        }
        let order = play_order(bars);
        let once_more = |n: usize| order.iter().filter(|p| p.bar == n).count() > 1;
        let on_the_way = |n: usize| to <= n && n < at && once_more(n);
        if !fine.iter().chain(&leaves).all(|&n| on_the_way(n)) {
            return err("the music does not come to its Fine or To Coda");
        }
        if coda.iter().any(|&n| n != at + 1) {
            return err("the coda is not right behind the jump");
        }
        if (0..bars.len()).any(|n| order.iter().all(|p| p.bar != n)) {
            return err("a bar is never played");
        }
        let mut voices = self
            .parts
            .iter()
            .flat_map(|p| &p.staves)
            .flat_map(|s| &s.voices);
        let ends: Vec<Time> = fine.iter().map(|&n| bars[n].end()).collect();
        if voices.any(|v| ends.iter().any(|&end| !v.tied_over(end).is_empty())) {
            return err("a note is tied over the Fine");
        }
        Ok(())
    }

    /// Invariant 29 (contract 0.13, D3): wherever two bars meet in the order played, they fit.
    pub(crate) fn validate_joins(&self) -> Result<(), Invalid> {
        let bars = self.bars();
        for (a, b, fits) in joins(bars) {
            if !fits {
                let next = b.map_or("the end".into(), |b| format!("bar {}", bars[b].number));
                return Err(Invalid(format!(
                    "bar {} and {next} do not fill their time signature together",
                    bars[a].number
                )));
            }
        }
        Ok(())
    }

    /// Invariant 27 (contract 0.13, D1): every staff has its repeat signs at the same bars. A `|:` has a
    /// `:|` after it and before the next `|:`; only the first `:|` may have none before it. A slur, a
    /// hairpin, an `8va`, a small passage, a *rit.*, an *accel.* or the pedal may end or start at a sign,
    /// but does not go over one, only the pedal over a `|:`. What is tied over a `:|` is also what the
    /// section starts with.
    ///
    /// Endings (D2): at least one bar of the section is before the first; they follow each other from 1, two
    /// or more, and each but the last closes with `:|`. Nothing goes into or out of one but a tie.
    pub(crate) fn validate_repeats(&self) -> Result<(), Invalid> {
        let bars = self.bars();
        let err = |msg: String| Err(Invalid(msg));
        let signs = |s: &Staff| -> Vec<(bool, bool, Option<u32>)> {
            let signs = (s.bars.iter()).map(|b| (b.repeat_start, b.repeat_end, b.ending));
            signs.collect()
        };
        let mut staves = self.parts.iter().flat_map(|p| &p.staves);
        let first = staves.clone().next().map(signs);
        if staves.any(|s| Some(signs(s)) != first) {
            return err("the staves have different repeat signs".into());
        }
        let (mut open, mut any) = (None, false);
        let mut goes_back: Vec<(Time, Time)> = Vec::new();
        for (n, bar) in bars.iter().enumerate() {
            let before = n.checked_sub(1).map(|b| &bars[b]);
            let was = before.and_then(|b| b.ending);
            let next = bars.get(n + 1).and_then(|b| b.ending);
            let fits = match bar.ending {
                None => true,
                Some(1) if was.is_none() => before.is_some() && !bar.repeat_start,
                Some(_) if was == bar.ending => {
                    !bar.repeat_start && !before.is_some_and(|b| b.repeat_end)
                }
                Some(k) => {
                    let goes_back = before.is_some_and(|b| b.repeat_end);
                    k > 1 && was == Some(k - 1) && goes_back && !bar.repeat_start
                }
            };
            // An ending that closes with `:|` has the next one behind it, and only that.
            let closes = bar.ending.is_none()
                || match bar.repeat_end {
                    true => next == bar.ending.map(|k| k + 1),
                    false => next == bar.ending || next.is_none() && bar.ending != Some(1),
                };
            if !fits || !closes {
                return err(format!("the ending at bar {} does not fit", bar.number));
            }
            if let (Some(k), true) = (bar.ending, bar.repeat_end)
                && k > 1
            {
                let start = goes_back.last().map(|g: &(Time, Time)| g.1);
                goes_back.push((bar.end(), start.expect("the ending before goes back")));
                continue;
            }
            if bar.repeat_start && open.replace(bar.start).is_some() {
                return err(format!(
                    "the repeat at bar {} is inside another",
                    bar.number
                ));
            }
            if bar.repeat_end {
                let zero = Time::from_integer(0);
                let Some(start) = open.take().or((!any).then_some(zero)) else {
                    return err(format!(
                        "the repeat that ends bar {} has no start",
                        bar.number
                    ));
                };
                any = true;
                goes_back.push((bar.end(), start));
            }
        }
        if open.is_some() {
            return err("the last repeat has no end".into());
        }
        goes_back.extend(jump_back(bars).map(|(at, to)| (bars[at].end(), bars[to].start)));
        let later = later_endings(bars);
        let changes = |n: usize| n > 0 && bars[n - 1].ending != bars[n].ending;
        let jumps = |n: usize| n > 0 && bars[n - 1].jump.is_some();
        let starts = (bars.iter().enumerate())
            .filter(|(n, b)| b.repeat_start || b.segno || changes(*n) || jumps(*n))
            .map(|(_, b)| b.start);
        let places: Vec<Time> = starts.chain(goes_back.iter().map(|g| g.0)).collect();
        let into: Vec<Time> = later.iter().map(|(_, body)| *body).collect();
        let crossed = |from: Time, to: Time| places.iter().find(|p| from < **p && **p < to);
        let bends = self.tempo_changes.iter().filter_map(|c| match c.kind {
            TempoKind::Rit { to, .. } | TempoKind::Accel { to, .. } => Some((c.at, to)),
            _ => None,
        });
        let mut passages: Vec<(Time, Time)> = bends.collect();
        for part in &self.parts {
            for pedal in &part.pedals {
                let up = pedal.up.unwrap_or_else(|| self.length());
                let over = |at: &Time| pedal.down < *at && *at < up;
                if goes_back.iter().any(|(at, _)| over(at)) || into.iter().any(over) {
                    return err(format!("part {}: a pedal goes on over a repeat", part.id));
                }
            }
            for staff in &part.staves {
                passages.extend(staff.hairpins.iter().map(|h| (h.from, h.to)));
                passages.extend(staff.octaves.iter().map(|l| (l.from, l.to)));
                for voice in &staff.voices {
                    passages.extend(voice.small.iter().map(|p| (p.from, p.to)));
                    let place = |id| voice.events.iter().find(|e| e.id == id);
                    passages.extend(staff.slurs.iter().filter_map(|s| {
                        let last = place(s.last)?;
                        Some((place(s.first)?.at.time, last.at.time + last.kind.length()))
                    }));
                    for (at, start) in &goes_back {
                        let begins = voice.pitches_at(*start);
                        // Behind an ending that goes back, the text goes on with another bar than the music.
                        let mut ends = later.iter().map(|(start, _)| start);
                        let on = |e: &Event| e.at.time < *at && *at < e.at.time + e.kind.length();
                        if ends.any(|e| e == at) && voice.events.iter().any(on) {
                            return err(format!(
                                "staff {}: a note goes on over an ending",
                                staff.id
                            ));
                        }
                        if voice.tied_over(*at).iter().any(|p| !begins.contains(p)) {
                            return err(format!(
                                "staff {}: a tie over the repeat at {} is not in its first bar",
                                staff.id,
                                fmt_time(*at)
                            ));
                        }
                    }
                }
            }
        }
        match passages.iter().find_map(|(from, to)| crossed(*from, *to)) {
            Some(at) => err(format!(
                "something goes over the repeat at {}",
                fmt_time(*at)
            )),
            None => Ok(()),
        }
    }
}

/// Each time the pedal is down in the piece written out: it comes up where the music goes back.
fn unfold_pedals(pedals: &[Pedal], runs: &[Run]) -> Vec<Pedal> {
    let mut out = Vec::new();
    for (n, run) in runs.iter().enumerate() {
        let is_last = n + 1 == runs.len();
        out.extend(pedals.iter().filter(|p| run.has(p.down)).map(|p| Pedal {
            down: p.down + run.later,
            up: match p.up {
                Some(up) => Some(up.min(run.to) + run.later),
                None => (!is_last).then_some(run.to + run.later),
            },
        }));
    }
    out
}

/// Where a run starts, if the music goes back there: when it was there the first time. The first time it comes
/// to an ending it goes on from the bar before, as if that were the next bar.
fn heard_before(runs: &[Run], n: usize) -> Option<Time> {
    let at = runs[n].from;
    let first = runs[..n].iter().find(|r| r.has(at));
    first.map(|r| at + r.later)
}

/// The dynamics and hairpins of each staff written out. Where the music goes back, the dynamic is the one the
/// place had the first time (D6), which is said again if it is another by then.
fn unfold_dynamics(part: &Part, runs: &[Run]) -> Vec<(Vec<Dynamic>, Vec<Hairpin>)> {
    let bars = part.staves.first().map_or(&[][..], |s| &s.bars);
    // What is written out so far.
    let empty = |s: &Staff| Staff {
        dynamics: Vec::new(),
        hairpins: Vec::new(),
        bars: Vec::new(),
        voices: Vec::new(),
        ..s.clone()
    };
    let mut so_far = Part {
        pedals: Vec::new(),
        id: part.id.clone(),
        instrument: part.instrument.clone(),
        staves: part.staves.iter().map(empty).collect(),
    };
    for (n, run) in runs.iter().enumerate() {
        // What stands at the end of the text; at the *Fine*, that is for the next bar.
        let is_last = n + 1 == runs.len() && run.last + 1 == bars.len();
        let now = run.from + run.later;
        let says = |i: usize| part.staves[i].dynamics.iter().any(|d| d.at == run.from);
        let again = |i: usize| -> Option<Dynamic> {
            let before = &runs[n.checked_sub(1)?];
            let mut ends = part.staves[i].hairpins.iter();
            let arrives = ends.any(|h| h.to == before.to && h.arrives.is_some());
            let is_now = so_far.level_out_of(i, now);
            let level = heard_before(runs, n).map_or(is_now, |at| so_far.level_before(i, at));
            (!says(i) && (arrives || level != is_now)).then_some(Dynamic {
                at: now,
                level,
                one_hand: part.staves.len() > 1,
            })
        };
        let again: Vec<Option<Dynamic>> = (0..part.staves.len()).map(again).collect();
        for ((staff, again), out) in part.staves.iter().zip(again).zip(&mut so_far.staves) {
            out.dynamics.extend(again);
            let here = staff.dynamics.iter();
            let here = here.filter(|d| run.has(d.at) || is_last && d.at == run.to);
            out.dynamics.extend(here.map(|d| Dynamic {
                at: d.at + run.later,
                ..*d
            }));
            let here = staff.hairpins.iter().filter(|h| run.has(h.from));
            out.hairpins.extend(here.map(|h| Hairpin {
                from: h.from + run.later,
                to: h.to + run.later,
                ..*h
            }));
        }
    }
    // Where the music stops at the *Fine*, what a hairpin arrives at is the last dynamic of the piece.
    if let Some(run) = runs.last().filter(|run| run.last + 1 < bars.len()) {
        let end = run.to + run.later;
        for staff in &mut so_far.staves {
            let mut last = staff.hairpins.iter_mut().filter(|h| h.to == end);
            if let Some(level) = last.find_map(|h| h.arrives.take()) {
                staff.dynamics.push(Dynamic {
                    at: end,
                    level,
                    one_hand: part.staves.len() > 1,
                });
            }
        }
    }
    // `cresc { … } ff :|`, where the very same dynamic comes next: that one stands there by itself.
    let joins = |h: &Hairpin| {
        let mut here = runs.iter().filter(|r| r.has(h.from - r.later));
        here.any(|r| is_a_join(bars, h.to - r.later))
    };
    let out = so_far.staves.into_iter().map(|staff| {
        let dynamics = staff.dynamics;
        let hairpins = staff.hairpins.into_iter().map(|h| {
            let stands = |l: &Level| dynamics.iter().any(|d| d.at == h.to && d.level == *l);
            Hairpin {
                arrives: h.arrives.filter(|l| !(joins(&h) && stands(l))),
                ..h
            }
        });
        let hairpins = hairpins.collect();
        (dynamics, hairpins)
    });
    out.collect()
}

fn unfold_staff(
    part: &Part,
    i: usize,
    runs: &[Run],
    again: u32,
    (dynamics, hairpins): (Vec<Dynamic>, Vec<Hairpin>),
) -> Staff {
    let staff = &part.staves[i];
    let mut bars: Vec<Bar> = Vec::new();
    let mut keys: Vec<KeySpan> = Vec::new();
    let mut clefs = Vec::new();
    let mut octaves = Vec::new();
    let mut words = Vec::new();
    let mut key_now = None;
    for run in runs {
        for (n, bar) in (run.first..).zip(&staff.bars[run.first..=run.last]) {
            // What goes on in the middle of a bar belongs to the bar before it (0.13, D3).
            let goes_on = bar.offset > Time::from_integer(0);
            let before = bars.last_mut().filter(|_| goes_on);
            let is_new = before.is_none();
            if let Some(before) = before {
                before.length += bar.length;
            }
            let place = bars.len() as u32 + u32::from(is_new);
            let key = staff.keys.iter().rfind(|k| k.from_bar as usize <= n + 1);
            let key = key.and_then(|k| k.key);
            if key != key_now {
                key_now = key;
                keys.pop_if(|k| k.from_bar == place);
                keys.push(KeySpan {
                    from_bar: place,
                    key,
                });
            }
            if !is_new {
                continue;
            }
            let number = match bars.last() {
                Some(before) => before.number + 1,
                None => u32::from(!goes_on),
            };
            bars.push(Bar {
                number,
                start: bar.start + run.later,
                repeat_start: false,
                repeat_end: false,
                ending: None,
                segno: false,
                coda: false,
                jump: None,
                ..bar.clone()
            });
        }
        let here = staff.clefs.iter().filter(|c| run.has(c.at));
        clefs.extend(here.map(|c| crate::ClefChange {
            at: c.at + run.later,
            ..*c
        }));
        let here = staff.words.iter().filter(|w| run.has(w.at));
        words.extend(here.map(|w| crate::Words {
            at: w.at + run.later,
            ..w.clone()
        }));
        let here = staff.octaves.iter().filter(|l| run.has(l.from));
        octaves.extend(here.map(|l| crate::OctaveLine {
            from: l.from + run.later,
            to: l.to + run.later,
            ..*l
        }));
    }
    let mut slurs = Vec::new();
    let mut voices = Vec::new();
    for voice in &staff.voices {
        let (voice, names) = unfold_voice(voice, runs, again);
        for n in 0..runs.len() {
            for slur in &staff.slurs {
                let named = |id| names.iter().find(|x| (x.0, x.1) == (n, id)).map(|x| x.2);
                if let (Some(first), Some(last)) = (named(slur.first), named(slur.last)) {
                    slurs.push(Slur { first, last });
                }
            }
        }
        voices.push(voice);
    }
    Staff {
        id: staff.id.clone(),
        clef: staff.clef,
        bars,
        keys,
        dynamics,
        hairpins,
        words,
        slurs,
        clefs,
        octaves,
        voices,
    }
}

/// The voice written out, and for each event of each run, by its number and id, what it is called there.
fn unfold_voice(voice: &Voice, runs: &[Run], again: u32) -> (Voice, Vec<(usize, u32, u32)>) {
    let mut events: Vec<Event> = Vec::new();
    let mut names: Vec<(usize, u32, u32)> = Vec::new();
    let mut tuplets = Vec::new();
    let mut small = Vec::new();
    let mut trill_ends = Vec::new();
    for (n, run) in runs.iter().enumerate() {
        // A tie that goes back over the repeat sign, into the first event of this run.
        let before = n.checked_sub(1).map(|b| runs[b].to);
        let mut tied_in = before.map_or(Vec::new(), |at| voice.tied_over(at));
        for (event, written) in cut_to(voice, run) {
            let id = event.id + again * (visits(runs, n, event.at.time.max(run.from)));
            let event = Event {
                id,
                at: Position {
                    time: event.at.time + run.later,
                    order: event.at.order,
                },
                ..event
            };
            let mut called = id;
            let joined = match (&event.kind, events.last_mut().map(|e| (e.id, &mut e.kind))) {
                (
                    EventKind::Note {
                        pitch,
                        written,
                        tied,
                        tie_next,
                        marks,
                        ..
                    },
                    Some((
                        held,
                        EventKind::Note {
                            pitch: before,
                            tied: pieces,
                            tie_next: on,
                            marks: kept,
                            ..
                        },
                    )),
                ) if tied_in.contains(pitch) && before == pitch => {
                    pieces.push(*written);
                    pieces.extend(tied);
                    *on = *tie_next;
                    // It is sounding already, so only what belongs to its end is left.
                    kept.extend(marks.iter().filter(|m| m.at_end()));
                    called = held;
                    true
                }
                (
                    EventKind::Chord { notes, .. },
                    Some((
                        _,
                        EventKind::Note {
                            pitch, tie_next, ..
                        },
                    )),
                ) if tied_in.contains(pitch) && notes.iter().any(|n| n.pitch == *pitch) => {
                    *tie_next = true;
                    false
                }
                _ => false,
            };
            tied_in.clear();
            names.push((n, written, called));
            if !joined {
                events.push(event);
            }
        }
        tuplets.extend(
            voice
                .tuplets
                .iter()
                .filter(|t| run.has(t.from))
                .map(|t| crate::Tuplet {
                    from: t.from + run.later,
                    to: t.to + run.later,
                    ..*t
                }),
        );
        small.extend(
            voice
                .small
                .iter()
                .filter(|p| run.has(p.from))
                .map(|p| crate::Passage {
                    from: p.from + run.later,
                    to: p.to + run.later,
                }),
        );
        for end in &voice.trill_ends {
            let called = names.iter().find(|x| (x.0, x.1) == (n, end.after));
            let Some(after) = called.map(|x| x.2) else {
                continue;
            };
            // A trill that began before the repeat sign is not struck again behind it.
            let last = events.iter().position(|e| e.id == after).unwrap_or(0);
            if trills(&events, last) {
                let more = after - after % again;
                trill_ends.push(TrillEnd {
                    after,
                    notes: (end.notes.iter())
                        .map(|note| crate::EndNote {
                            id: note.id + more,
                            ..*note
                        })
                        .collect(),
                });
            }
        }
    }
    let voice = Voice {
        events,
        tuplets,
        small,
        trill_ends,
    };
    (voice, names)
}

/// How often what is written at `at` was played before run `n`.
fn visits(runs: &[Run], n: usize, at: Time) -> u32 {
    runs[..n].iter().filter(|r| r.has(at)).count() as u32
}

/// Whether a trill sounds on event `i`: its own, or one that ties bring there.
fn trills(events: &[Event], mut i: usize) -> bool {
    loop {
        if events[i].kind.as_ornament().is_some() {
            return true;
        }
        let tied = |e: &Event| match &e.kind {
            EventKind::Note { tie_next, .. } => *tie_next,
            EventKind::Chord { notes, .. } => notes.iter().any(|n| n.tie_next),
            _ => false,
        };
        match i.checked_sub(1) {
            Some(before) if tied(&events[before]) => i = before,
            _ => return false,
        }
    }
}

/// The events of a run, with the ids they are written with. A tied note that goes over one of its ends
/// is cut there, and keeps the marks on its part.
fn cut_to<'a>(voice: &'a Voice, run: &'a Run) -> impl Iterator<Item = (Event, u32)> + 'a {
    voice.events.iter().filter_map(|e| {
        let ends = e.at.time + e.kind.length();
        if e.at.time >= run.to || ends <= run.from && !run.has(e.at.time) {
            return None;
        }
        let EventKind::Note {
            pitch,
            written,
            tied,
            tie_next,
            ornament,
            finger,
            marks,
        } = &e.kind
        else {
            return Some((e.clone(), e.id));
        };
        if run.from <= e.at.time && ends <= run.to {
            return Some((e.clone(), e.id));
        }
        let mut at = e.at.time;
        let mut pieces = Vec::new();
        for piece in std::iter::once(written).chain(tied) {
            if run.has(at) {
                pieces.push(*piece);
            }
            at += piece.value();
        }
        let (starts, ends) = (run.from <= e.at.time, ends <= run.to);
        let marks = marks
            .iter()
            .filter(|m| if m.at_end() { ends } else { starts });
        let kind = EventKind::Note {
            pitch: *pitch,
            written: *pieces.first()?,
            tied: pieces[1..].to_vec(),
            tie_next: *tie_next && ends,
            ornament: ornament.filter(|_| starts),
            finger: finger.filter(|_| starts),
            marks: marks.copied().collect(),
        };
        let at = Position {
            time: e.at.time.max(run.from),
            order: e.at.order,
        };
        Some((
            Event {
                at,
                kind,
                ..e.clone()
            },
            e.id,
        ))
    })
}
