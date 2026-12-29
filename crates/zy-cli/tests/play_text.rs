//! `zy play 'C4/4 D E F'`: notes typed on the command line, without a file. None of these needs
//! a SoundFont: `--soundfont` names a folder, so a piece that compiles stops there with exit 2.
use std::process::Command;

fn play(text: &str) -> (Option<i32>, String) {
    let folder = std::env::temp_dir();
    let out = Command::new(env!("CARGO_BIN_EXE_zy"))
        .args(["play", text, "--soundfont"])
        .arg(&folder)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The piece compiled, and only the sound file is missing.
fn compiles(text: &str) {
    let (code, message) = play(text);
    assert_eq!(code, Some(2), "{text}: {message}");
    assert!(
        message.contains("is a folder, not a file") && !message.contains("Error"),
        "{text}: {message}"
    );
}

#[test]
fn notes_need_no_staff_name() {
    compiles("C4/4 C G G | A A G/2 | F/4 F E E | D D C/2");
    compiles("C4/1");
    compiles("[C4 E G]/1");
    compiles("p cresc { C4/4 D E F } | f G/1");
    compiles("8va { C6/1 }");
}

#[test]
fn a_whole_piece_can_be_typed_too() {
    compiles("melody: C4/4 D E F");
    compiles("time 3/4\nmelody: C4/4 D E");
}

#[test]
fn an_error_points_at_what_was_typed() {
    let (code, message) = play("C4/4 D E F | G4/4 X");
    assert_eq!(code, Some(1), "{message}");
    assert!(message.contains("Error 1:19 "), "{message}");
    let (code, message) = play("C4/4 D E");
    assert_eq!(code, Some(1), "{message}");
    assert!(message.contains("4/4 needs 1/4 more"), "{message}");
}

#[test]
fn a_header_mistake_keeps_its_own_message() {
    let (code, message) = play("tempo fast\nmelody: C4/1");
    assert_eq!(code, Some(1), "{message}");
    assert!(message.contains("`tempo` needs a number"), "{message}");
}

#[test]
fn a_missing_file_is_still_a_missing_file() {
    for name in [
        "no-such-piece.zy",
        "no such piece.zy",
        "no-such-piece",
        "Etude",
    ] {
        let (code, message) = play(name);
        assert_eq!(code, Some(2), "{message}");
        assert!(
            message.contains(&format!("cannot read {name}")),
            "{message}"
        );
    }
}
