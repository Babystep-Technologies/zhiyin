//! A change of pedal: up and down again at one moment (contract 0.12, D5). `rustysynth` looks at the
//! pedal once for each small block of samples, so it would find it still down and let the old notes
//! ring on. Here it goes down again just after that, too soon to be heard.

use crate::RATE;

/// Two blocks of `rustysynth`, in seconds: the pedal is up for at least one.
const UP_FOR: f64 = 2.0 * 64.0 / RATE as f64;

/// One event of a track: its tick, and its bytes without the time before it.
type Timed = (u64, Vec<u8>);

/// The MIDI file with each such change drawn apart. None when it has none, or is not a file that we
/// write: it is then played as it is.
pub fn changes_apart(midi: &[u8]) -> Option<Vec<u8>> {
    let ticks_per_quarter = f64::from(u16::from_be_bytes(midi.get(12..14)?.try_into().ok()?));
    let mut tracks = Vec::new();
    let mut at = 14;
    while at < midi.len() {
        let length = u32::from_be_bytes(midi.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        tracks.push(events(midi.get(at + 8..at + 8 + length)?)?);
        at += 8 + length;
    }
    let tempos: Vec<(u64, f64)> = tracks
        .first()?
        .iter()
        .filter(|(_, event)| event.starts_with(&[0xFF, 0x51, 3]) && event.len() == 6)
        .map(|(tick, e)| {
            let us = u32::from_be_bytes([0, e[3], e[4], e[5]]);
            (*tick, f64::from(us) / 1e6 / ticks_per_quarter)
        })
        .collect();
    let mut changed = false;
    for track in &mut tracks {
        changed |= draw_apart(track, &tempos);
    }
    changed.then(|| {
        let mut out = midi[..14].to_vec();
        for track in tracks {
            let bytes = written(&track);
            out.extend(b"MTrk");
            out.extend((bytes.len() as u32).to_be_bytes());
            out.extend(bytes);
        }
        out
    })
}

/// Moves each pedal-down that stands at the tick of a pedal-up. True if there was one.
fn draw_apart(track: &mut Vec<Timed>, tempos: &[(u64, f64)]) -> bool {
    let end = track.last().map_or(0, |e| e.0);
    let pedals: Vec<usize> = (0..track.len())
        .filter(|&i| is_pedal(&track[i].1))
        .collect();
    let mut dropped = Vec::new();
    let mut changed = false;
    for (n, pair) in pedals.windows(2).enumerate() {
        let (up, down) = (pair[0], pair[1]);
        let tick = track[up].0;
        if track[up].1[2] >= 64 || track[down].1[2] < 64 || track[down].0 != tick {
            continue;
        }
        changed = true;
        let later = after(tick, tempos);
        // Too short to be pressed at all.
        if later >= pedals.get(n + 2).map_or(end, |&next| track[next].0) {
            dropped.push(down);
        }
        track[down].0 = later;
    }
    for i in dropped.into_iter().rev() {
        track.remove(i);
    }
    // What stands at one tick keeps its order, so the end of the track stays last.
    track.sort_by_key(|e| e.0);
    changed
}

fn is_pedal(event: &[u8]) -> bool {
    matches!(event, [status, 64, _] if status & 0xF0 == 0xB0)
}

/// The first tick that is `UP_FOR` after `tick`.
fn after(tick: u64, tempos: &[(u64, f64)]) -> u64 {
    let mut left = UP_FOR;
    let mut at = tick;
    loop {
        let now = tempos.iter().rfind(|t| t.0 <= at).map_or(0.001, |t| t.1);
        let ticks = (left / now).ceil().max(1.0) as u64;
        match tempos.iter().find(|t| t.0 > at) {
            Some(next) if next.0 < at + ticks => {
                left -= (next.0 - at) as f64 * now;
                at = next.0;
            }
            _ => return at + ticks,
        }
    }
}

/// The events of a track. Every one has its status byte, as `zy-midi` writes them.
fn events(mut bytes: &[u8]) -> Option<Vec<Timed>> {
    let mut out = Vec::new();
    let mut tick = 0;
    while !bytes.is_empty() {
        tick += number(&mut bytes)?;
        let length = match bytes.first()? {
            0xFF => {
                let mut rest = bytes.get(2..)?;
                let data = number(&mut rest)? as usize;
                bytes.len() - rest.len() + data
            }
            0xC0..=0xDF => 2,
            0x80..=0xEF => 3,
            _ => return None,
        };
        out.push((tick, bytes.get(..length)?.to_vec()));
        bytes = &bytes[length..];
    }
    Some(out)
}

/// A number of MIDI's variable length, taken from the front of `bytes`.
fn number(bytes: &mut &[u8]) -> Option<u64> {
    let mut value = 0;
    loop {
        let (first, rest) = bytes.split_first()?;
        *bytes = rest;
        value = value << 7 | u64::from(first & 0x7F);
        if first & 0x80 == 0 {
            return Some(value);
        }
    }
}

fn written(track: &[Timed]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut now = 0;
    for (tick, event) in track {
        let mut wait = tick - now;
        let mut digits = vec![(wait & 0x7F) as u8];
        while wait > 0x7F {
            wait >>= 7;
            digits.push((wait & 0x7F) as u8 | 0x80);
        }
        out.extend(digits.iter().rev());
        out.extend(event);
        now = *tick;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with a tempo track and one track of `events`, that ends at tick 3840.
    fn file(events: &[Timed]) -> Vec<u8> {
        let end = |tick| (tick, vec![0xFF, 0x2F, 0]);
        let tempo = (0, vec![0xFF, 0x51, 3, 0x07, 0xA1, 0x20]);
        let mut out = b"MThd\0\0\0\x06\0\x01\0\x02\x03\xC0".to_vec();
        for track in [vec![tempo, end(3840)], [events, &[end(3840)]].concat()] {
            let bytes = written(&track);
            out.extend(b"MTrk");
            out.extend((bytes.len() as u32).to_be_bytes());
            out.extend(bytes);
        }
        out
    }

    fn pedal(tick: u64, down: bool) -> Timed {
        (tick, vec![0xB0, 64, if down { 127 } else { 0 }])
    }

    #[test]
    fn a_change_is_drawn_apart_and_nothing_else_moves() {
        let note = (1920, vec![0x90, 60, 80]);
        let events = [
            pedal(0, true),
            pedal(1920, false),
            pedal(1920, true),
            note.clone(),
            pedal(3840, false),
        ];
        // 120 quarters a minute: 1920 ticks are a second, and 128 samples are 5.6 of them.
        let moved = [
            pedal(0, true),
            pedal(1920, false),
            note,
            pedal(1926, true),
            pedal(3840, false),
        ];
        assert_eq!(changes_apart(&file(&events)), Some(file(&moved)));
    }

    #[test]
    fn a_file_with_no_change_is_left_alone() {
        let events = [
            pedal(0, true),
            pedal(960, false),
            pedal(1000, true),
            pedal(3840, false),
        ];
        assert_eq!(changes_apart(&file(&events)), None);
        assert_eq!(changes_apart(b"not midi"), None);
    }

    #[test]
    fn a_pedal_shorter_than_that_is_not_pressed() {
        let events = [
            pedal(0, true),
            pedal(960, false),
            pedal(960, true),
            pedal(962, false),
        ];
        let moved = [pedal(0, true), pedal(960, false), pedal(962, false)];
        assert_eq!(changes_apart(&file(&events)), Some(file(&moved)));
    }
}
