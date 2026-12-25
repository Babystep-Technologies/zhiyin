//! What the evaluation of 0.9 found (loops/0.9/EVALUATION.md): E01, E03, E04, E06, E07 and E11. Each
//! mistake gives one error, and nothing a person types makes the compiler panic.

use zhiyin::compile;

/// (input after `melody: `, code, column, part of the message or the help).
const ONE_ERROR: &[(&str, &str, u32, &str)] = &[
    // E01: a mark after a space, then a character outside ASCII.
    ("C5/1 !é", "E0120", 14, "`!é` is not a mark"),
    ("C5/1 !forté", "E0120", 14, "`!forté` is not a mark"),
    ("C5/1 !accent’", "E0120", 14, "did you mean `!accent`?"),
    // E03: a forgotten brace.
    (
        "p cresc { C5/4 D E F | f G5/1",
        "E0220",
        17,
        "not closed on its line",
    ),
    (
        "C5/4 D E F | rit { E5/4 D C5 B4 | a-tempo C5/1",
        "E0220",
        26,
        "not closed on its line",
    ),
    (
        "rit { C5/4 D E F | tempo 60 C5/1",
        "E0220",
        13,
        "not closed on its line",
    ),
    (
        "cresc { C5/2 D | dim { E5/2 F } | p G5/1",
        "E0220",
        15,
        "not closed on its line",
    ),
    (
        "p cresc C5/4 D E F } | f G5/1",
        "E0220",
        11,
        "`cresc` needs braces",
    ),
    ("rit C5/4 D E F }", "E0220", 9, "`rit` needs braces"),
    // E04: other slips.
    (
        "cresc. { C5/4 D E F }",
        "E0220",
        9,
        "`cresc.` is written `cresc`",
    ),
    ("dim. C5/1", "E0220", 9, "`dim.` is written `dim`"),
    ("Cresc { C5/1 }", "E0220", 9, "`Cresc` is written `cresc`"),
    ("C5/2-~ C5/4- D", "E0324", 20, "held by a tie"),
    (
        "acciaccatura { cresc { D5 } } C5/1",
        "E0220",
        24,
        "`cresc { acciaccatura { D5 } C5/4 }`",
    ),
    ("C5/2 tempo Andante D", "E0221", 14, "in quotes"),
    ("C5/2 tempo 4=60 Largo D", "E0221", 14, "in quotes"),
    ("C5/2 tempo: 60 D", "E0221", 14, "takes no `:`"),
    ("(pC5/1)", "E0105", 10, "`pC5/1`"),
    // Braces inside a chord.
    ("[C4 rit { E4 } G4]/1", "E0220", 13, "`rit { [C4 E4]/1 }`"),
    ("[C4 dim { E4 G4 }]/1", "E0220", 13, "around the chord"),
    // E06: a mark in the middle of its note.
    ("C5/4'. D/8 E/2", "E0216", 13, "`C5/4.'`"),
    ("C'5/4 D E F", "E0216", 10, "`C5/4'`"),
    ("r/4!fermata. r/8 r/2", "E0120", 12, "`!fermata.`"),
    ("[C5 E5]/4'. D/8 E/2", "E0216", 18, "`[C5 E5]/4.'`"),
    ("C5/1'é", "E0104", 9, "`C5/1'é` is not a note"),
    // E07: a new tempo that no bar of the line follows.
    (
        "rit { C5/4 D E F } tempo 60",
        "E0221",
        28,
        "before the note after the `}`",
    ),
    // E11: words for marks and dynamics.
    ("sfz C5/1", "E0206", 9, "such as `C5/1!sfz`"),
    ("C5/1 fermata", "E0206", 14, "such as `C5/1!fermata`"),
    ("pppp C5/1", "E0206", 9, "from `ppp` to `fff`"),
    ("C5/1^3-", "E0217", 13, "`-^3`"),
];

#[test]
fn one_mistake_gives_one_error() {
    for (bar, code, column, says) in ONE_ERROR {
        let found = compile(&format!("melody: {bar}\n")).diagnostics;
        assert_eq!(found.len(), 1, "{bar}: {found:?}");
        let d = &found[0];
        assert_eq!(
            (d.code.as_str(), d.column),
            (*code, *column),
            "{bar}: {d:?}"
        );
        let text = format!("{} / {}", d.message, d.help.as_deref().unwrap_or(""));
        assert!(text.contains(says), "{bar}: {text}");
    }
}

#[test]
fn a_dash_from_automatic_correction_is_an_error() {
    for bar in ["C5/1 -— D", "C5/1 'é", "C5/1 –", "C5/1 ’", "C5/1 -’"] {
        let found = compile(&format!("melody: {bar}\n")).diagnostics;
        assert!(!found.is_empty(), "{bar}");
    }
}

/// Characters outside ASCII at every place of a piece that uses everything 0.9 has.
#[test]
fn no_character_anywhere_makes_it_panic() {
    let source = "tempo 4=60 \"Largo\"\npart pno piano\nblock 1..2 {\n  \
                  pno.rh: p:rh cresc { (C5/4' D-) E-' F!accent^3 } | f rit { [C5 E5]/2-!sfz~ q' } \n  \
                  pno.lh: C3/2!fermata acciaccatura { D3 } r | a-tempo tempo 4.=60 C3/1!tr\n}\n";
    for at in 0..=source.len() {
        for extra in [
            "é", "’", "—", "🎵", "!é", " !’", " -—", "^é", "'é", "{", "}", "(", "~é",
        ] {
            let mut text = source.to_string();
            text.insert_str(at, extra);
            compile(&text);
        }
    }
}

#[test]
fn a_forgotten_brace_leaves_the_block_closed() {
    for source in [
        "block 1 {\n  melody: cresc C5/2 D }\n}\nblock 2 {\n  melody: E5/1\n}\n",
        "block 1 {\n  melody: cresc C5/2 D }\nblock 2 {\n  melody: E5/1\n}\n",
        "part vn violin\npart vc cello\nblock 1 {\n  vn: rit C5/2 D }\n  vc: C3/1\n}\n",
    ] {
        let found = compile(source).diagnostics;
        assert_eq!(found.len(), 1, "{source}: {found:?}");
        assert_eq!(found[0].code, "E0220");
    }
}

#[test]
fn a_slur_from_a_line_that_was_not_read_is_no_second_error() {
    for source in [
        "block 1..2 {\nmelody: (C5/2 D\n}\nblock 3 {\nmelody: E5/1)\n}\n",
        "block 1 {\nmelody: (C5/2 D\n}\nblock 2..3 {\nmelody: E5/1)\n}\nblock 4 {\nmelody: (E5/2 D)\n}\n",
    ] {
        let found = compile(source).diagnostics;
        assert_eq!(found.len(), 1, "{source}: {found:?}");
        assert_eq!(found[0].code, "E0303");
    }
}

#[test]
fn a_tempo_may_stand_between_the_brace_and_the_barline() {
    for tempo in ["tempo 60", "a-tempo", "tempo 4=180"] {
        let ir = |bars: &str| {
            let out = compile(&format!("melody: {bars}\n"));
            assert!(out.diagnostics.is_empty(), "{bars}: {:?}", out.diagnostics);
            out.midi
        };
        assert_eq!(
            ir(&format!("rit {{ C5/4 D E F }} {tempo} | G5/1")),
            ir(&format!("rit {{ C5/4 D E F }} | {tempo} G5/1")),
        );
    }
    // Only after the `}` of a `rit` or `accel`.
    let found = compile("melody: C5/1 tempo 60 | D5/1\n").diagnostics;
    assert_eq!(found[0].code, "E0221");
}
