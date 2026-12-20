//! Contract 0.4, decision T10: the messages 0.4 adds follow the message principles of 0.3 (L10).
//!
//! For each code introduced in 0.4, compile an input that raises it and check the
//! format rules of L10(7) and the vocabulary rule of L10(4). Messages from earlier versions are
//! audited in `loops/0.3/MESSAGES.md`. The 0.3 codes are checked by `message_style.rs`.

use zhiyin::compile;

/// (code, input that raises it)
const NEW_IN_0_4: &[(&str, &str)] = &[
    ("E0109", "melody: C4/2 ~ C/2\n"),
    ("E0109", "melody: C4/2~~ C/2\n"),
    ("E0109", "melody: C4/4 r~ D E\n"),
    ("E0313", "melody: C4/4 D E F~\n"),
    ("E0313", "melody: C4/2~ r/2\n"),
    ("E0503", "melody: C4/2~ D/2\n"),
    ("E0503", "key G major\nmelody: F4/1~ | F=/1\n"),
    // Added after the evaluation (E02 to E06).
    ("E0109", "melody: C4/2~C/2\n"),
    ("E0109", "melody: C4/2 ~C/2\n"),
    ("E0109", "melody: C4~/2 C/2\n"),
    ("E0109", "melody: R~\n"),
    ("E0109", "melody: C4/1 | ~ C/1\n"),
    ("E0503", "melody: C#4/2~ Db/2\n"),
    ("H0401", "time 3/4\nmelody: C4/4 D/2. | E/2\n"),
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
fn the_messages_added_in_0_4_follow_the_principles() {
    for (code, source) in NEW_IN_0_4 {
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
