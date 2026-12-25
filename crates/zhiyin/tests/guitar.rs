//! Contract 0.10, D2 and D14: the guitar in messages that no fixture covers.

#[test]
fn a_dynamic_cannot_name_a_guitar_and_the_help_suggests_gt() {
    let out = zhiyin::compile("part f guitar\n");
    let found = out.diagnostics.iter().find(|d| d.code == "E0323");
    let help = found.and_then(|d| d.help.as_deref());
    assert_eq!(help, Some("choose another name, such as `gt`"));
}

#[test]
fn guitar_is_still_free_as_a_part_name() {
    let out = zhiyin::compile("part guitar guitar\nguitar: E4/1\n");
    assert!(out.diagnostics.is_empty(), "{}", out.diagnostics_json());
}
