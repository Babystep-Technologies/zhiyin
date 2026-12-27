//! From `ppp` to `fff` the piano stays one instrument (contract 0.11, Q16): each step up is louder,
//! and a little brighter or the same, never duller. Heard on the SoundFont that zhiyin plays with.

use std::path::PathBuf;

/// The loudness of `ppp` to `fff` (R26).
const DYNAMICS: [u8; 8] = [30, 40, 52, 66, 80, 96, 112, 127];

fn soundfont() -> Vec<u8> {
    let cache = std::env::var_os("XDG_CACHE_HOME").filter(|d| !d.is_empty());
    let cache = cache.map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache"),
        PathBuf::from,
    );
    let path = cache.join("zhiyin").join("GeneralUser-GS.sf2");
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("{path:?}: {e}; run tools/fetch_soundfont.py first"))
}

/// One note of the piano, half a second long.
fn note(key: u8, velocity: u8) -> Vec<u8> {
    let mut track = vec![0, 0xc0, 0, 0, 0x90, key, velocity];
    track.extend([0x87, 0x40, 0x80, key, 0, 0, 0xff, 0x2f, 0]); // 960 ticks later
    let mut midi = b"MThd\0\0\0\x06\0\0\0\x01\x03\xc0MTrk".to_vec();
    midi.extend((track.len() as u32).to_be_bytes());
    midi.extend(track);
    midi
}

/// How loud a note is, and how much of it is high overtones, both in decibels.
fn heard(font: &[u8], key: u8, velocity: u8) -> (f64, f64) {
    let audio = zy_synth::render(font, &note(key, velocity)).expect("sound");
    let samples: Vec<f64> = audio
        .left
        .iter()
        .take(22_050)
        .map(|x| (*x).into())
        .collect();
    // Twice the difference of neighbours keeps what is high and takes away what is low.
    let high = samples.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]);
    let (all, high): (f64, f64) = (
        samples.iter().map(|x| x * x).sum(),
        high.map(|x| x * x).sum(),
    );
    (10.0 * all.log10(), 10.0 * (high / all).log10())
}

#[test]
fn every_dynamic_is_the_same_piano() {
    let font = soundfont();
    std::thread::scope(|s| {
        for key in [36, 48, 60, 72, 84] {
            let font = &font;
            s.spawn(move || {
                let steps = DYNAMICS.map(|velocity| heard(font, key, velocity));
                for (i, pair) in steps.windows(2).enumerate() {
                    let louder = pair[1].0 - pair[0].0;
                    let brighter = pair[1].1 - pair[0].1;
                    let step = format!("key {key}, {} to {}", DYNAMICS[i], DYNAMICS[i + 1]);
                    assert!(
                        (0.5..9.0).contains(&louder),
                        "{step}: {louder:.1} dB louder; {steps:.1?}"
                    );
                    assert!(
                        (-0.5..8.0).contains(&brighter),
                        "{step}: {brighter:.1} dB brighter; {steps:.1?}"
                    );
                }
            });
        }
    });
}
