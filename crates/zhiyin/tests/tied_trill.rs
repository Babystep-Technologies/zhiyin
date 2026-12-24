//! 0.8, Q13: a trill goes on through every chord it is tied into, so none of them may hold its
//! upper note (E0506). The other ornaments are over at once, so they may be tied into one that does.

use zhiyin::compile;

#[test]
fn a_trill_is_not_tied_into_a_chord_that_holds_its_upper_note() {
    for bars in [
        "[C4 G4~]/2!tr [G4 A4]/2",
        "G4/2!tr~ [G4 A4]/2",
        "[C4 G4]/2!tr~ [C4~ G4~ A4]/2 | [C4 G4]/1",
        "G4/1!tr~ | G4/2~ [G4 A4]/2",
        "[C4 G4~]/2!tr [G4~ B4]/2 | [G4 A4]/1",
        "ornaments modern\nmelody: [C4 G4~]/2!tr [G4 A4]/2",
        "key A major\nmelody: [C4 G4~]/2!tr [G4 A4]/2",
    ] {
        let source = if bars.contains("melody") {
            format!("{bars}\n")
        } else {
            format!("melody: {bars}\n")
        };
        let found = compile(&source).diagnostics;
        assert_eq!(found.len(), 1, "{source}: {found:?}");
        assert_eq!(found[0].code, "E0506", "{source}: {found:?}");
    }
}

#[test]
fn what_does_not_strike_a_held_key_is_fine() {
    for bars in [
        "[C4 G4~]/2!prall [G4 A4]/2",
        "[C4 G4~]/2!turn [G4 A4]/2",
        "[C4 G4~]/2!tr [G4 Ab4]/2",
        "[C4 G4~]/2!tr [G4 B4]/2",
        "[C4~ G4]/2!tr [C4 A4]/2",
        "[C4 G4~]/2!tr [G4 B4]/2 | [G4 A4]/1",
        "[C4 G4~]/2!tr G4/4 [G4 A4]/4",
    ] {
        let found = compile(&format!("melody: {bars}\n")).diagnostics;
        assert!(found.is_empty(), "{bars}: {found:?}");
    }
}

#[test]
fn q_after_a_tie_reads_like_the_chord_written_out() {
    // Q14: the score and the sound are the same as with the chord in place of `q`.
    for (q, chord) in [
        ("[Bb4 G4]/1~ | q/2 B4/2", "[Bb4 G4]/1~ | [Bb4 G4]/2 B4/2"),
        ("[F#4 A4]/2~ q/4 F4", "[F#4 A4]/2~ [F#4 A4]/4 F4"),
        ("[F#4 A4]/1~ | q/2 F4", "[F#4 A4]/1~ | [F#4 A4]/2 F4"),
        ("[F#4 A4]/1 | q/2 F4", "[F#4 A4]/1 | [F#4 A4]/2 F4"),
    ] {
        let (q, chord) = (
            compile(&format!("melody: {q}\n")),
            compile(&format!("melody: {chord}\n")),
        );
        assert!(q.midi.is_some(), "{:?}", q.diagnostics);
        assert_eq!(q.midi, chord.midi);
        assert_eq!(q.musicxml, chord.musicxml);
    }
}
