//! Contract 0.5, F40 and F41 (the codes of F39 are in `message_style_0_5.rs`): the messages 0.5 adds follow the message principles of 0.3 (L10).
//!
//! For each code introduced in 0.5, compile an input that raises it and check the
//! format rules of L10(7) and the vocabulary rule of L10(4). Messages from earlier versions are
//! audited in `loops/0.3/MESSAGES.md`. The 0.3 codes are checked by `message_style.rs`, the 0.4 codes
//! by `message_style_0_4.rs`.

use zhiyin::compile;

/// (code, input that raises it)
const NEW_IN_0_5_LATER: &[(&str, &str)] = &[
    ("E0317", "melody: q/1\n"),
    ("E0317", "melody: C4/4 q D E F\n"),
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
fn the_messages_added_later_in_0_5_follow_the_principles() {
    for (code, source) in NEW_IN_0_5_LATER {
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
