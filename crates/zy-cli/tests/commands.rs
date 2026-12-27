//! `zy check`, `zy --version` and `zy help` (spec/cli.md; loops/0.10/QUESTIONS.md, Q22).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zy-commands-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn zy(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zy"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn check_says_a_good_piece_has_no_errors_and_writes_nothing() {
    let dir = folder("good");
    std::fs::write(dir.join("piece.zy"), "melody: C4/4 D E F\n").unwrap();
    let out = zy(&["check", "piece.zy"], &dir);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stderr), "piece.zy: no errors\n");
    assert_eq!(files(&dir), ["piece.zy"]);
}

#[test]
fn check_prints_the_errors_a_build_prints_and_writes_nothing() {
    let dir = folder("wrong");
    std::fs::write(dir.join("wrong.zy"), "melody: C4/3\n").unwrap();
    let out = zy(&["check", "wrong.zy"], &dir);
    assert_eq!(out.status.code(), Some(1));
    assert!(!out.stderr.is_empty());
    assert_eq!(files(&dir), ["wrong.zy"]);
    assert_eq!(
        text(&out.stderr),
        text(&zy(&["wrong.zy"], &dir).stderr),
        "the same messages as `zy wrong.zy`"
    );
}

#[test]
fn check_without_the_file_exits_2() {
    let out = zy(&["check", "missing.zy"], &folder("missing"));
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).starts_with("cannot read missing.zy: "));
}

#[test]
fn version_names_the_program_and_its_version() {
    for flag in ["--version", "-V"] {
        let out = zy(&[flag], &folder("version"));
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(
            text(&out.stdout),
            format!("zy {}\n", env!("CARGO_PKG_VERSION"))
        );
    }
}

#[test]
fn help_lists_every_command() {
    let dir = folder("help");
    for args in [&["help"][..], &["--help"], &["-h"]] {
        let out = zy(args, &dir);
        assert_eq!(out.status.code(), Some(0));
        let help = text(&out.stdout);
        for command in [
            "zy <piece.zy>",
            "zy check",
            "zy play",
            "zy render",
            "zy build",
            "zy help",
            "zy --version",
        ] {
            assert!(help.contains(command), "{command} is missing from:\n{help}");
        }
    }
}

#[test]
fn help_explains_one_command() {
    let dir = folder("help-one");
    for command in ["check", "play", "render", "build"] {
        let out = zy(&["help", command], &dir);
        assert_eq!(out.status.code(), Some(0));
        assert!(text(&out.stdout).starts_with(&format!("usage: zy {command} ")));
    }
    let out = zy(&["help", "dance"], &dir);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).starts_with("zy has no command `dance`"));
}

#[test]
fn a_mistyped_command_still_shows_the_usage() {
    let out = zy(&["chek", "piece.zy"], &folder("typo"));
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).starts_with("usage: "));
}
