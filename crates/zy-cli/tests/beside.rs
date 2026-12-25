//! `zy piece.zy` (contract 0.10, D4): the score and the sound beside the source.
use std::path::PathBuf;
use std::process::{Command, Output};

/// Fixture 058a: quarters, eighths and a whole note.
const PLAIN: &str = "melody: C4/4 C C C | C/8 C C C C C C C | C/1\n";

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zy-beside-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn zy(args: &[&str], dir: &PathBuf) -> Output {
    let zy = env!("CARGO_BIN_EXE_zy");
    Command::new(zy)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// The length in ticks of the first note of a MIDI file: its note-on is at 0, so it is the time of
/// the first note-off.
fn first_length(midi: &[u8]) -> u32 {
    let on = midi.windows(3).position(|w| w == [0x90, 60, 80]).unwrap();
    let mut length = 0;
    for byte in &midi[on + 3..] {
        length = length << 7 | u32::from(byte & 0x7F);
        if byte & 0x80 == 0 {
            break;
        }
    }
    length
}

#[test]
fn the_midi_file_is_the_performance_and_written_gives_the_exact_notes() {
    let dir = folder("both");
    std::fs::write(dir.join("piece.zy"), PLAIN).unwrap();
    assert!(zy(&["piece.zy"], &dir).status.success());
    // 3/16 of a whole note, of 3840 ticks.
    let performed = std::fs::read(dir.join("piece.mid")).unwrap();
    assert_eq!(first_length(&performed), 720);
    assert!(zy(&["piece.zy", "--written"], &dir).status.success());
    let written = std::fs::read(dir.join("piece.mid")).unwrap();
    assert_eq!(first_length(&written), 960);
    let score = std::fs::read_to_string(dir.join("piece.musicxml")).unwrap();
    assert_eq!(Some(score), zhiyin::compile(PLAIN).musicxml);
    assert_eq!(
        std::fs::read_to_string(dir.join("piece.zy")).unwrap(),
        PLAIN
    );
}

#[test]
fn errors_write_nothing() {
    let dir = folder("errors");
    std::fs::write(dir.join("wrong.zy"), "melody: C4/3\n").unwrap();
    let out = zy(&["wrong.zy"], &dir);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
}

#[test]
fn a_file_with_no_music_writes_nothing() {
    let dir = folder("empty");
    std::fs::write(dir.join("empty.zy"), "tempo 90\n").unwrap();
    let out = zy(&["empty.zy"], &dir);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("nothing to write"));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
}
