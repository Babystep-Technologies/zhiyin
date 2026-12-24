//! The interval speller and chord names (contract 0.6, D2 to D6).
//!
//! A chord name is a root, a quality and some alterations. Each note is an interval above the
//! root, written as letter steps and semitones, so spelling follows the letters: C augmented is
//! C E G-sharp (never A-flat), E-flat minor is E-flat G-flat B-flat.

use zy_ir::{Letter, Pitch};

/// An interval: letter steps above the root (a third is 2, a fifth 4) and semitones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Interval {
    steps: i32,
    semis: i32,
}

const fn iv(steps: i32, semis: i32) -> Interval {
    Interval { steps, semis }
}

const M2: Interval = iv(1, 2);
const MIN3: Interval = iv(2, 3);
const MAJ3: Interval = iv(2, 4);
const P4: Interval = iv(3, 5);
const D5: Interval = iv(4, 6);
const P5: Interval = iv(4, 7);
const A5: Interval = iv(4, 8);
const M6: Interval = iv(5, 9);
const D7: Interval = iv(6, 9);
const MIN7: Interval = iv(6, 10);
const MAJ7: Interval = iv(6, 11);
const M9: Interval = iv(8, 14);
const P11: Interval = iv(10, 17);
const M13: Interval = iv(12, 21);

/// The qualities of D2: each with the intervals above the root.
const QUALITIES: &[(&str, &[Interval])] = &[
    ("maj", &[MAJ3, P5]),
    ("m", &[MIN3, P5]),
    ("dim", &[MIN3, D5]),
    ("aug", &[MAJ3, A5]),
    ("sus2", &[M2, P5]),
    ("sus4", &[P4, P5]),
    ("6", &[MAJ3, P5, M6]),
    ("m6", &[MIN3, P5, M6]),
    ("7", &[MAJ3, P5, MIN7]),
    ("maj7", &[MAJ3, P5, MAJ7]),
    ("m7", &[MIN3, P5, MIN7]),
    ("m7b5", &[MIN3, D5, MIN7]),
    ("dim7", &[MIN3, D5, D7]),
    ("9", &[MAJ3, P5, MIN7, M9]),
    ("maj9", &[MAJ3, P5, MAJ7, M9]),
    ("m9", &[MIN3, P5, MIN7, M9]),
    ("11", &[MAJ3, P5, MIN7, M9, P11]),
    ("13", &[MAJ3, P5, MIN7, M9, M13]),
    ("add9", &[MAJ3, P5, M9]),
];

/// The alterations of D4: replace or add a degree, or remove one.
const ALTERATIONS: &[&str] = &["b5", "#5", "b9", "#9", "#11", "b13", "no3", "no5"];

/// Every quality, in the order of D2, for the help of E0113.
pub fn quality_names() -> String {
    let names: Vec<&str> = QUALITIES.iter().map(|(n, _)| *n).collect();
    let (last, first) = names.split_last().expect("qualities");
    format!("{} and {last}", first.join(", "))
}

/// Every alteration, for the help of E0113.
pub fn alteration_names() -> String {
    let (last, first) = ALTERATIONS.split_last().expect("alterations");
    format!("{} and {last}", first.join(", "))
}

pub fn is_quality(word: &str) -> bool {
    QUALITIES.iter().any(|(n, _)| *n == word)
}

pub fn is_alteration(word: &str) -> bool {
    ALTERATIONS.contains(&word)
}

/// The short form of a long quality name (`major7` is `maj7`), for the help of E0113.
pub fn short_form(word: &str) -> Option<&'static str> {
    Some(match word {
        "major7" => "maj7",
        "minor7" => "m7",
        "major9" => "maj9",
        "minor9" => "m9",
        "major" => "maj",
        "minor" | "min" => "m",
        "dominant7" => "7",
        "diminished" => "dim",
        "augmented" => "aug",
        "half-diminished" => "m7b5",
        "M" => "maj",
        "M7" => "maj7",
        "M9" => "maj9",
        _ => return None,
    })
}

/// The E0113 for a word where a quality belongs, as a help, when it is plain what was meant: a
/// long form, capitals, or an alteration joined to the quality (contract 0.7, D11).
pub fn quality_help(word: &str) -> Option<String> {
    if let Some(short) = short_form(word) {
        return Some(format!("write `{short}`"));
    }
    let lower = word.to_ascii_lowercase();
    if lower != word {
        if is_quality(&lower) {
            return Some(format!("qualities are lowercase: `{lower}`"));
        }
        if let Some(short) = short_form(&lower) {
            return Some(format!("write `{short}`"));
        }
    }
    // The longest quality first: `m7b5b9` is `m7b5 b9`.
    let mut starts: Vec<&str> = QUALITIES
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| word.starts_with(n))
        .collect();
    starts.sort_by_key(|n| std::cmp::Reverse(n.len()));
    starts.into_iter().find_map(|quality| {
        let words = split_alterations(&word[quality.len()..])?;
        Some(match words.len() {
            1 => format!(
                "write the alteration as its own word: `{quality} {}`",
                words[0]
            ),
            _ => format!(
                "write each alteration as its own word: `{quality} {}`",
                words.join(" ")
            ),
        })
    })
}

