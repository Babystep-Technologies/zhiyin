//! Contract 0.3, decision L10 and L11: the messages 0.3 adds follow the message principles.
//!
//! For each code introduced or reworded in 0.3, compile an input that raises it and check the
//! format rules of L10(7) and the vocabulary rule of L10(4). Messages from earlier versions are
//! audited in `loops/0.3/MESSAGES.md`; those Marshall approved to rewrite are checked here too.

use zhiyin::{Severity, compile};

/// (code, input that raises it)
const NEW_IN_0_3: &[(&str, &str)] = &[
    ("E0107", "melody: C4/4 r4/4 D E\n"),
    ("E0108", "melody: R/1\n"),
    ("E0404", "melody: C4/4 R D E\n"),
    ("E0301", "melody: r D4/4 E F G\n"),
    ("E0301", "melody: r/4 D E F\n"),
    ("E0309", "part vn violin\npart vc cello\nblock 1 {\n}\n"),
    ("E0403", "melody: C4/1 | | D4/1\n"),
    ("E0401", "melody: C4/4 D E\n"),
    ("E0402", "melody: C4/4 D E F G\n"),
    ("E0301", "melody: C/4 D E F\n"),
    ("E0301", "melody: D4\n"),
    ("E0102", "melody: R4\n"),
    ("E0206", "melody: R x8\n"),
    ("E0305", "part vc tuba\n"),
    (
        "H0302",
        "part vn violin\npart vc cello\nblock 1 {\n  vn: C4/1\n}\n",
    ),
];

/// Words that belong to the compiler, not to the person writing music (L10(4)).
const BANNED: &[&str] = &[
    "token",
    "lexer",
    "parse",
    "parser",
    "ast",
    "ir",
    "span",
    "syntax error",
    "unexpected",
];

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn check_line(code: &str, what: &str, text: &str) {
    assert!(!text.is_empty(), "{code}: {what} is empty");
    assert!(
        !text.ends_with('.'),
        "{code}: {what} ends with a full stop: {text}"
    );
    assert!(
        !text.contains(". "),
        "{code}: {what} is more than one sentence: {text}"
    );
    let first = text.chars().next().expect("not empty");
    assert!(
        first == '`' || !first.is_uppercase(),
        "{code}: {what} starts with a capital letter: {text}"
    );
    for word in words(text) {
        assert!(
            !BANNED.contains(&word.as_str()),
            "{code}: {what} uses the compiler word `{word}`: {text}"
        );
    }
}

#[test]
fn the_messages_added_in_0_3_follow_the_principles() {
    for (code, source) in NEW_IN_0_3 {
        let out = compile(source);
        let d = out
            .diagnostics
            .iter()
            .find(|d| d.code == *code)
            .unwrap_or_else(|| {
                panic!("{code} was not raised by {source:?}: {:?}", out.diagnostics)
            });
        check_line(code, "message", &d.message);
        let help = d
            .help
            .as_deref()
            .unwrap_or_else(|| panic!("{code} has no help line"));
        check_line(code, "help", help);
        // L10(3): one mistake, one message.
        assert_eq!(
            out.diagnostics.len(),
            1,
            "{code}: one mistake gave several messages: {:?}",
            out.diagnostics
        );
    }
}

#[test]
fn the_left_out_staff_message_is_a_hint_not_an_error() {
    let out = compile("part vn violin\npart vc cello\nblock 1 {\n  vn: C4/1\n}\n");
    assert_eq!(out.diagnostics[0].severity, Severity::Hint);
    assert!(out.musicxml.is_some(), "a hint must not stop the score");
}

#[test]
fn the_style_check_catches_a_bad_message() {
    assert!(std::panic::catch_unwind(|| check_line("X", "message", "Unexpected token.")).is_err());
    assert!(std::panic::catch_unwind(|| check_line("X", "help", "")).is_err());
    assert!(std::panic::catch_unwind(|| check_line("X", "help", "write `r/4`")).is_ok());
}
