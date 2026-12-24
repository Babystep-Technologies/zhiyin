//! Contract 0.8, F62: fingers inside a chord print and never sound, and a finger on a chord that
//! takes none gives one error.

use zhiyin::compile;

const MISTAKES: &[(&str, &str)] = &[
    ("E0217", "melody: [C4 E4]/1^3\n"),
    ("E0217", "melody: [C4 E4]^3/1\n"),
    ("E0217", "melody: [C4 E4]/2 q^3\n"),
    ("E0217", "melody: [C4 E4]/2 q/2^3\n"),
    ("E0217", "let tri = [C4^1 E4^2]\nmelody: tri/1\n"),
    ("E0217", "let tri = [C4 E4]\nmelody: tri/1^3\n"),
    ("E0217", "let tri = [C4 E4]\nmelody: tri^3/1\n"),
    ("E0217", "melody: [C4^1 maj7]/1\n"),
    ("E0217", "melody: [C4 maj7^1 bass E]/1\n"),
    ("E0217", "melody: [C4 maj7 bass E^1]/1^3\n"),
    ("E0217", "melody: [C4 E4 ^3]/1\n"),
    ("E0217", "melody: [C4^1~ E4]/2 [C4^2 F4]\n"),
    ("E0217", "melody: [C4 E4]/2~ [C4 E4^2]\n"),
    ("E0217", "melody: C4/2~ [C4^2 E4]\n"),
    ("E0217", "melody: [C4]/2~ C4^2\n"),
    ("E0111", "melody: [C4^1/2 E4]/1\n"),
    ("E0325", "part vn violin\nvn: [G4^1 D5^2]/1\n"),
];

#[test]
fn a_finger_a_chord_cannot_take_gives_one_error() {
    for (code, source) in MISTAKES {
        let found = compile(source).diagnostics;
        assert_eq!(found.len(), 1, "{source:?}: {found:?}");
        assert_eq!(found[0].code, *code, "{source:?}: {found:?}");
    }
}

#[test]
fn a_chords_fingers_never_change_the_sound() {
    let with = compile("melody: [G4^5 E^3 C^1-2]/2!prall q/4 [C4^1~ E4^3:below]/8 [C4 F4^4]\n");
    let without = compile("melody: [G4 E C]/2!prall q/4 [C4~ E4]/8 [C4 F4]\n");
    assert!(with.diagnostics.is_empty(), "{:?}", with.diagnostics);
    assert!(with.midi.is_some());
    assert_eq!(with.midi, without.midi);
}
