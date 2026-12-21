//! `zy play` refusals that need no SoundFont (evaluator findings E03, E04, E05 and E06).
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

fn play_with_soundfont(input: &str, font: &std::path::Path) -> std::process::Output {
    let input = scratch(input);
    std::fs::write(&input, "melody: C4/1\n").unwrap();
    zy().arg("play")
        .arg(&input)
        .arg("--soundfont")
        .arg(font)
        .arg("--out")
        .arg(scratch("never.wav"))
        .output()
        .unwrap()
}

#[test]
fn an_empty_sound_file_is_not_a_soundfont() {
    let font = scratch("empty.sf2");
    std::fs::write(&font, "").unwrap();
    let out = play_with_soundfont("e04.zy", &font);
    let message = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        message.contains("empty.sf2") && message.contains("is not a SoundFont"),
        "{message}"
    );
}

#[test]
fn a_folder_is_not_a_sound_file() {
    let folder = scratch("folder.sf2");
    std::fs::create_dir_all(&folder).unwrap();
    let out = play_with_soundfont("e05.zy", &folder);
    let message = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2));
    assert!(message.contains("is a folder, not a file"), "{message}");
}

#[test]
fn an_empty_sound_file_name_says_it_is_empty() {
    let out = play_with_soundfont("e05b.zy", std::path::Path::new(""));
    let message = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        message.contains("is empty") && !message.contains("not found"),
        "{message}"
    );
}

#[test]
fn a_header_only_sound_file_is_named_in_the_message() {
    let font = scratch("header.sf2");
    std::fs::write(&font, b"RIFF\0\0\0\0sfbk").unwrap();
    let out = play_with_soundfont("e04b.zy", &font);
    let message = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        message.contains("header.sf2") && message.contains("SoundFont"),
        "{message}"
    );
}

#[test]
fn a_damaged_kept_sound_file_is_named_and_not_trusted() {
    let cache = scratch("cache");
    let kept = cache.join("zhiyin");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::write(kept.join("GeneralUser-GS.sf2"), b"RIFF\0\0\0\0sfbkgarbage").unwrap();
    let input = scratch("e04c.zy");
    std::fs::write(&input, "melody: C4/1\n").unwrap();
    let out = zy()
        .env("XDG_CACHE_HOME", &cache)
        .env_remove("ZHIYIN_SOUNDFONT")
        .arg("play")
        .arg(&input)
        .arg("--out")
        .arg(scratch("never2.wav"))
        .output()
        .unwrap();
    let message = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        message.contains("GeneralUser-GS.sf2") && message.contains("delete it"),
        "{message}"
    );
}
