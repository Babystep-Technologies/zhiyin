//! Repeats (contract 0.13): the order in which the bars are played, and the piece written out in it.

use crate::{
    Bar, Dynamic, Event, EventKind, Hairpin, Invalid, KeySpan, Level, Part, Pedal, Piece, Pitch,
    Position, Slur, Staff, TempoChange, TempoKind, Time, TrillEnd, Voice, fmt_time,
};
use std::borrow::Cow;

/// One bar as it is played: which of the piece's bars, counted from 0, and for which time, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Played {
    pub bar: usize,
    pub pass: u32,
}

/// The bars in the order they sound (contract 0.13, D5). A `:|` goes back to the last `|:`, or to the
/// beginning, once; one that closes an ending goes back as well, and then on to the next ending (D2).
pub fn play_order(bars: &[Bar]) -> Vec<Played> {
    let mut out = Vec::new();
    let mut start = 0;
    for (n, bar) in bars.iter().enumerate() {
        if bar.repeat_start {
            start = n;
        }
        out.push(Played { bar: n, pass: 1 });
        if bar.repeat_end {
            // Up to its first ending, if it has any.
            let endings = bars[start..=n].iter().position(|b| b.ending.is_some());
            let end = endings.map_or(n + 1, |body| start + body);
            let pass = bar.ending.unwrap_or(1) + 1;
            out.extend((start..end).map(|bar| Played { bar, pass }));
        }
    }
    out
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
        // The last one of a section that begins with an upbeat of its own has room for that.
        let goes_back = next.is_none() && out.iter().any(|(a, _, fits)| *a == now.bar && *fits);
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

/// Every ending but the first of a section starts behind another bar in the order played than in the
/// text: where it starts, and where the bar before its section's first ending ends.
pub fn later_endings(bars: &[Bar]) -> Vec<(Time, Time)> {
    let mut out = Vec::new();
    let mut body = Time::from_integer(0);
    for (n, bar) in bars.iter().enumerate() {
        if bar.ending.is_none() {
            body = bar.end();
        } else if n > 0 && bars[n - 1].ending.is_some() && bars[n - 1].ending != bar.ending {
            out.push((bar.start, body));
        }
    }
    out
}

/// Where the music goes back, or into an ending, from the bar that ends there: a dynamic that a hairpin
/// arrives at there is said once, and holds behind each of them.
pub fn is_a_join(bars: &[Bar], at: Time) -> bool {
    let next = |n: usize| bars.get(n + 1).and_then(|b| b.ending);
    let mut bars = bars.iter().enumerate();
    bars.any(|(n, b)| b.end() == at && (b.repeat_end || b.ending.is_none() && next(n).is_some()))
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
        if !bars.iter().any(|b| b.repeat_end) {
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
        if !bars.iter().any(|b| b.repeat_end) {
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
        let written = self.tempo_changes.iter().rev().filter(|c| c.at < at);
        let main = written.clone().find_map(|c| match c.kind {
            TempoKind::Tempo { tempo, .. } | TempoKind::Again { main: tempo, .. } => Some(tempo),
            _ => None,
        });
        (self.tempo_before(at), main.unwrap_or(self.tempo))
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
                    TempoKind::Rit { to } => TempoKind::Rit {
                        to: *to + run.later,
                    },
                    TempoKind::Accel { to } => TempoKind::Accel {
                        to: *to + run.later,
                    },
                    kind => kind.clone(),
                },
            }));
        }
        so_far.tempo_changes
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
        let later = later_endings(bars);
        let starts = (bars.iter().enumerate())
            .filter(|(n, b)| b.repeat_start || *n > 0 && bars[n - 1].ending != b.ending)
            .map(|(_, b)| b.start);
        let places: Vec<Time> = starts.chain(goes_back.iter().map(|g| g.0)).collect();
        let into: Vec<Time> = later.iter().map(|(_, body)| *body).collect();
        let crossed = |from: Time, to: Time| places.iter().find(|p| from < **p && **p < to);
        let bends = self.tempo_changes.iter().filter_map(|c| match c.kind {
            TempoKind::Rit { to } | TempoKind::Accel { to } => Some((c.at, to)),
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
        let is_last = n + 1 == runs.len();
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
                ..bar.clone()
            });
        }
        let here = staff.clefs.iter().filter(|c| run.has(c.at));
        clefs.extend(here.map(|c| crate::ClefChange {
            at: c.at + run.later,
            ..*c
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
