//! Contract 0.10, D3: `cresc { … } ff | p`, where the fixtures of 057 do not reach.

/// Each note of the MIDI reading, as key and loudness, by staff order and time.
fn loudness(source: &str) -> Vec<(u8, u8)> {
    let out = zhiyin::compile(source);
    assert!(out.diagnostics.is_empty(), "{}", out.diagnostics_json());
    let notes = zy_midi::notes(&out.ir.expect("it compiles"));
    notes.iter().map(|n| (n.key, n.velocity)).collect()
}

/// The one error of a source: its column and message.
fn error(source: &str) -> (u32, String) {
    let out = zhiyin::compile(source);
    assert_eq!(out.diagnostics.len(), 1, "{}", out.diagnostics_json());
    let d = &out.diagnostics[0];
    assert_eq!(d.code, "E0219");
    (d.column, d.message.clone())
}

#[test]
fn both_hands_grow_to_ff_and_start_again_at_p() {
    let piano = "part pno piano\npno.rh: cresc { C5/2 D } ff | p E5/1\npno.lh: cresc { C3/2 D } ff | p E3/1\n";
    let both = [80, 96, 52, 80, 96, 52];
    let got: Vec<u8> = loudness(piano).iter().map(|n| n.1).collect();
    assert_eq!(got, both);
}

#[test]
fn one_hand_may_stay_where_the_hairpin_arrived() {
    // A dynamic is for the hand that writes it (0.11, Q10), so the left hand stays at `ff`.
    let piano = "part pno piano\npno.rh: cresc { C5/2 D } ff | p E5/1\npno.lh: cresc { C3/2 D } ff | E3/1\n";
    let got: Vec<u8> = loudness(piano).iter().map(|n| n.1).collect();
    assert_eq!(got, [80, 96, 52, 80, 96, 112]);
}

#[test]
fn a_hairpin_for_one_hand_arrives_for_that_hand() {
    for ff in ["ff", "ff:rh"] {
        let piano = format!(
            "part pno piano\npno.rh: cresc:rh {{ C5/2 D }} {ff} | p:rh E5/1\npno.lh: C3/2 D | E3/1\n"
        );
        let got: Vec<u8> = loudness(&piano).iter().map(|n| n.1).collect();
        assert_eq!(got, [80, 96, 52, 80, 80, 80], "{ff}");
    }
}

#[test]
fn the_next_hairpin_starts_from_the_second_dynamic() {
    let line = "melody: cresc { C5/2 D } ff | p cresc { E5/2 F } | f G5/1\n";
    let got: Vec<u8> = loudness(line).iter().map(|n| n.1).collect();
    assert_eq!(got, [80, 96, 52, 74, 96]);
}

#[test]
fn the_hand_may_be_said_or_not() {
    // `p:rh` on the right hand's line says what `p` says there (0.11, Q10).
    let piano = |p: &str, cresc: &str| {
        loudness(&format!(
            "part pno piano\npno.rh: {p} {cresc} {{ C5/2 D }} | E5/1\npno.lh: C3/2 D | E3/1\n"
        ))
    };
    assert_eq!(piano("p", "cresc"), piano("p:rh", "cresc:rh"));
}

#[test]
fn two_before_the_barline_are_one_error() {
    let message = "this note already has a dynamic, `ff`";
    let line = "melody: cresc { C5/1 } ff p | G5/1\n";
    assert_eq!(error(line), (27, message.into()));
}

#[test]
fn the_wrong_way_over_a_block_is_said_where_it_is_written() {
    let blocks = "block 1 {\nmelody: f dim { C5/1 } ff\n}\nblock 2 {\nmelody: p D5/1\n}\n";
    let message = "a `dim` that starts at `f` cannot arrive at `ff`";
    assert_eq!(error(blocks), (24, message.into()));
}
