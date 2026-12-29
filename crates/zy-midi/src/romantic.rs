//! `style romantic` (contract 0.12, D14 to D16): how a performance grows into a much louder dynamic, and
//! how it plays a cadenza as one gesture. Only the performance knows it; what is written stays.

use crate::{THIRTY_SECOND, floor, to_ticks, velocity_at, velocity_of};
use std::collections::BTreeMap;
use zy_ir::{HairpinKind, Level, Part, Piece, Style, Time, Voice, is_struck};

/// How loud a note is before its marks, and what a player does with it after them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shaped {
    pub level: i16,
    /// Of a cadenza: it is never softer than 30.
    pub gesture: bool,
}

/// The way into a dynamic that is two words or more louder (D15).
struct Lead {
    from: Time,
    to: Time,
    /// The loudness before it, and how much louder it gets on the way.
    level: i64,
    rise: i64,
    /// For a left hand with the same dynamic as the right: until where it stays further under it.
    under: Option<Time>,
}

/// The ways into louder dynamics on one staff, in order.
fn leads(part: &Part, staff: usize) -> Vec<Lead> {
    let bars = &part.staves[staff].bars;
    let mut places: Vec<Time> = part.dynamics_of(staff).map(|(_, d)| d.at).collect();
    places.sort_unstable();
    places.dedup();
    let mut out = Vec::new();
    for &at in &places {
        let Some(level) = part.written_at(staff, at) else {
            continue;
        };
        let hairpin = part.hairpins_of(staff).find(|h| h.to == at);
        // `cresc { … } ff | fff` says that the second is sudden (contract 0.10, D3).
        if hairpin.is_some_and(|h| h.arrives.is_some()) {
            continue;
        }
        let before = hairpin.map_or_else(
            || part.level_before(staff, at),
            |h| part.starts_at(staff, h),
        );
        let Some(bar) = bars.iter().find(|b| b.start < at && at <= b.end()) else {
            continue;
        };
        if (level as usize) < before as usize + 2 {
            continue;
        }
        let ended = part.hairpins_of(staff).map(|h| h.to);
        let earlier = places.iter().copied().chain(ended).filter(|t| *t < at);
        let from = earlier.fold(at - bar.length / 2, Time::max);
        if hairpin.is_some_and(|h| h.from <= from) {
            continue;
        }
        let both = part.staves.len() == 2 && staff == 1 && part.written_at(0, at) == Some(level);
        let here = bars.iter().find(|b| b.start <= at && at < b.end());
        let loud = |l: Level| i64::from(velocity_of(l));
        out.push(Lead {
            from,
            to: at,
            level: loud(before),
            rise: loud(level) - loud(before) - if both { 8 } else { 0 },
            under: here.filter(|_| both).map(|b| b.end()),
        });
    }
    out
}

/// Small notes of a free bar, eight or more in a row, played as one (D16).
struct Gesture {
    from: Time,
    /// Where it is loudest and fastest.
    top: Time,
    to: Time,
    /// The dynamic it starts on.
    level: i64,
    /// Where each of its notes is struck, in order, and whether it is a sixteenth or shorter.
    notes: Vec<(Time, bool)>,
}

