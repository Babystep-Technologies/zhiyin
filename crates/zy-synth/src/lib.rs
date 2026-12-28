//! Sound: a Standard MIDI File and a SoundFont in, samples out (contract 0.5, Revision 1, D14).
//!
//! This is the only crate that uses `rustysynth`. It is pure and deterministic: the same bytes in
//! give the same samples out. `zy play` uses it natively and the playground uses the same code as
//! WebAssembly, so a piece sounds the same in both (D20).

use rustysynth::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};
use std::io::{Cursor, Read};
use std::sync::Arc;

mod pedal;
mod voicing;

/// Samples per second, left and right.
pub const RATE: u32 = 44_100;

/// Seconds of release after the score's end (D16).
pub const TAIL_SECONDS: f64 = 1.0;

/// Stereo samples, one value per frame in each channel, between -1 and 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Audio {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

/// Renders the MIDI file with the SoundFont: as long as the file plus the release tail.
pub fn render(soundfont: &[u8], midi: &[u8]) -> Result<Audio, String> {
    // The same file, but for the presets whose loudness layers are written out.
    let (old, new) = voicing::layers_written_out(soundfont).unwrap_or_default();
    let (before, after) = (&soundfont[..old.start], &soundfont[old.end..]);
    let font = SoundFont::new(&mut before.chain(&*new).chain(after))
        .map_err(|e| format!("the sound file is not a SoundFont: {e}"))?;
    let settings = SynthesizerSettings::new(RATE as i32);
    let synth = Synthesizer::new(&Arc::new(font), &settings)
        .map_err(|e| format!("the sound file cannot be used: {e}"))?;
    let changed = pedal::changes_apart(midi);
    let midi = changed.as_deref().unwrap_or(midi);
    let file = MidiFile::new(&mut Cursor::new(midi)).map_err(|e| format!("bad MIDI file: {e}"))?;
    let frames = ((file.get_length() + TAIL_SECONDS) * f64::from(RATE)).round() as usize;
    let mut sequencer = MidiFileSequencer::new(synth);
    sequencer.play(&Arc::new(file), false);
    let (mut left, mut right) = (vec![0.0f32; frames], vec![0.0f32; frames]);
    sequencer.render(&mut left, &mut right);
    Ok(Audio { left, right })
}

/// A WAV file: 16-bit PCM, two channels, [`RATE`] samples per second.
pub fn wav(audio: &Audio) -> Vec<u8> {
    let frames = audio.left.len();
    let data = (frames * 4) as u32;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // channels
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 4).to_le_bytes()); // bytes per second
    out.extend_from_slice(&4u16.to_le_bytes()); // bytes per frame
    out.extend_from_slice(&16u16.to_le_bytes()); // bits
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for (l, r) in audio.left.iter().zip(&audio.right) {
        for x in [l, r] {
            let v = (x.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    out
}

/// The SHA-256 of `bytes`, as lowercase hexadecimal (used to check the SoundFont).
pub fn sha256_hex(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((bytes.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

// The browser's view: plain WebAssembly exports, called by `playground/src/sound.mjs`. The
// caller copies the SoundFont and the MIDI file into memory from `alloc`, calls `render`, then
// reads the samples at `left_ptr` and `right_ptr`, or the whole WAV file at `wav_ptr`.
mod exports {
    use super::{Audio, render, wav};
    use std::sync::Mutex;

    static AUDIO: Mutex<Option<Audio>> = Mutex::new(None);
    static WAV: Mutex<Vec<u8>> = Mutex::new(Vec::new());

    #[unsafe(no_mangle)]
    pub extern "C" fn alloc(n: usize) -> *mut u8 {
        let mut bytes = vec![0u8; n];
        let at = bytes.as_mut_ptr();
        std::mem::forget(bytes);
        at
    }

    /// Renders and keeps the result. Returns the number of frames, or 0 if it failed.
    ///
    /// # Safety
    /// Both pointers must come from `alloc` with at least the given lengths.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn render_sound(
        soundfont: *const u8,
        soundfont_len: usize,
        midi: *const u8,
        midi_len: usize,
    ) -> usize {
        // SAFETY: the caller promises the pointers and lengths (see above).
        let (font, mid) = unsafe {
            (
                std::slice::from_raw_parts(soundfont, soundfont_len),
                std::slice::from_raw_parts(midi, midi_len),
            )
        };
        match render(font, mid) {
            Ok(audio) => {
                let frames = audio.left.len();
                *WAV.lock().expect("lock") = wav(&audio);
                *AUDIO.lock().expect("lock") = Some(audio);
                frames
            }
            Err(_) => 0,
        }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn left_ptr() -> *const f32 {
        AUDIO
            .lock()
            .expect("lock")
            .as_ref()
            .map_or(std::ptr::null(), |a| a.left.as_ptr())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn right_ptr() -> *const f32 {
        AUDIO
            .lock()
            .expect("lock")
            .as_ref()
            .map_or(std::ptr::null(), |a| a.right.as_ptr())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn wav_ptr() -> *const u8 {
        WAV.lock().expect("lock").as_ptr()
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn wav_len() -> usize {
        WAV.lock().expect("lock").len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_values() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // Two blocks of padding: 56 bytes.
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn a_wav_header_names_its_format_and_length() {
        let audio = Audio {
            left: vec![0.0, 0.5, -0.5],
            right: vec![1.0, -1.0, 0.0],
        };
        let bytes = wav(&audio);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(bytes.len(), 44 + 3 * 4);
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), RATE);
        assert_eq!(u16::from_le_bytes(bytes[22..24].try_into().unwrap()), 2);
        assert_eq!(u16::from_le_bytes(bytes[34..36].try_into().unwrap()), 16);
        // Frame 1: left 0.5 is 16384, right -1.0 is -32767.
        assert_eq!(i16::from_le_bytes(bytes[48..50].try_into().unwrap()), 16384);
        assert_eq!(
            i16::from_le_bytes(bytes[50..52].try_into().unwrap()),
            -32767
        );
    }

    #[test]
    fn garbage_is_an_error_not_a_crash() {
        assert!(render(b"not a soundfont", b"not midi").is_err());
    }
}
