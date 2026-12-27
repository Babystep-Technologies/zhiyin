//! One instrument from `ppp` to `fff` (contract 0.11, Q16).
//!
//! The piano of GeneralUser GS has a layer for each range of loudness. The softest layer opens its
//! low-pass filter wide, and a *modulator* closes it again the softer the note is. `rustysynth`
//! leaves modulators out, so soft notes had the bright overtones of `fff`. Here each such layer
//! becomes one zone for each loudness, with the filter that its modulator asks for written out as a
//! plain setting, which `rustysynth` follows.
//!
//! Only layers change, whose modulator stands in the layer itself. Other instruments, and a file
//! that is not understood, stay as they are.

use std::ops::Range;

// Settings ("generators") of a zone in a SoundFont, by number.
const CUTOFF: u16 = 8;
const INSTRUMENT: u16 = 41;
const KEYS: u16 = 43;
const VELOCITIES: u16 = 44;
/// A modulator's source: how soft the note is, 0 at the loudest, evenly.
const SOFTNESS: u16 = 0x0102;

// The sizes of the records, and where a preset has the number of its first zone.
const PRESET: usize = 38;
const FIRST_ZONE: usize = 24;
const ZONE: usize = 4;
const SETTING: usize = 4;
const MODULATOR: usize = 10;

/// The presets of the file with every layer written out: which bytes of the file to replace, and
/// with what. `None` if nothing needs it, or if the file is not as expected.
pub fn layers_written_out(font: &[u8]) -> Option<(Range<usize>, Vec<u8>)> {
    let list = chunks(font, 12, font.len())?
        .into_iter()
        .find(|(_, body)| font.get(body.start..body.start + 4) == Some(b"pdta"))?
        .1;
    let parts = chunks(font, list.start + 4, list.end)?;
    let part = |name: &[u8; 4]| {
        let found = parts.iter().find(|(id, _)| id == name)?;
        font.get(found.1.clone())
    };
    let (presets, zones) = (part(b"phdr")?, part(b"pbag")?);
    let (settings, modulators) = (part(b"pgen")?, part(b"pmod")?);

    let mut new_presets = presets.to_vec();
    let mut new_zones = Vec::with_capacity(zones.len());
    let mut new_settings = Vec::with_capacity(settings.len());
    let count = (presets.len() / PRESET).checked_sub(1)?;
    for preset in 0..count {
        let link = preset * PRESET + FIRST_ZONE;
        put(&mut new_presets, link, new_zones.len() / ZONE)?;
        let first = number(presets, link)?;
        let mut common_cutoff = None;
        for zone in first..number(presets, link + PRESET)? {
            let at = zone * ZONE;
            let own = number(zones, at)?..number(zones, at + ZONE)?;
            let own = settings.get(own.start * SETTING..own.end * SETTING)?;
            let mods = number(zones, at + 2)?..number(zones, at + ZONE + 2)?;
            let get = |what| find(own, what);
            // The first zone may hold what is common to the others; it has no instrument.
            let is_common = zone == first && get(INSTRUMENT).is_none();
            if is_common {
                common_cutoff = get(CUTOFF);
            }
            let by_softness = modulators
                .get(mods.start * MODULATOR..mods.end * MODULATOR)?
                .as_chunks::<MODULATOR>()
                .0
                .iter()
                .find(|&m| {
                    number(m, 0) == Some(SOFTNESS.into())
                        && number(m, 2) == Some(CUTOFF.into())
                        && number(m, 6) == Some(0)
                })
                .map(|m| i32::from(i16::from_le_bytes([m[4], m[5]])));
            let mut start_zone = |settings: &[u8], modulator: usize| {
                new_zones.extend(index(settings.len() / SETTING)?);
                new_zones.extend(index(modulator)?);
                Some(())
            };
            let (Some(amount), Some([low, high]), false) =
                (by_softness, get(VELOCITIES), is_common)
            else {
                start_zone(&new_settings, mods.start)?;
                new_settings.extend(own);
                continue;
            };
            let cutoff = get(CUTOFF).or(common_cutoff).map_or(0, i16::from_le_bytes);
            for velocity in low..=high.min(127) {
                // The modulators stay with the first zone: nothing reads them.
                let modulator = if velocity == low {
                    mods.start
                } else {
                    mods.end
                };
                start_zone(&new_settings, modulator)?;
                let cutoff = i32::from(cutoff) + amount * (127 - i32::from(velocity)) / 128;
                let cutoff = i16::try_from(cutoff).ok()?.to_le_bytes();
                // The ranges of keys and velocities stand first, the instrument last.
                if let Some(keys) = get(KEYS) {
                    new_settings.extend(setting(KEYS, keys));
                }
                new_settings.extend(setting(VELOCITIES, [velocity, velocity]));
                new_settings.extend(setting(CUTOFF, cutoff));
                for other in own.as_chunks::<SETTING>().0 {
                    if ![KEYS, VELOCITIES, CUTOFF]
                        .map(usize::from)
                        .contains(&number(other, 0)?)
                    {
                        new_settings.extend(other);
                    }
                }
            }
        }
    }
    // Each list ends with one record more, which says where the last one stops.
    put(
        &mut new_presets,
        count * PRESET + FIRST_ZONE,
        new_zones.len() / ZONE,
    )?;
    new_zones.extend(index(new_settings.len() / SETTING)?);
    new_zones.extend(index((modulators.len() / MODULATOR).checked_sub(1)?)?);
    new_settings.extend([0; SETTING]);
    if new_zones.len() == zones.len() {
        return None;
    }

    let mut out = b"pdta".to_vec();
    for (id, body) in &parts {
        let body = match id {
            b"phdr" => &new_presets,
            b"pbag" => &new_zones,
            b"pgen" => &new_settings,
            _ => font.get(body.clone())?,
        };
        out.extend(id);
        out.extend(u32::try_from(body.len()).ok()?.to_le_bytes());
        out.extend(body);
        out.extend(&[0][..body.len() % 2]);
    }
    let size = u32::try_from(out.len()).ok()?.to_le_bytes();
    let new = [b"LIST", &size, out.as_slice()].concat();
    Some((list.start - 8..list.end, new))
}