fn gestures(part: &Part, staff: usize, voice: &Voice) -> Vec<Gesture> {
    let small = |at: Time| voice.small.iter().any(|p| p.contains(at));
    // Until where an event is small: a tie may hold it on as a usual note.
    let small_until = |i: usize| {
        let at = voice.events[i].at.time;
        let end = at + voice.events[i].kind.length();
        let reach = voice
            .small
            .iter()
            .fold(at, |reach, p| if p.contains(reach) { p.to } else { reach });
        (reach.min(end), reach < end)
    };
    let mut out = Vec::new();
    for bar in part.staves[staff].bars.iter().filter(|b| b.free) {
        let events: Vec<usize> = (0..voice.events.len())
            .filter(|&i| (bar.start..bar.end()).contains(&voice.events[i].at.time))
            .filter(|&i| voice.events[i].kind.as_grace().is_none())
            .collect();
        let mut runs: Vec<Vec<usize>> = vec![Vec::new()];
        for &i in &events {
            let in_row = small(voice.events[i].at.time);
            if in_row {
                runs.last_mut().expect("one run").push(i);
            }
            if !in_row || small_until(i).1 {
                runs.push(Vec::new());
            }
        }
        for run in &runs {
            let sounds = |i: &&usize| voice.events[**i].kind.as_rest().is_none();
            let (Some(&first), Some(&last)) = (run.iter().find(sounds), run.iter().rfind(sounds))
            else {
                continue;
            };
            let struck = run.iter().filter(|&&i| is_struck(&voice.events, i));
            let notes: Vec<(Time, bool)> = struck
                .map(|&i| {
                    let event = &voice.events[i];
                    let short = event.kind.pieces().first().map(|d| d.printed());
                    let short = short.is_some_and(|l| l <= Time::new(1, 16));
                    (event.at.time, short)
                })
                .collect();
            if notes.len() < 8 {
                continue;
            }
            let from = voice.events[first].at.time;
            let to = small_until(last).0.min(bar.end());
            let ends = part.hairpins_of(staff);
            let ends = ends.filter(|h| h.kind == HairpinKind::Cresc).map(|h| h.to);
            let top = ends.filter(|&t| from < t && t <= to).max();
            out.push(Gesture {
                from,
                top: top.unwrap_or((from + to) / 2),
                to,
                level: velocity_at(part.loudness_at(staff, from)).into(),
                notes,
            });
        }
    }
    out
}

impl Gesture {
    /// The loudness of what is printed at `at`, before its marks. The first of each four notes stands
    /// out, and the others are lighter.
    fn level_at(&self, at: Time) -> i16 {
        // 22 + 0.33 d, 28 + 0.55 d and 33 + 0.14 d.
        let line = |base: i64, hundredths| Time::new(hundredths, 100) * self.level + base;
        let (first, top, last) = (line(22, 33), line(28, 55), line(33, 14));
        let between = |from: Time, to: Time, start: Time, end: Time| {
            from + (to - from) * (at - start) / (end - start)
        };
        let level = if at < self.top {
            between(first, top, self.from, self.top)
        } else if self.top < self.to {
            between(top, last, self.top, self.to)
        } else {
            top
        };
        let nth = self.notes.iter().position(|(t, _)| *t == at);
        let lighter = match nth.filter(|&n| self.notes[n].1).map(|n| n % 4) {
            Some(1 | 3) => 3 * self.level / 28,
            Some(2) => self.level / 16,
            _ => 0,
        };
        (floor(level) - lighter) as i16
    }
}

/// How one voice is shaped.
pub struct Shapes {
    leads: Vec<Lead>,
    gestures: Vec<Gesture>,
}

impl Shapes {
    pub fn of(piece: &Piece, part: &Part, staff: usize, voice: &Voice) -> Shapes {
        match piece.style {
            Some(Style::Romantic) => Shapes {
                leads: leads(part, staff),
                gestures: gestures(part, staff, voice),
            },
            None => Shapes {
                leads: Vec::new(),
                gestures: Vec::new(),
            },
        }
    }

    /// The loudness of a note printed at `at`, which is `written` without the style.
    pub fn at(&self, at: Time, written: u8) -> Shaped {
        if let Some(g) = self.gestures.iter().find(|g| g.from <= at && at < g.to) {
            return Shaped {
                level: g.level_at(at),
                gesture: true,
            };
        }
        let lead = self.leads.iter().find(|l| l.from <= at && at < l.to);
        let level = lead.map_or(i64::from(written), |l| {
            let done = (at - l.from) / (l.to - l.from);
            l.level + floor(Time::new(85, 100) * l.rise * done)
        });
        Shaped {
            level: level as i16,
            gesture: false,
        }
    }

    /// How much softer than written a left hand under the melody plays at `at`: 8 (contract 0.10, D8), or
    /// 16 in the bar of a dynamic it was led into.
    pub fn under(&self, at: Time) -> u8 {
        let further = |l: &Lead| l.under.is_some_and(|until| l.to <= at && at < until);
        if self.leads.iter().any(further) {
            16
        } else {
            8
        }
    }
}

