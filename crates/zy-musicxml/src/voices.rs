//! What the voices of a staff share on the page (contract 0.12, D3): the side of their stems, and the
//! signs, which a reader takes from left to right over the whole staff, whichever voice prints them.

use crate::{Placed, Slot, Stem, accidental_name};
use std::collections::{HashMap, HashSet};
use zy_ir::{Jump, Letter, Octave, Pitch, Staff, Time};

/// A line or space of the staff.
type Line = (Letter, i8);

impl Placed {
    /// How long it lasts in the bar: nothing for a grace note.
    pub(crate) fn length(&self) -> Time {
        match self.what {
            Slot::Note { written, .. } => written.value(),
            Slot::Rest { length, .. } => length,
            Slot::Grace { .. } => Time::from_integer(0),
        }
    }

    /// Whether it is one of the small notes that end a trill.
    pub(crate) fn ends_trill(&self) -> bool {
        matches!(
            self.what,
            Slot::Grace {
                ends_trill: true,
                ..
            }
        )
    }

    fn pitch(&self) -> Option<Pitch> {
        match self.what {
            Slot::Note { pitch, .. } | Slot::Grace { pitch, .. } => Some(pitch),
            Slot::Rest { .. } => None,
        }
    }
}

/// The place on the staff of a note, by the octave it is printed in: under an `8va` one lower than it sounds.
fn printed(pitch: Pitch, octave: Option<Octave>) -> Line {
    let away = match octave {
        Some(Octave::Up) => -1,
        Some(Octave::Down) => 1,
        None => 0,
    };
    (pitch.letter, pitch.octave + away)
}

/// Where two voices both print something, the upper one's stems go up and the lower one's down.
/// Where one is hidden, the other is drawn as if it were alone. A beam has one side for all its notes.
pub(crate) fn share_staff(voices: &mut [Vec<Placed>]) {
    let [upper, lower] = voices else { return };
    let printed = |voice: &[Placed]| -> Vec<(Time, Time)> {
        let there = voice.iter().filter(|p| !p.is_hidden());
        let spans = there.map(|p| (p.at, p.at + p.length()));
        spans.filter(|(from, to)| from < to).collect()
    };
    let spans = [printed(upper), printed(lower)];
    for (voice, others, stem) in [(upper, &spans[1], Stem::Up), (lower, &spans[0], Stem::Down)] {
        let meets = |p: &Placed| {
            let next = others.partition_point(|(_, to)| *to <= p.at);
            let end = p.at + p.length();
            others
                .get(next)
                .is_some_and(|(from, _)| *from < end || *from == p.at)
        };
        // What is drawn together: a chord, the notes under one beam, a grace note with its note, and a
        // trill with its end.
        let (mut first, mut beamed) = (0, false);
        for i in 0..voice.len() {
            let grace = matches!(voice[i].what, Slot::Grace { .. });
            if !grace && !is_later_of_chord(&voice[i]) {
                beamed = matches!(voice[i].beams[0], Some("begin" | "continue"));
            }
            let goes_on = |p: &Placed| is_later_of_chord(p) || p.ends_trill();
            let before_its_note = grace && !voice[i].ends_trill();
            if before_its_note || beamed || voice.get(i + 1).is_some_and(goes_on) {
                continue;
            }
            let together = &mut voice[first..=i];
            if together.iter().any(meets) {
                let shown = together.iter_mut().filter(|p| !p.is_hidden());
                shown.for_each(|p| p.stem = Some(stem));
            }
            first = i + 1;
        }
    }
}

fn is_later_of_chord(placed: &Placed) -> bool {
    matches!(placed.what, Slot::Note { chord: true, .. })
}

