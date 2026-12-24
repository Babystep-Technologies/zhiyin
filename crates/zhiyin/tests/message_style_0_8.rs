//! Contract 0.8: the messages 0.8 adds follow the message principles of 0.3 (L10).
//!
//! For each code introduced in 0.8, compile an input that raises it and check the format rules of
//! L10(7) and the vocabulary rule of L10(4), as `message_style_0_6.rs` does for 0.6.

use zhiyin::compile;

/// (code, input that raises it)
const NEW_IN_0_8: &[(&str, &str)] = &[
    ("E0120", "melody: C4/1 !prall\n"),
    ("E0120", "melody: C4/1!mordant\n"),
    ("E0216", "melody: r/1!prall\n"),
    ("E0216", "melody: C4/1!prall!mordent\n"),
    ("E0216", "melody: [C4 E4!prall]/1\n"),
    ("E0216", "melody: C4!prall/1\n"),
    ("E0109", "melody: C4/2~!prall C4/2\n"),
    ("E0324", "melody: C4/2~ C4/2!prall\n"),
    ("E0501", "melody: G9/1!prall\n"),
    ("E0505", "melody: C0/1!mordent\n"),
    ("E0506", "melody: [E4 F4]/1!mordent\n"),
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
fn the_messages_of_0_8_follow_the_principles() {
    for (code, source) in NEW_IN_0_8 {
        let out = compile(source);
        let d = out
            .diagnostics
            .iter()
            .find(|d| d.code == *code)
            .unwrap_or_else(|| {
                panic!("{code} was not raised by {source:?}: {:?}", out.diagnostics)
            });
        check_line(code, "message", &d.message);
        // The contract gives some of these no help line: the message says it all.
        if let Some(help) = d.help.as_deref() {
            check_line(code, "help", help);
        }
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
