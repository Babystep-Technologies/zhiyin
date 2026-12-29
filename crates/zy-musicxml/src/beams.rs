//! Which notes a beam joins (contract 0.11, D1): those shorter than a quarter, next to each other in
//! one beat, and plain eighths of neighbouring beats within a half note, or in 3/4 within the bar.
//! A tuplet has a beam of its own (contract 0.12, D1).

use crate::{Placed, Slot};
use zy_ir::{Bar, Time, TimeSig, Tuplet};

/// What each beam line does at a note, the eighths' line first (see `beam_states`).
pub(crate) type Beams = [Option<&'static str>; 4];

/// What starts in one beat of a bar.
struct Beat {
    start: Time,
    /// No note or rest in it is dotted, shorter than an eighth or in a tuplet.
    plain: bool,
    /// How many notes with a flag start in it.
    flagged: usize,
}

/// Joins the notes of every bar of a staff. Grace notes neither break a beam nor join it (rule 5).
pub(crate) fn beam_bars(bars: &[Bar], tuplets: &[Tuplet], placed: &mut [Placed]) {
    let mut next = 0;
    for bar in bars {
        let first = next;
        next += placed[first..].partition_point(|p| p.at < bar.start + bar.length);
        // One index per note, chord or rest: a chord's first note stands for all of it.
        let columns: Vec<usize> = (first..next)
            .filter(|&i| {
                !matches!(
                    placed[i].what,
                    Slot::Grace { .. } | Slot::Note { chord: true, .. }
                )
            })
            .collect();
        for run in runs(bar, tuplets, &columns, placed) {
            beam_group(placed, &run);
        }
    }
}

/// The tuplet a place belongs to.
fn tuplet_at(tuplets: &[Tuplet], at: Time) -> Option<usize> {
    let next = tuplets.partition_point(|t| t.from <= at);
    next.checked_sub(1).filter(|&n| at < tuplets[n].to)
}

/// Marks where each tuplet starts and ends: with a bracket, unless one beam joins all its notes.
pub(crate) fn mark_tuplets(tuplets: &[Tuplet], placed: &mut [Placed]) {
    for tuplet in tuplets {
        let from = placed.partition_point(|p| p.at < tuplet.from);
        let to = placed.partition_point(|p| p.at < tuplet.to);
        let is_column =
            |p: &Placed| !matches!(p.what, Slot::Grace { .. } | Slot::Note { chord: true, .. });
        let columns: Vec<usize> = (from..to).filter(|&i| is_column(&placed[i])).collect();
        let (Some(&first), Some(&last)) = (columns.first(), columns.last()) else {
            continue;
        };
        let one_beam = columns.iter().all(|&i| {
            let place = match i {
                _ if i == first => "begin",
                _ if i == last => "end",
                _ => "continue",
            };
            placed[i].beams[0] == Some(place)
        });
        placed[first].tuplet.start = true;
        placed[first].tuplet.bracket = !one_beam;
        placed[first].tuplet.number = tuplet.number;
        placed[last].tuplet.stop = true;
    }
}

/// The notes of a bar in the groups their beams make; a note alone, or a rest, is a group of one.
fn runs(bar: &Bar, tuplets: &[Tuplet], columns: &[usize], placed: &[Placed]) -> Vec<Vec<usize>> {
    let group = |i: usize| tuplet_at(tuplets, placed[i].at);
    // An upbeat counts from the end of its bar (contract 0.13, D3).
    let beat_no = |i: usize| beat_number(bar.time, placed[i].at - bar.start + bar.offset);
    let last = columns
        .iter()
        .map(|&i| beat_no(i))
        .max()
        .map_or(0, |n| n + 1);
    let mut beats: Vec<Beat> = (0..last)
        .map(|n| Beat {
            start: beat_start(bar.time, n),
            plain: true,
            flagged: 0,
        })
        .collect();
    for &i in columns {
        let beat = &mut beats[beat_no(i)];
        beat.plain &= is_plain(&placed[i]) && group(i).is_none();
        beat.flagged += usize::from(levels(&placed[i]) > 0);
    }
    // Whether a beam goes from one note to the next.
    let goes_on = |a: usize, b: usize| {
        if levels(&placed[a]) == 0 || levels(&placed[b]) == 0 {
            return false;
        }
        // A small note and a usual one have no beam together (contract 0.12, D7).
        if placed[a].is_small != placed[b].is_small {
            return false;
        }
        let (own, next) = (group(a), group(b));
        if own.is_some() || next.is_some() {
            return own == next;
        }
        let (one, two) = (beat_no(a), beat_no(b));
        one == two
            || span(bar.time).is_some_and(|span| {
                let place = |beat: usize| (beats[beat].start / span).to_integer();
                // In 3/4 only whole beats join, so that the bar does not look like 6/8.
                let whole = |beat: usize| {
                    beats[beat].flagged == 2 || (bar.time.beats, bar.time.unit) != (3, 4)
                };
                place(one) == place(two) && [one, two].iter().all(|&b| beats[b].plain && whole(b))
            })
    };
    let mut out: Vec<Vec<usize>> = Vec::new();
    for &i in columns {
        match out.last_mut() {
            Some(run) if goes_on(run[run.len() - 1], i) => run.push(i),
            _ => out.push(vec![i]),
        }
    }
    out
}

/// How many beam lines a note has: none for a rest, or a quarter or longer.
fn levels(placed: &Placed) -> u8 {
    match placed.what {
        Slot::Note { written, .. } | Slot::Grace { written, .. } => beam_levels(written.base),
        Slot::Rest { .. } => 0,
    }
}

/// Whether a note or rest is an eighth or longer, and not dotted.
fn is_plain(placed: &Placed) -> bool {
    match placed.what {
        Slot::Note { written, .. } | Slot::Grace { written, .. } => {
            written.base <= 8 && written.dots == 0
        }
        // A rest for the whole bar has no written length.
        Slot::Rest { written, .. } => written.is_none_or(|w| w.base <= 8 && w.dots == 0),
    }
}

/// How long a beat is (rule 2), and how many the bar has. An odd eighth or sixteenth that is left
/// over belongs to the last one.
fn beat(time: TimeSig) -> (Time, usize) {
    let per_beat = match (time.unit, time.beats % 3) {
        (8.., 0) => 3,
        (8.., _) => 2,
        _ => {
            return (
                Time::new(1, 4),
                usize::from(time.beats) * 4 / usize::from(time.unit),
            );
        }
    };
    let length = Time::new(per_beat, i64::from(time.unit));
    (length, (usize::from(time.beats) / per_beat as usize).max(1))
}

/// The beat a place in the bar belongs to, counted from 0. A free bar longer than its time signature counts
/// on as if another bar began there (contract 0.12, D6).
fn beat_number(time: TimeSig, at: Time) -> usize {
    let (length, count) = beat(time);
    let bars = (at / time.bar_length()).to_integer();
    let at = at - time.bar_length() * bars;
    bars as usize * count + ((at / length).to_integer() as usize).min(count - 1)
}

/// Where beat `n` starts in the bar.
fn beat_start(time: TimeSig, n: usize) -> Time {
    let (length, count) = beat(time);
    time.bar_length() * (n / count) as i64 + length * (n % count) as i64
}

/// The stretch in which plain eighths join across beats (rule 3), if this time has one.
fn span(time: TimeSig) -> Option<Time> {
    match (time.beats, time.unit) {
        (_, 2) | (2 | 4, 4) => Some(Time::new(1, 2)),
        (3, 4) => Some(Time::new(3, 4)),
        _ => None,
    }
}

/// How many beams a note of this base has: one for an eighth, two for a sixteenth.
fn beam_levels(base: u8) -> u8 {
    match base {
        8 => 1,
        16 => 2,
        32 => 3,
        64 => 4,
        _ => 0,
    }
}

/// What each beam does at note `k` of a beamed group, whose notes have `levels` beams each. A
/// beam joins the neighbours that have it too; with none, it is a short hook, forward on the
/// group's first note and backward on any other.
fn beam_states(levels: &[u8], k: usize) -> Beams {
    std::array::from_fn(|n| {
        let has = |j: usize| levels.get(j).is_some_and(|&l| usize::from(l) > n);
        if levels.len() < 2 || !has(k) {
            return None;
        }
        Some(match (k > 0 && has(k - 1), has(k + 1)) {
            (false, true) => "begin",
            (true, true) => "continue",
            (true, false) => "end",
            (false, false) if k == 0 => "forward hook",
            (false, false) => "backward hook",
        })
    })
}

/// Writes the beams of one group into its notes, whose places in `placed` are `group`.
pub(crate) fn beam_group(placed: &mut [Placed], group: &[usize]) {
    let levels: Vec<u8> = group.iter().map(|&i| levels(&placed[i])).collect();
    for (k, &i) in group.iter().enumerate() {
        placed[i].beams = beam_states(&levels, k);
    }
}
