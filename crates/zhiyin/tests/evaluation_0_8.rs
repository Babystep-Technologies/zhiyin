//! What the evaluation of 0.8 found (loops/0.8/EVALUATION.md): E01, E02, E04 and E05. Each mistake
//! gives one error, and the help shows the person's own notes in a form that compiles.

use zhiyin::compile;

/// (input, code, column, help); the help is None where the message says it all.
const ONE_ERROR: &[(&str, &str, u32, Option<&str>)] = &[
    // E02: a `~` between two marks, and a second length.
    ("C5/2!tr~^2-3 C5/2", "E0109", 16, Some("`C5/2!tr^2-3~`")),
    ("C5/2^3~!tr C5/2", "E0109", 15, Some("`C5/2^3!tr~`")),
    (
        "[C4 E4]/2!tr~^3 r/2",
        "E0109",
        21,
        Some("`[C4 E4]/2!tr^3~`"),
    ),
    ("C5/2^1/2 r/2", "E0104", 15, Some("`C5/2^1`")),
    // E04: help that compiles and keeps what was written.
    ("C4/1!tr !turn", "E0216", 17, None),
    ("r!tr/1", "E0216", 10, None),
    ("r/1 !tr", "E0216", 13, None),
    ("C4/2~ !tr C4/2", "E0120", 15, Some("`C4/2!tr~`")),
    ("C4/2~ ^3 C4/2", "E0217", 15, Some("`C4/2^3~`")),
    ("[C4 E4]/1 ^3", "E0217", 19, Some("such as `[C4^1 E4^3]`")),
    (
        "[C4 maj7]/1 ^3",
        "E0217",
        21,
        Some("write the chord's notes out to finger them"),
    ),
    (
        "[C4 E4]/2 q ^3",
        "E0217",
        21,
        Some("write the chord out again to finger it"),
    ),
    ("r/1 ^3", "E0217", 13, None),
    (
        "C4/1^2 ^3",
        "E0217",
        16,
        Some("to change finger on the note, write `^4-5`"),
    ),
    ("[C4 maj7]!tr/1", "E0216", 18, Some("`[C4 maj7]/1!tr`")),
    // E05: one mistake, one error.
    ("C5/2!tr:above r/2", "E0120", 16, Some("remove `:above`")),
    ("C4/1^3 :below", "E0217", 16, Some("such as `^3:below`")),
    (
        "C4/1^3:below:above",
        "E0217",
        16,
        Some("`^3:above` or `^3:below`"),
    ),
    (
        "C4/1^ 3",
        "E0217",
        13,
        Some("an accent will be `!accent` (0.9)"),
    ),
    (
        "C5/2^4- 5 r/2",
        "E0217",
        13,
        Some("the piano uses `^1` (thumb) to `^5`"),
    ),
    ("C5/2!trD5/2", "E0104", 9, Some("put a space before `D5/2`")),
    ("C5/2^3D5/2", "E0104", 9, Some("put a space before `D5/2`")),
];

#[test]
fn one_mistake_gives_one_error_with_true_help() {
    for (bar, code, column, help) in ONE_ERROR {
        let found = compile(&format!("melody: {bar}\n")).diagnostics;
        assert_eq!(found.len(), 1, "{bar}: {found:?}");
        let d = &found[0];
        assert_eq!(
            (d.code.as_str(), d.column),
            (*code, *column),
            "{bar}: {d:?}"
        );
        assert_eq!(d.help.as_deref(), *help, "{bar}");
    }
}

#[test]
fn the_barline_hint_writes_a_mark_once_and_compiles() {
    // E01: with a carried length, the finger was written before the length too.
    for (note, tie) in [
        ("D^3", "D/4^3~ | D/4"),
        ("D^3!tr", "D/4^3!tr~ | D/4"),
        ("D^3:below", "D/4^3:below~ | D/4"),
        ("D!tr^3", "D/4!tr^3~ | D/4"),
        ("D/2^3", "D/4^3~ | D/4"),
    ] {
        let found = compile(&format!("time 3/4\nmelody: C4/2 {note} | r/2\n")).diagnostics;
        assert_eq!(found.len(), 1, "{note}: {found:?}");
        assert_eq!(
            found[0].help,
            Some(format!("write the tie yourself, such as `{tie}`"))
        );
        let fixed = compile(&format!("time 3/4\nmelody: C4/2 {tie} r/2\n"));
        assert!(fixed.diagnostics.is_empty(), "{:?}", fixed.diagnostics);
    }
}