/// The parts of a RIFF file from `at` to `end`: the name of each, and where its bytes are.
fn chunks(font: &[u8], mut at: usize, end: usize) -> Option<Vec<([u8; 4], Range<usize>)>> {
    let mut out = Vec::new();
    while at + 8 <= end {
        let id = font.get(at..at + 4)?.try_into().ok()?;
        let size = u32::from_le_bytes(font.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        let body = at + 8..(at + 8).checked_add(size).filter(|e| *e <= end)?;
        at = body.end + size % 2;
        out.push((id, body));
    }
    Some(out)
}

/// The two-byte number at `at`.
fn number(bytes: &[u8], at: usize) -> Option<usize> {
    let two = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([two[0], two[1]]).into())
}

/// `n` as the two bytes a SoundFont counts with. More does not fit.
fn index(n: usize) -> Option<[u8; 2]> {
    Some(u16::try_from(n).ok()?.to_le_bytes())
}

fn put(bytes: &mut [u8], at: usize, n: usize) -> Option<()> {
    bytes.get_mut(at..at + 2)?.copy_from_slice(&index(n)?);
    Some(())
}

/// The value of one setting, two bytes.
fn find(settings: &[u8], what: u16) -> Option<[u8; 2]> {
    let mut all = settings.as_chunks::<SETTING>().0.iter();
    all.find(|&s| number(s, 0) == Some(what.into()))
        .map(|s| [s[2], s[3]])
}

fn setting(what: u16, value: [u8; 2]) -> [u8; SETTING] {
    let [a, b] = what.to_le_bytes();
    [a, b, value[0], value[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_file_is_left_alone_and_never_a_crash() {
        for font in [
            &b""[..],
            b"RIFF",
            b"RIFF\0\0\0\0sfbkgarbage",
            b"RIFF\0\0\0\0sfbkLIST\x04\0\0\0pdta",
            b"RIFF\0\0\0\0sfbkLIST\xff\xff\xff\xffpdta",
            b"RIFF\0\0\0\0sfbkLIST\x24\0\0\0pdtaphdr\0\0\0\0pbag\0\0\0\0pgen\0\0\0\0pmod\0\0\0\0",
        ] {
            assert_eq!(layers_written_out(font), None);
        }
    }
}