/// The help for alterations run together, `b9#11`, where an alteration belongs.
pub fn alteration_help(word: &str) -> Option<String> {
    let words = split_alterations(word).filter(|w| w.len() > 1)?;
    Some(format!(
        "write each alteration as its own word: `{}`",
        words.join(" ")
    ))
}

/// `b9#11` as `b9` and `#11`; None when it is not alterations from end to end.
fn split_alterations(text: &str) -> Option<Vec<&'static str>> {
    let mut rest = text;
    let mut words = Vec::new();
    while !rest.is_empty() {
        let word = ALTERATIONS.iter().find(|a| rest.starts_with(**a))?;
        words.push(*word);
        rest = &rest[word.len()..];
    }
    (!words.is_empty()).then_some(words)
}

/// The word of a chord name that gives a note: the alteration that writes it, else the quality.
pub fn giver<'a>(
    root: (Letter, i8),
    quality: &'a str,
    alterations: &'a [String],
    note: Pitch,
) -> &'a str {
    let root = Pitch {
        letter: root.0,
        alter: root.1,
        octave: 4,
    };
    alterations
        .iter()
        .rev()
        .find(|word| {
            alteration(word)
                .and_then(|(_, change)| above(root, change?).ok())
                .is_some_and(|p| p.letter == note.letter && p.alter == note.alter)
        })
        .map_or(quality, String::as_str)
}

/// Why a name cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    /// A note would need more than two sharps or flats.
    TooManyAccidentals(String),
    /// The bass is not a note of the chord; the chord's notes are named for the help.
    BassNotInChord(Vec<String>),
}

const LETTERS: [Letter; 7] = [
    Letter::C,
    Letter::D,
    Letter::E,
    Letter::F,
    Letter::G,
    Letter::A,
    Letter::B,
];

fn index(letter: Letter) -> i32 {
    LETTERS.iter().position(|l| *l == letter).expect("a letter") as i32
}

/// The root's note a given interval above it, spelled by letter.
fn above(root: Pitch, interval: Interval) -> Result<Pitch, NameError> {
    let at = index(root.letter) + interval.steps;
    let letter = LETTERS[(at % 7) as usize];
    let octave = i32::from(root.octave) + at / 7;
    let natural = 12 * (octave + 1) + letter.semitone();
    let alter = root.midi() + interval.semis - natural;
    if !(-2..=2).contains(&alter) {
        return Err(NameError::TooManyAccidentals(pitch_class(Pitch {
            letter,
            alter: alter.clamp(-3, 3) as i8,
            octave: octave as i8,
        })));
    }
    Ok(Pitch {
        letter,
        alter: alter as i8,
        octave: octave as i8,
    })
}

/// `C`, `F#`, `Bb`: a note's letter and sign, without its octave.
pub fn pitch_class(p: Pitch) -> String {
    let sign = match p.alter {
        2 => "##",
        1 => "#",
        -1 => "b",
        -2 => "bb",
        3.. => "###",
        i8::MIN..=-3 => "bbb",
        0 => "",
    };
    format!("{}{sign}", p.letter.as_str())
}

/// The degree an alteration changes, in letter steps, and the interval it puts there (none for
/// `no3` and `no5`, which remove the degree).
fn alteration(word: &str) -> Option<(i32, Option<Interval>)> {
    Some(match word {
        "b5" => (4, Some(iv(4, 6))),
        "#5" => (4, Some(iv(4, 8))),
        "b9" => (8, Some(iv(8, 13))),
        "#9" => (8, Some(iv(8, 15))),
        "#11" => (10, Some(iv(10, 18))),
        "b13" => (12, Some(iv(12, 20))),
        "no3" => (2, None),
        "no5" => (4, None),
        _ => return None,
    })
}

