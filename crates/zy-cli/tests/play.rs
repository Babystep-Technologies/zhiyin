//! `zy play` refusals that need no SoundFont (evaluator findings E03 and E06).
use std::process::Command;

fn zy() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zy"))
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("zy-play-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn an_empty_file_says_there_is_nothing_to_play() {
    let input = scratch("empty.zy");
    std::fs::write(&input, "").unwrap();
    let out = zy()
        .arg("play")
        .arg(&input)
        .arg("--out")
        .arg(scratch("e.wav"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("nothing to play"));
    assert!(!scratch("e.wav").exists());
}

#[test]
fn out_cannot_be_the_input_file() {
    let input = scratch("piece.zy");
    std::fs::write(&input, "melody: C4/1\n").unwrap();
    let out = zy()
        .arg("play")
        .arg(&input)
        .arg("--out")
        .arg(&input)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("is the file being played"));
    assert_eq!(std::fs::read_to_string(&input).unwrap(), "melody: C4/1\n");
}
