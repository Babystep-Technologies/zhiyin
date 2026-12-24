//! Contract 0.8, F61: each mistake with a finger gives one error, short and with no full stop
//! (the message principles of 0.3, L10), and a finger never reaches the sound.

use zhiyin::compile;

const MISTAKES: &[(&str, &str)] = &[
    ("E0217", "melody: C4/1^\n"),
    ("E0217", "melody: C4/1^6\n"),
    ("E0217", "melody: C4/1^12\n"),
    ("E0217", "melody: C4/1^4-\n"),
    ("E0217", "melody: C4/1^3-3\n"),
    ("E0217", "melody: C4/1^3:\n"),
    ("E0217", "melody: C4/1^3:up\n"),
    ("E0217", "melody: C4/1^4^5\n"),
    ("E0217", "melody: C4/1 ^3\n"),
    ("E0217", "melody: C4^3/1\n"),
    ("E0217", "melody: r/1^3\n"),
    ("E0217", "melody: C4/2~ C4/2^2\n"),
    ("E0217", "let tri = [C4 E4]\nmelody: tri^3/1\n"),
    ("E0109", "melody: C4/2~^3 C4/2\n"),
    ("E0325", "part vn violin\nvn: C4/2^3 D4^4\n"),
];

#[test]
fn a_mistake_with_a_finger_gives_one_short_error() {
    for (code, source) in MISTAKES {
        let found = compile(source).diagnostics;
        assert_eq!(found.len(), 1, "{source:?}: {found:?}");
        let d = &found[0];
        assert_eq!(d.code, *code, "{source:?}: {found:?}");
        for text in std::iter::once(&d.message).chain(d.help.as_ref()) {
            assert!(!text.is_empty() && !text.ends_with('.') && !text.contains(". "));
            assert!(!text.starts_with(char::is_uppercase), "{text}");
        }
    }
}

#[test]
fn a_finger_never_changes_the_sound() {
    let with = "melody: acciaccatura { D5^4 } C5/2^3-4!tr~ C5/4 E5^2:below\n";
    let without = "melody: acciaccatura { D5 } C5/2!tr~ C5/4 E5\n";
    let (with, without) = (compile(with), compile(without));
    assert!(with.diagnostics.is_empty(), "{:?}", with.diagnostics);
    assert!(with.midi.is_some());
    assert_eq!(with.midi, without.midi);
}