/// The notes of a named chord, low to high: the root, then each interval above it, spelled by
/// letter. `alterations` are applied left to right; `bass` moves that chord note, and every
/// chord note above it in the stack, down one octave, so the root keeps its written octave.
pub fn expand(
    root: Pitch,
    quality: &str,
    alterations: &[String],
    bass: Option<(Letter, i8)>,
) -> Result<Vec<Pitch>, NameError> {
    let base = QUALITIES
        .iter()
        .find(|(n, _)| *n == quality)
        .map(|(_, v)| *v)
        .expect("a known quality");
    let mut intervals: Vec<Interval> = base.to_vec();
    for word in alterations {
        let Some((degree, change)) = alteration(word) else {
            continue;
        };
        intervals.retain(|i| i.steps != degree);
        intervals.extend(change);
    }
    intervals.sort_by_key(|i| i.semis);
    let mut stack = vec![root];
    for interval in intervals {
        stack.push(above(root, interval)?);
    }
    if let Some((letter, alter)) = bass {
        let at = stack
            .iter()
            .position(|p| p.letter == letter && p.alter == alter);
        match at {
            // The root as bass changes nothing.
            Some(0) => {}
            Some(k) => {
                for p in &mut stack[k..] {
                    p.octave -= 1;
                }
                // The bass is the lowest note (invariant 11). A ninth, eleventh or thirteenth
                // is still above the root after one octave, so it goes down until it is below.
                let lowest_other = (0..stack.len())
                    .filter(|&n| n != k)
                    .map(|n| stack[n].midi())
                    .min()
                    .unwrap_or(i32::MAX);
                while stack[k].midi() >= lowest_other {
                    stack[k].octave -= 1;
                }
            }
            None => {
                return Err(NameError::BassNotInChord(
                    stack.iter().map(|p| pitch_class(*p)).collect(),
                ));
            }
        }
    }
    stack.sort_by_key(|p| p.midi());
    Ok(stack)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(letter: Letter, alter: i8, octave: i8) -> Pitch {
        Pitch {
            letter,
            alter,
            octave,
        }
    }

    fn spelled(root: Pitch, quality: &str, alts: &[&str]) -> Vec<String> {
        let alts: Vec<String> = alts.iter().map(|s| s.to_string()).collect();
        expand(root, quality, &alts, None)
            .unwrap()
            .iter()
            .map(|x| format!("{}{}", pitch_class(*x), x.octave))
            .collect()
    }

    #[test]
    fn spelling_follows_the_letters() {
        let c = p(Letter::C, 0, 4);
        assert_eq!(spelled(c, "aug", &[]), ["C4", "E4", "G#4"]);
        assert_eq!(spelled(c, "dim7", &[]), ["C4", "Eb4", "Gb4", "Bbb4"]);
        let eb = p(Letter::E, -1, 4);
        assert_eq!(spelled(eb, "m", &[]), ["Eb4", "Gb4", "Bb4"]);
        let cs = p(Letter::C, 1, 4);
        assert_eq!(spelled(cs, "maj", &[]), ["C#4", "E#4", "G#4"]);
    }

    #[test]
    fn alterations_replace_add_and_remove() {
        let c = p(Letter::C, 0, 4);
        assert_eq!(spelled(c, "7", &["#11"]), ["C4", "E4", "G4", "Bb4", "F#5"]);
        assert_eq!(spelled(c, "maj7", &["no5"]), ["C4", "E4", "B4"]);
        assert_eq!(spelled(c, "7", &["b5"]), ["C4", "E4", "Gb4", "Bb4"]);
        assert_eq!(spelled(c, "9", &["b9"]), ["C4", "E4", "G4", "Bb4", "Db5"]);
    }

    #[test]
    fn the_bass_note_drops_with_everything_above_it() {
        let c = p(Letter::C, 0, 4);
        let notes = |bass| {
            expand(c, "maj7", &[], Some(bass))
                .unwrap()
                .iter()
                .map(|x| format!("{}{}", pitch_class(*x), x.octave))
                .collect::<Vec<_>>()
        };
        assert_eq!(notes((Letter::E, 0)), ["E3", "G3", "B3", "C4"]);
        assert_eq!(notes((Letter::C, 0)), ["C4", "E4", "G4", "B4"]);
        assert_eq!(
            expand(c, "maj", &[], Some((Letter::D, 0))),
            Err(NameError::BassNotInChord(vec![
                "C".into(),
                "E".into(),
                "G".into()
            ]))
        );
    }

    #[test]
    fn the_quality_list_reads_aloud() {
        assert!(quality_names().ends_with("13 and add9"));
        assert_eq!(short_form("major7"), Some("maj7"));
    }

    #[test]
    fn near_misses_say_what_to_write() {
        let help = |word| quality_help(word).unwrap_or_default();
        assert_eq!(help("Maj7"), "qualities are lowercase: `maj7`");
        assert_eq!(help("M7"), "write `maj7`");
        assert_eq!(help("Major7"), "write `maj7`");
        assert_eq!(
            help("m7b5b9"),
            "write the alteration as its own word: `m7b5 b9`"
        );
        assert_eq!(
            help("7b9#11"),
            "write each alteration as its own word: `7 b9 #11`"
        );
        assert_eq!(quality_help("wobble"), None);
        assert_eq!(quality_help("7b"), None);
        assert_eq!(alteration_help("b9"), None);
    }

    /// The Core IR's own list (invariant 11) is this one.
    #[test]
    fn the_core_ir_knows_the_same_qualities() {
        let ours: Vec<&str> = QUALITIES.iter().map(|(n, _)| *n).collect();
        assert_eq!(ours, zy_ir::CHORD_QUALITIES);
    }
}