/// `tempos` with the cadenzas of the piece played faster toward their top (D16): one tempo for each
/// thirty-second note, from the middle of it. Where two staves have one at the same time, the one that
/// starts first says how fast, the upper one if both do.
pub fn hurry(piece: &Piece, tempos: Vec<(i64, u32)>) -> Vec<(i64, u32)> {
    let mut all: Vec<Gesture> = Vec::new();
    for part in piece.parts.iter().filter(|_| piece.style.is_some()) {
        for (i, staff) in part.staves.iter().enumerate() {
            all.extend(staff.voices.iter().flat_map(|v| gestures(part, i, v)));
        }
    }
    all.sort_by_key(|g| g.from);
    let mut out: BTreeMap<i64, u32> = tempos.into_iter().collect();
    let mut done = Time::from_integer(0);
    for g in all {
        if g.from < done {
            continue;
        }
        done = g.to;
        let Some(end) = steady_until(piece, &g) else {
            continue;
        };
        let (from, to) = (to_ticks(g.from), to_ticks(end));
        let top = if g.top < end {
            g.top
        } else {
            (g.from + end) / 2
        };
        let top = to_ticks(top);
        let now =
            |out: &BTreeMap<i64, u32>, tick| out.range(..=tick).next_back().map(|(_, us)| *us);
        let after = now(&out, to);
        let mut bent = Vec::new();
        for cell in (from..to).step_by(THIRTY_SECOND as usize) {
            let next = (cell + THIRTY_SECOND).min(to);
            let middle = (cell + next) as f64 / 2.0;
            let way = if middle < top as f64 {
                (middle - from as f64) / (top - from) as f64
            } else {
                (to as f64 - middle) / (to - top) as f64
            };
            let speed = 1.0 + 0.8 * sine_squared(way);
            let changes = out.range(cell + 1..next).map(|(tick, us)| (*tick, *us));
            for (tick, us) in now(&out, cell)
                .map(|us| (cell, us))
                .into_iter()
                .chain(changes)
            {
                bent.push((tick, (f64::from(us) / speed).round() as u32));
            }
        }
        out.extend(bent);
        out.extend(after.map(|us| (to, us)));
    }
    let mut last = None;
    out.into_iter()
        .filter(|&(_, us)| last.replace(us) != Some(us))
        .collect()
}

/// Up to where a gesture bends the tempo: its end, or its first *rit.*, which has a curve of its own. None
/// when the writer says how fast it goes before that, or everyone waits there.
fn steady_until(piece: &Piece, g: &Gesture) -> Option<Time> {
    let stretches = piece.stretches();
    let slows = |s: &zy_ir::Stretch| s.bend.is_some_and(|(_, arrives)| arrives < s.tempo);
    let inside = |s: &&zy_ir::Stretch| g.from <= s.from && s.from < g.to;
    let rit = stretches.iter().filter(inside).find(|s| slows(s));
    let end = rit.map_or(g.to, |s| s.from);
    let bends = |s: &zy_ir::Stretch| s.bend.is_some_and(|(to, _)| s.from < end && g.from < to);
    let says = stretches
        .iter()
        .any(|s| g.from < s.from && s.from < end || bends(s));
    let (from, to) = (to_ticks(g.from), to_ticks(end));
    let waits = crate::holds(piece)
        .iter()
        .any(|h| h.from < to && from < h.to);
    (g.from < end && !says && !waits).then_some(end)
}

/// The square of the sine of `way` quarter turns, 0 to 1. Only the basic operations are used, so that every
/// machine, and WebAssembly, gives the same bits.
fn sine_squared(way: f64) -> f64 {
    let x = std::f64::consts::FRAC_PI_2 * way;
    let (mut term, mut sum) = (x, x);
    for n in 1..12 {
        let n = f64::from(2 * n);
        term *= -x * x / (n * (n + 1.0));
        sum += term;
    }
    sum * sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine() {
        for (way, squared) in [(0.0, 0.0), (1.0 / 3.0, 0.25), (0.5, 0.5), (1.0, 1.0)] {
            assert!((sine_squared(way) - squared).abs() < 1e-12, "{way}");
        }
    }
}
