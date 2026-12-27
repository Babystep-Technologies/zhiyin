//! Every command that prints a message prints its advice below it (contract 0.11, Q13).
use std::process::Command;

fn printed(test: &str, command: &[&str], source: &str) -> String {
    let dir = std::env::temp_dir().join(format!(
        "zy-advice-{}-{test}-{}",
        std::process::id(),
        command[0]
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("piece.zy"), source).unwrap();
    let mut zy = Command::new(env!("CARGO_BIN_EXE_zy"));
    let out = zy.args(command).current_dir(&dir).output().unwrap();
    String::from_utf8_lossy(&out.stderr).into_owned()
}

const COMMANDS: [&[&str]; 5] = [
    &["check", "piece.zy"],
    &["piece.zy"],
    &["build", "piece.zy", "--out", "out"],
    &["render", "piece.zy", "--out", "out"],
    &["play", "piece.zy", "--out", "piece.wav"],
];

#[test]
fn the_advice_stands_below_its_message() {
    for command in COMMANDS {
        assert_eq!(
            printed("with", command, "melody: bb4/4 C5 D E\n"),
            "E0101: Error 1:9 notes use capital letters\n  help: write Bb4 (B-flat)\n",
            "{command:?}"
        );
    }
}

#[test]
fn a_message_without_advice_is_one_line() {
    for command in COMMANDS {
        assert_eq!(
            printed("without", command, "melody: (C4/1)\n"),
            "E0218: Error 1:9 a slur needs two notes or more\n",
            "{command:?}"
        );
    }
}
