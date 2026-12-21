//! Contract 0.6, F47 and F48: the messages 0.6 adds follow the message principles of 0.3 (L10).
//!
//! For each code introduced in 0.6, compile an input that raises it and check the
//! format rules of L10(7) and the vocabulary rule of L10(4). Messages from earlier versions are
//! audited in `loops/0.3/MESSAGES.md`. The 0.3 codes are checked by `message_style.rs`, the 0.4 codes
//! by `message_style_0_4.rs`.

use zhiyin::compile;

/// (code, input that raises it)
const NEW_IN_0_6: &[(&str, &str)] = &[
    ("E0113", "melody: [C4 major7]/1\n"),
    ("E0113", "melody: [C4 wobble]/1\n"),
    ("E0113", "melody: [C4 7 b8]/1\n"),
    ("E0114", "melody: [C4 maj7 D5]/1\n"),
    ("E0115", "melody: [C4 maj bass D]/1\n"),
    ("E0115", "melody: [C4 maj bass]/1\n"),
    ("E0115", "melody: [C4 maj7 bass E5]/1\n"),
    (
        "E0118",
        "let pno = [C4 E4]\npart pno piano\npno.rh: C4/1\npno.lh: C3/1\n",
    ),
    ("E0116", "let x = [C4 E4 G4]\nmelody: x/1 !sym\n"),
    ("E0118", "let x = C4\nmelody: C4/1\n"),
    ("E0118", "block 1 {\n  let x = [C4 E4]\n  melody: C4/1\n}\n"),
    ("E0118", "let tri = [C4 E4 G4]/2\nmelody: tri/1\n"),
    ("E0118", "let q = [C4]\nmelody: C4/1\n"),
    (
        "E0316",
        "let tri = [C4 E4 G4]\nlet tri = [D4 F4 A4]\nmelody: tri/1\n",
    ),
    (
        "E0319",
        "key G major {\n  let dom = [D4 F A C5]\n  block 1 {\n    melody: dom/1\n  }\n}\nkey C major {\n  block 2 {\n    melody: dom/1\n  }\n}\n",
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
fn the_messages_for_ties_with_chords_follow_the_principles_follow_the_principles() {
    for (code, source) in NEW_IN_0_6 {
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
fn the_style_check_catches_a_bad_message() {
    assert!(std::panic::catch_unwind(|| check_line("X", "message", "Unexpected token.")).is_err());
    assert!(std::panic::catch_unwind(|| check_line("X", "help", "")).is_err());
    assert!(std::panic::catch_unwind(|| check_line("X", "help", "write `r/4`")).is_ok());
}
