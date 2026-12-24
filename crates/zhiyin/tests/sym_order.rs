//! 0.8, Q12: `!sym` and `!nosym` come after the chord's length and its `~`. Each other order is one
//! error, whose help is the same chord in the right order.

use zhiyin::compile;

#[test]
fn the_other_orders_are_one_error_with_help_that_compiles() {
    for (bars, code, fixed) in [
        ("[C4 maj7]/2!sym~", "E0109", "[C4 maj7]/2~ !sym"),
        ("[C4 maj7]/2 !sym~", "E0109", "[C4 maj7]/2~ !sym"),
        ("[C4 maj7]/2!nosym~", "E0109", "[C4 maj7]/2~ !nosym"),
        ("[C4 maj7]/2!tr!sym~", "E0109", "[C4 maj7]/2!tr~ !sym"),
        ("tri/2!sym~", "E0109", "tri/2~ !sym"),
        ("[C4 maj7]!sym/2", "E0116", "[C4 maj7]/2 !sym"),
        ("[C4 maj7]!sym/2~", "E0116", "[C4 maj7]/2~ !sym"),
    ] {
        let piece = |chord: &str| format!("let tri = [C4 maj7]\nmelody: {chord} [C4 maj7]/2\n");
        let found = compile(&piece(bars)).diagnostics;
        assert_eq!(found.len(), 1, "{bars}: {found:?}");
        assert_eq!(found[0].code, code, "{bars}: {found:?}");
        assert_eq!(found[0].help, Some(format!("`{fixed}`")), "{bars}");
        let after = compile(&piece(fixed)).diagnostics;
        assert!(after.is_empty(), "{fixed}: {after:?}");
    }
}

#[test]
fn a_space_before_the_mark_makes_no_difference() {
    let score = |bars: &str| compile(&format!("melody: {bars} [C4 maj7]/2\n")).musicxml;
    assert!(score("[C4 maj7]/2~ !sym").is_some());
    assert_eq!(score("[C4 maj7]/2~ !sym"), score("[C4 maj7]/2~!sym"));
}