/// Decides every `<accidental>` of a staff. A sign is printed where a note's alteration differs from the
/// one in force for its letter and printed octave in this bar (P1), in whichever voice that was printed, and
/// where a note of the other voice that sounds with it is altered differently. Reminders are in
/// parentheses (K5).
pub(crate) fn print_signs(staff: &Staff, voices: &mut [Vec<Placed>]) {
    // Letters and octaves that ended the previous bar altered away from their key, which earns a
    // courtesy sign in the next bar (C1).
    let mut ended: HashSet<Line> = HashSet::new();
    // The same of the bar before the endings, which each of them goes on from.
    let mut body: HashSet<Line> = HashSet::new();
    let mut ending = None;
    // And of the bar with *To Coda*, which the coda goes on from.
    let mut leaves: HashSet<Line> = HashSet::new();
    for (n, bar) in staff.bars.iter().enumerate() {
        if bar.ending != ending {
            match (ending, bar.ending) {
                (None, _) => body = ended.clone(),
                (_, Some(_)) => ended = body.clone(),
                _ => {}
            }
            ending = bar.ending;
        }
        if n > 0 && staff.bars[n - 1].jump == Some(Jump::ToCoda) {
            leaves = ended.clone();
        }
        if bar.coda {
            ended = leaves.clone();
        }
        let mut spans = staff.keys.iter();
        let key = spans
            .rfind(|k| k.from_bar as usize <= n + 1)
            .and_then(|k| k.key);
        let from_key = |letter: Letter| key.map_or(0, |k| k.alter_for(letter));
        // The order in which a reader meets the notes: grace notes before the notes at their place.
        let mut order: Vec<(Time, bool, usize, usize)> = Vec::new();
        for (v, voice) in voices.iter().enumerate() {
            let from = voice.partition_point(|p| p.at < bar.start);
            let to = voice.partition_point(|p| p.at < bar.start + bar.length);
            order.extend((from..to).map(|i| {
                let is_note = !matches!(voice[i].what, Slot::Grace { .. });
                // The end of a trill stands where its note ends.
                let mut before = voice[from..i].iter().rev();
                let main = before.find(|p| !p.ends_trill());
                let main = main.filter(|_| voice[i].ends_trill());
                let at = main.map_or(voice[i].at, |p| p.at + p.length());
                (at, is_note, v, i)
            }));
        }
        order.sort_unstable();
        // The alteration in force for each line of the staff, once a note has stood there; none where
        // the voices disagree. The barline resets it (A4), and a plain letter starts with the key's.
        let mut in_force: HashMap<Line, Option<i8>> = HashMap::new();
        // Tied-over notes that sound away from the key: they count as altered at the barline, so the
        // next bar's first plain note of that letter gets a reminder.
        let mut carried: HashSet<Line> = HashSet::new();
        for (at, is_note, v, i) in order {
            let Some(pitch) = voices[v][i].pitch() else {
                continue;
            };
            let octave = voices[v][i].octave;
            let line = printed(pitch, octave);
            let plain = from_key(pitch.letter);
            // The tie carries the sign: this piece prints none and changes nothing about the signs in
            // force (A4).
            if matches!(voices[v][i].what, Slot::Note { tie_stop: true, .. }) {
                if pitch.alter != plain {
                    carried.insert(line);
                }
                continue;
            }
            // A note of the other voice on the same line, altered differently, that sounds here too, or a
            // grace note beside this one.
            let differs = |p: &&Placed| {
                let same_line = |q: Pitch| printed(q, p.octave) == line && q.alter != pitch.alter;
                is_note != matches!(p.what, Slot::Grace { .. }) && p.pitch().is_some_and(same_line)
            };
            let mut others = voices.iter().enumerate().filter(|(o, _)| *o != v);
            let clash = others.find_map(|(_, voice)| {
                let next = voice.partition_point(|p| p.at <= at);
                let before = voice[..next].iter().rev();
                let mut here = before.take_while(|p| p.at == at || p.at + p.length() > at);
                here.find(differs).map(|p| {
                    let held = matches!(p.what, Slot::Note { tie_stop: true, .. });
                    p.at == at && !held
                })
            });
            // C2: an earlier note of this letter, in another octave, was altered.
            let other_octave_altered = in_force
                .iter()
                .any(|(&(l, o), &a)| l == pitch.letter && o != line.1 && a != Some(plain));
            let before = in_force.get(&line).copied();
            let struck_together = clash == Some(true);
            in_force.insert(line, (!struck_together).then_some(pitch.alter));
            // What a player would take the neighbours of an ornament for, off the page.
            if let Slot::Note {
                ornament: Some(ornament),
                ..
            } = voices[v][i].what
            {
                let unsaid = |neighbour: Option<Pitch>, up: bool, signed: bool| {
                    let there = neighbour?;
                    // Written in the ornament's brackets (contract 0.12, D11).
                    if signed {
                        return Some(there.alter);
                    }
                    let from_key = Some(from_key(there.letter));
                    let read = *in_force.get(&printed(there, octave)).unwrap_or(&from_key);
                    let key = |alter: i8| Pitch { alter, ..there }.midi();
                    // Always a semitone away at least (contract 0.8, D5).
                    let read = read.map(|alter| match up {
                        true => key(alter).max(pitch.midi() + 1),
                        false => key(alter).min(pitch.midi() - 1),
                    });
                    (read != Some(there.midi())).then_some(there.alter)
                };
                voices[v][i].small = [
                    unsaid(ornament.above, true, ornament.above_signed),
                    unsaid(ornament.below, false, ornament.below_signed),
                ];
            }
            let sign = accidental_name(pitch.alter);
            let needed = before.unwrap_or(Some(plain)) != Some(pitch.alter) || clash.is_some();
            voices[v][i].sign = if needed {
                format!("        <accidental>{sign}</accidental>\n")
            } else if before.is_none() && (ended.contains(&line) || other_octave_altered) {
                format!("        <accidental parentheses=\"yes\">{sign}</accidental>\n")
            } else {
                String::new()
            };
        }
        ended = in_force
            .iter()
            .filter(|&(&(l, _), &a)| a != Some(from_key(l)))
            .map(|(&line, _)| line)
            .chain(carried)
            .collect();
    }
}
